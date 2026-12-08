//! What a field added with [`Edit::AddField`](super::Edit::AddField) starts with besides
//! `pdfcraft_forms::add_field`'s own defaults: the Thai font chosen for new text (Preferences ▸
//! Documents ▸ Thai font, [`Session::set_thai_font`](crate::Session::set_thai_font)).

use pdfcraft_cos::{Document, ObjRef, Object};
use pdfcraft_forms::{FieldFont, FieldKind, FieldProps, FormError, LookPatch, NewField};

/// Set the new text, combo or list field `name` in the Thai face `family` names, a combo box at
/// auto size (0) too. Nothing changes without a family, for a family no embeddable face answers
/// to, for other kinds of field, or on a form a signature covers (whose resources must stay as
/// signed; the field keeps Helvetica rather than failing to be added).
pub(super) fn apply_new_field_defaults(doc: &mut Document, name: &str, kind: &NewField, family: Option<&str>) -> Result<(), FormError> {
    if !matches!(kind, NewField::Text { .. } | NewField::Combo { .. } | NewField::List { .. }) {
        return Ok(());
    }
    let Some(face) = family.and_then(pdfcraft_fonts::thai_faces::by_family) else { return Ok(()) };
    if signed(doc) {
        return Ok(());
    }
    let props = FieldProps {
        appearance: Some(LookPatch { font: Some(FieldFont::Thai(face)), ..Default::default() }),
        font_size: matches!(kind, NewField::Combo { .. }).then_some(0.0),
        ..Default::default()
    };
    pdfcraft_forms::set_props(doc, name, &props).map(|_| ())
}

/// Whether a signature field holds a value: the condition under which the forms crate refuses to
/// embed a font in the form's resources.
fn signed(doc: &Document) -> bool {
    pdfcraft_forms::fields(doc).iter().any(|f| f.kind == FieldKind::Signature && holds_value(doc, f.obj))
}

/// Whether `r`, or its nearest ancestor with one, has a non-null `/V` (inheritable, ISO 32000-2
/// §12.7.4), following `/Parent` at most 64 deep so a cyclic chain ends.
fn holds_value(doc: &Document, r: ObjRef) -> bool {
    let mut at = r;
    for _ in 0..=64 {
        let obj = doc.get(at);
        let Some(d) = obj.as_dict() else { return false };
        if d.get(b"V").is_some_and(|v| !matches!(*doc.resolve(v), Object::Null)) {
            return true;
        }
        match d.reference(b"Parent") {
            Some(p) => at = p,
            None => return false,
        }
    }
    false
}

#[cfg(test)]
mod tests {
    use crate::{Edit, NewField, Session};
    use pdfcraft_forms::FieldFont;
    use std::sync::Arc;

    /// The size a `/DA` string asks for (the operand before its last `Tf`).
    fn da_size(da: &str) -> Option<f64> {
        let toks: Vec<&str> = da.split_whitespace().collect();
        let at = toks.iter().rposition(|t| *t == "Tf")?;
        toks.get(at.checked_sub(1)?)?.parse().ok()
    }

    /// A text field, a combo box and a check box added to `pdf` with `thai` as the session's Thai
    /// font, read back from the saved file: (name, font, /DA) of each.
    fn added(pdf: Vec<u8>, thai: Option<&str>) -> Vec<(String, FieldFont, String)> {
        let mut s = Session::new();
        s.thai_font = thai.map(str::to_string);
        let id = s.open("form.pdf", None, Arc::new(pdf), None).expect("opens");
        let kinds = [
            ("name", NewField::Text { multiline: false }),
            ("pick", NewField::Combo { options: vec!["หนึ่ง".into(), "สอง".into()], editable: false }),
            ("ok", NewField::CheckBox),
        ];
        for (i, (name, kind)) in kinds.into_iter().enumerate() {
            let y = 250.0 - 40.0 * i as f64;
            s.apply(id, Edit::AddField { page: 0, rect: [20.0, y, 180.0, y + 22.0], kind, name: Some(name.into()) }).expect("adds the field");
        }
        let doc = pdfcraft_cos::Document::open(s.save_bytes(id).expect("saves")).expect("reopens");
        let mut out = Vec::new();
        for name in ["name", "pick", "ok"] {
            let f = pdfcraft_forms::fields(&doc).into_iter().find(|f| f.name == name).expect("the field is in the saved file");
            out.push((name.to_string(), pdfcraft_forms::look(&doc, &f).font, f.da.clone()));
        }
        out
    }

