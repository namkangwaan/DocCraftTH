//! What a field added with [`Edit::AddField`](super::Edit::AddField) starts with besides
//! `pdfcraft_forms::add_field`'s own defaults: the Thai font chosen for new text (Preferences ▸
//! Documents ▸ Thai font, [`Session::set_thai_font`](crate::Session::set_thai_font)).

use pdfcraft_cos::{Document, ObjRef, Object};
use pdfcraft_fonts::embedding::face_key;
use pdfcraft_fonts::thai_faces::{self, FaceId};
use pdfcraft_forms::{FieldFont, FieldKind, FieldProps, FormError, LookPatch, NewField};

use super::run::EditCtx;
use crate::EditNotice;

/// [`apply_new_field_defaults`] with the edit's Thai font, keeping its notice for the edit.
pub(super) fn apply_for_edit(doc: &mut Document, name: &str, kind: &NewField, cx: &mut EditCtx) -> Result<(), FormError> {
    if let Some(n) = apply_new_field_defaults(doc, name, kind, cx.thai_font.as_deref())? {
        cx.field_font_notice = Some(n);
    }
    Ok(())
}

/// Set the new text, combo or list field `name` in the bundled Thai face `family` names, a combo
/// box at auto size (0) too. Nothing changes without a family or for other kinds of field. A
/// family no bundled embeddable face answers to, or a form a signature covers (whose resources
/// must stay as signed), leaves the field in Helvetica and gives the notice that says so.
///
/// Only bundled faces: the faces registered at run time include fonts read out of other opened
/// documents, which must never be copied into this one.
fn apply_new_field_defaults(doc: &mut Document, name: &str, kind: &NewField, family: Option<&str>) -> Result<Option<EditNotice>, FormError> {
    if !matches!(kind, NewField::Text { .. } | NewField::Combo { .. } | NewField::List { .. }) {
        return Ok(None);
    }
    let Some(family) = family else { return Ok(None) };
    let unused = |signed| Some(EditNotice::ThaiFontNotUsed { family: family.to_string(), signed });
    let Some(face) = bundled_face(family) else { return Ok(unused(false)) };
    if signed(doc) {
        return Ok(unused(true));
    }
    let props = FieldProps {
        appearance: Some(LookPatch { font: Some(FieldFont::Thai(face)), ..Default::default() }),
        font_size: matches!(kind, NewField::Combo { .. }).then_some(0.0),
        ..Default::default()
    };
    pdfcraft_forms::set_props(doc, name, &props).map(|_| None)
}

/// The bundled embeddable Thai face of `family` (case and spacing aside).
fn bundled_face(family: &str) -> Option<FaceId> {
    let key = face_key(family);
    thai_faces::bundled().into_iter().find(|id| face_key(thai_faces::family(*id)) == key)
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

    type Rows = Vec<(String, FieldFont, String)>;

    /// A text field, a combo box, a list box and a check box added to `pdf` with `thai` as the
    /// session's Thai font, read back from the saved file: (name, font, /DA) of each, and what
    /// each addition's notices said.
    fn added(pdf: Vec<u8>, thai: Option<&str>) -> (Rows, Vec<String>) {
        let mut s = Session::new();
        s.thai_font = thai.map(str::to_string);
        let id = s.open("form.pdf", None, Arc::new(pdf), None).expect("opens");
        let kinds = [
            ("name", NewField::Text { multiline: false }),
            ("pick", NewField::Combo { options: vec!["หนึ่ง".into(), "สอง".into()], editable: false }),
            // Latin options: a list box draws Thai options only from a simple-encoded form font.
            ("list", NewField::List { options: vec!["One".into(), "Two".into()], multi: false }),
            ("ok", NewField::CheckBox),
        ];
        let mut said = Vec::new();
        for (i, (name, kind)) in kinds.into_iter().enumerate() {
            let y = 250.0 - 40.0 * i as f64;
            s.apply(id, Edit::AddField { page: 0, rect: [20.0, y, 180.0, y + 22.0], kind, name: Some(name.into()) }).expect("adds the field");
            said.extend(s.get(id).expect("open").edit_notices.iter().map(|n| format!("{name}: {n}")));
        }
        let doc = pdfcraft_cos::Document::open(s.save_bytes(id).expect("saves")).expect("reopens");
        let mut out = Vec::new();
        for name in ["name", "pick", "list", "ok"] {
            let f = pdfcraft_forms::fields(&doc).into_iter().find(|f| f.name == name).expect("the field is in the saved file");
            out.push((name.to_string(), pdfcraft_forms::look(&doc, &f).font, f.da.clone()));
        }
        (out, said)
    }

    /// `bytes`, a TrueType font, with every `from` in its `name` table spelled `to` (as long as
    /// `from`), in both the one-byte and the UTF-16BE records.
    fn renamed(bytes: &[u8], from: &str, to: &str) -> Vec<u8> {
        let mut out = bytes.to_vec();
        let count = u16::from_be_bytes([out[4], out[5]]) as usize;
        let Some(rec) = out[12..12 + count * 16].chunks(16).find(|t| &t[..4] == b"name").map(<[u8]>::to_vec) else { return out };
        let at = u32::from_be_bytes([rec[8], rec[9], rec[10], rec[11]]) as usize;
        let len = u32::from_be_bytes([rec[12], rec[13], rec[14], rec[15]]) as usize;
        let wide = |s: &str| s.encode_utf16().flat_map(u16::to_be_bytes).collect::<Vec<u8>>();
        for (f, t) in [(from.as_bytes().to_vec(), to.as_bytes().to_vec()), (wide(from), wide(to))] {
            let table = &mut out[at..at + len];
            let mut i = 0;
            while i + f.len() <= table.len() {
                if table[i..i + f.len()] == f[..] {
                    table[i..i + f.len()].copy_from_slice(&t);
                    i += f.len();
                } else {
                    i += 1;
                }
            }
        }
        out
    }

    /// A Thai font registered from somewhere else (a font another document carried, say) is never
    /// what a new field gets, even when its family is the one chosen; a family no bundled face
    /// answers to leaves the field in Helvetica and says so.
    #[test]
    fn a_new_field_takes_only_a_bundled_thai_face() {
        let Some(sarabun) = pdfcraft_fonts::thai_faces::by_family("Sarabun") else {
            eprintln!("skipped: this build bundles no Sarabun");
            return;
        };
        let other = pdfcraft_fonts::thai_faces::register(renamed(pdfcraft_fonts::thai_faces::bytes(sarabun), "Sarabun", "Sarabux"))
            .expect("the renamed face registers");
        assert_eq!(pdfcraft_fonts::thai_faces::family(other), "Sarabux");
        for family in ["Sarabux", "Noto Sans Thai"] {
            let (rows, said) = added(crate::tests::fixture(1), Some(family));
            for (name, font, da) in &rows {
                assert!(!matches!(font, FieldFont::Thai(_)), "{family}: {name} is {da}");
            }
            for name in ["name", "pick", "list"] {
                assert!(said.iter().any(|l| l.starts_with(&format!("{name}: ")) && l.contains(family)), "{family}: {name} is said: {said:?}");
            }
            assert!(!said.iter().any(|l| l.starts_with("ok: ")), "a check box takes no Thai font, so nothing is said: {said:?}");
        }
    }

    /// With a Thai font chosen, new text, combo and list fields are set in it, the text field and
    /// the combo box at auto size; a check box is not. With none chosen, new fields are as they
    /// were (Helvetica; a combo box 12 pt). Neither case has anything to say.
    #[test]
    fn new_text_and_choice_fields_take_the_chosen_thai_font() {
        let Some(sarabun) = pdfcraft_fonts::thai_faces::by_family("Sarabun") else {
            eprintln!("skipped: this build bundles no Sarabun");
            return;
        };
        let (plain, plain_said) = added(crate::tests::fixture(1), None);
        let (thai, thai_said) = added(crate::tests::fixture(1), Some("Sarabun"));
        assert!(plain_said.is_empty() && thai_said.is_empty(), "{plain_said:?} {thai_said:?}");
        for (name, font, da) in &plain {
            assert_ne!(*font, FieldFont::Thai(sarabun), "{name}: no Thai font chosen, {da}");
        }
        let size = |rows: &[(String, FieldFont, String)], n: &str| rows.iter().find(|r| r.0 == n).and_then(|r| da_size(&r.2));
        assert!(size(&plain, "pick") > Some(0.0), "a combo box without a Thai font keeps its fixed size: {plain:?}");
        for name in ["name", "pick", "list"] {
            let row = thai.iter().find(|r| r.0 == name).expect("listed");
            assert_eq!(row.1, FieldFont::Thai(sarabun), "{name}: {}", row.2);
        }
        for name in ["name", "pick"] {
            assert_eq!(size(&thai, name), Some(0.0), "{name} is auto size: {thai:?}");
        }
        let check = |rows: &[(String, FieldFont, String)]| rows.iter().find(|r| r.0 == "ok").map(|r| r.2.clone());
        assert_eq!(check(&thai), check(&plain), "a check box is not changed by the Thai font");
    }

    /// A form a signature covers keeps its resources as signed: a field added to it keeps
    /// Helvetica rather than failing to be added, and that is said.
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
        let (rows, said) = added(pdf, Some("Sarabun"));
        for (name, font, da) in rows {
            assert!(!matches!(font, FieldFont::Thai(_)), "{name}: {da}");
        }
        assert!(said.iter().any(|l| l.starts_with("name: ") && l.contains("signed")), "{said:?}");
    }
}