    /// With a Thai font chosen, a new text field and a new combo box are set in it at auto size; a
    /// check box is not. With none chosen, new fields are as they were (Helvetica; a combo box 12 pt).
    #[test]
    fn new_text_and_combo_fields_take_the_chosen_thai_font_at_auto_size() {
        let Some(sarabun) = pdfcraft_fonts::thai_faces::by_family("Sarabun") else {
            eprintln!("skipped: this build bundles no Sarabun");
            return;
        };
        let plain = added(crate::tests::fixture(1), None);
        let thai = added(crate::tests::fixture(1), Some("Sarabun"));
        for (name, font, da) in &plain {
            assert_ne!(*font, FieldFont::Thai(sarabun), "{name}: no Thai font chosen, {da}");
        }
        let size = |rows: &[(String, FieldFont, String)], n: &str| rows.iter().find(|r| r.0 == n).and_then(|r| da_size(&r.2));
        assert!(size(&plain, "pick") > Some(0.0), "a combo box without a Thai font keeps its fixed size: {plain:?}");
        for name in ["name", "pick"] {
            let row = thai.iter().find(|r| r.0 == name).expect("listed");
            assert_eq!(row.1, FieldFont::Thai(sarabun), "{name}: {}", row.2);
            assert_eq!(da_size(&row.2), Some(0.0), "{name} is auto size: {}", row.2);
        }
        let check = |rows: &[(String, FieldFont, String)]| rows.iter().find(|r| r.0 == "ok").map(|r| r.2.clone());
        assert_eq!(check(&thai), check(&plain), "a check box is not changed by the Thai font");
    }

    /// A form a signature covers keeps its resources as signed: a field added to it keeps
    /// Helvetica rather than failing to be added.
    #[test]
    fn a_field_added_to_a_signed_form_keeps_the_standard_font() {
        if pdfcraft_fonts::thai_faces::by_family("Sarabun").is_none() {
            eprintln!("skipped: this build bundles no Sarabun");
            return;
        }
        let objs = [
            "<< /Type /Catalog /Pages 2 0 R /AcroForm << /Fields [4 0 R] >> >>",
            "<< /Type /Pages /Kids [3 0 R] /Count 1 >>",
            "<< /Type /Page /Parent 2 0 R /MediaBox [0 0 200 300] /Annots [4 0 R] >>",
            "<< /Type /Annot /Subtype /Widget /FT /Sig /T (sig) /V 5 0 R /Rect [20 20 180 60] /P 3 0 R >>",
            "<< /Type /Sig /Filter /Adobe.PPKLite /SubFilter /adbe.pkcs7.detached /ByteRange [0 1 2 1] /Contents <00> >>",
        ];
        let mut pdf = b"%PDF-1.7\n".to_vec();
        let mut offsets = Vec::new();
        for (i, o) in objs.iter().enumerate() {
            offsets.push(pdf.len());
            pdf.extend_from_slice(format!("{} 0 obj\n{o}\nendobj\n", i + 1).as_bytes());
        }
        let xref = pdf.len();
        pdf.extend_from_slice(format!("xref\n0 {}\n0000000000 65535 f \n", objs.len() + 1).as_bytes());
        for o in offsets {
            pdf.extend_from_slice(format!("{o:010} 00000 n \n").as_bytes());
        }
        pdf.extend_from_slice(format!("trailer\n<< /Size {} /Root 1 0 R >>\nstartxref\n{xref}\n%%EOF\n", objs.len() + 1).as_bytes());
        for (name, font, da) in added(pdf, Some("Sarabun")) {
            assert!(!matches!(font, FieldFont::Thai(_)), "{name}: {da}");
        }
    }
}
