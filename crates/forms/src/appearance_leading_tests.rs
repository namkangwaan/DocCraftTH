//! Line spacing of multi-line text fields drawn in a Thai face (`crate::appearance_leading`).

use pdfcraft_cos::Document;
use pdfcraft_fonts::ShapedScript;
use pdfcraft_fonts::shaped_text::thai_reach_in;

use super::*;

/// The size the appearance `ap` is drawn at, and its baselines from the top down (shaped Thai
/// writes a `Tm` per cluster, all on the line's baseline).
fn size_and_baselines(ap: &str) -> (f64, Vec<f64>) {
    let size: f64 = ap.split(" Tf").next().and_then(|s| s.rsplit(' ').next()).and_then(|s| s.parse().ok()).unwrap();
    let mut ys: Vec<f64> = ap.split(" Tm").filter_map(|s| s.rsplit(' ').next()?.parse().ok()).collect();
    ys.sort_by(|a, b| b.total_cmp(a));
    ys.dedup_by(|a, b| (*a - *b).abs() < 1e-6);
    (size, ys)
}

/// The Thai face field `name`'s `/DA` font draws with.
fn face_of(doc: &Document, name: &str) -> ShapedScript {
    let f = field(&fields(doc), name).clone();
    crate::author::thai_script_of(doc, &appearance::parse_da(&f.da).font)
}

fn shown(doc: &Document, name: &str) -> String {
    ap(doc, &field(&fields(doc), name).widgets[0])
}

/// Two lines of stacked Thai, the first with lower vowels and the second with tone marks over
/// upper vowels: the first line's ink ends above where the second's begins, in the field's chosen
/// Thai face and in the default face a Helvetica field falls back on.
#[test]
fn stacked_thai_lines_in_a_multiline_field_do_not_overlap() {
    let Some(sarabun) = pdfcraft_fonts::thai_faces::sarabun() else { return };
    let mut doc = fixture();
    // "notes": multiline, 10 pt, 200 x 80. A copy keeps Helvetica.
    copy_field(&mut doc, "notes", 0, 0, [300.0, 600.0, 500.0, 680.0], "latin").unwrap();
    set_props(&mut doc, "notes", &thai_font(sarabun)).unwrap();
    for name in ["notes", "latin"] {
        set_value(&mut doc, name, &FieldValue::Text("ฐู ญุ\nปี่ กิ้ง".into())).unwrap();
        let face = if name == "notes" { face_of(&doc, name) } else { ShapedScript::Thai };
        let (size, ys) = size_and_baselines(&shown(&doc, name));
        assert_eq!(ys.len(), 2, "{name}: two lines, {ys:?}");
        let low = thai_reach_in("ฐู ญุ", face).unwrap()[0];
        let high = thai_reach_in("ปี่ กิ้ง", face).unwrap()[1];
        assert!(
            ys[0] + low * size >= ys[1] + high * size - 1e-3,
            "{name}: line 1's lower vowels end at {} but line 2's tone marks reach {}",
            ys[0] + low * size,
            ys[1] + high * size
        );
    }
}

/// Lines without Thai keep the spacing Helvetica lines have, in a Thai-face field too; Thai lines
/// are further apart than that.
#[test]
fn latin_lines_keep_their_spacing_and_thai_lines_open_up() {
    let Some(sarabun) = pdfcraft_fonts::thai_faces::sarabun() else { return };
    let mut doc = fixture();
    copy_field(&mut doc, "notes", 0, 0, [300.0, 600.0, 500.0, 680.0], "latin").unwrap();
    set_props(&mut doc, "notes", &thai_font(sarabun)).unwrap();
    let gap = |doc: &Document, name: &str| {
        let (_, ys) = size_and_baselines(&shown(doc, name));
        ys[0] - ys[1]
    };
    set_value(&mut doc, "latin", &FieldValue::Text("Hello\nWorld".into())).unwrap();
    set_value(&mut doc, "notes", &FieldValue::Text("Hello\nWorld".into())).unwrap();
    let helvetica = gap(&doc, "latin");
    assert!((gap(&doc, "notes") - helvetica).abs() < 1e-3, "Latin in a Thai-face field: {} vs {helvetica}", gap(&doc, "notes"));
    set_value(&mut doc, "notes", &FieldValue::Text("ปี่ กิ้ง\nฐู ญุ".into())).unwrap();
    assert!(gap(&doc, "notes") > helvetica, "Thai lines: {} vs {helvetica}", gap(&doc, "notes"));
}

/// A short auto-size multi-line field in a Thai face picks a size at which every line's stacked
/// marks stay inside the box.
#[test]
fn a_short_auto_sized_thai_field_keeps_its_lines_inside() {
    let Some(sarabun) = pdfcraft_fonts::thai_faces::sarabun() else { return };
    let mut doc = one_page();
    let height = 30.0;
    add_field(&mut doc, 0, [20.0, 20.0, 220.0, 20.0 + height], &NewField::Text { multiline: true }, Some("short")).unwrap();
    set_props(&mut doc, "short", &thai_font(sarabun)).unwrap();
    set_value(&mut doc, "short", &FieldValue::Text("ปี่ ฐู\nกิ้ง ญุ".into())).unwrap();
    let face = face_of(&doc, "short");
    let f = field(&fields(&doc), "short").clone();
    assert!(appearance::parse_da(&f.da).size == 0.0, "an automatic size: {}", f.da);
    assert_eq!(appearance::value_overflow(&doc, &f, &f.widgets[0]), None, "both lines fit");
    let (size, ys) = size_and_baselines(&shown(&doc, "short"));
    assert_eq!(ys.len(), 2, "{ys:?}");
    let top = ys[0] + thai_reach_in("ปี่ ฐู", face).unwrap()[1] * size;
    let bottom = ys[1] + thai_reach_in("กิ้ง ญุ", face).unwrap()[0] * size;
    assert!(top <= height + 1e-3 && bottom >= -1e-3, "ink from {bottom} to {top} in {height} at {size} pt");
}

/// What a field that doesn't scroll accepts ([`appearance::TextBox::fits`]) is what its appearance
/// draws without cutting lines off, with Thai lines spaced as drawn.
#[test]
fn a_thai_field_takes_the_lines_its_appearance_draws() {
    let Some(sarabun) = pdfcraft_fonts::thai_faces::sarabun() else { return };
    let mut doc = fixture();
    set_props(&mut doc, "notes", &thai_font(sarabun)).unwrap();
    for n in 1..=7 {
        let text = vec!["ปี่ ฐู"; n].join("\n");
        set_value(&mut doc, "notes", &FieldValue::Text(text.clone())).unwrap();
        let f = field(&fields(&doc), "notes").clone();
        let cut = appearance::value_overflow(&doc, &f, &f.widgets[0]).is_some();
        let fits = appearance::text_box(&doc, &f, &f.widgets[0]).fits(&text);
        assert_eq!(fits, !cut, "{n} lines: fits {fits}, cut off {cut}");
    }
}

/// What a screen that lays a field out itself is told to space its lines by
/// ([`appearance::thai_text_leading`]) is the page appearance's own spacing: wider for Thai in a
/// Thai face, and nothing to change for Latin.
#[test]
fn screens_are_told_the_spacing_the_page_draws() {
    let Some(sarabun) = pdfcraft_fonts::thai_faces::sarabun() else { return };
    let mut doc = fixture();
    set_props(&mut doc, "notes", &thai_font(sarabun)).unwrap();
    let thai = "ปี่ กิ้ง\nฐู ญุ";
    set_value(&mut doc, "notes", &FieldValue::Text(thai.into())).unwrap();
    let f = field(&fields(&doc), "notes").clone();
    let (size, ys) = size_and_baselines(&shown(&doc, "notes"));
    let lead = appearance::thai_text_leading(&f.widgets[0], thai).expect("Thai is spaced wider");
    assert!((lead * size - (ys[0] - ys[1])).abs() < 1e-3, "{lead} em at {size} pt, drawn {ys:?}");
    assert_eq!(appearance::thai_text_leading(&f.widgets[0], "Hello\nWorld"), None);
}

/// Reading the fields names a multi-line field's Thai face by its `/DA` font's `/BaseFont` alone:
/// a font program embedded under a name no Thai face has is not read (nor registered) to find it,
/// so the field is spaced for the default Thai face, not the embedded one.
#[test]
fn reading_fields_does_not_read_embedded_font_programs() {
    use pdfcraft_cos::{Dict, ObjRef, Object, PdfString, Stream};
    let Some(sarabun) = pdfcraft_fonts::thai_faces::sarabun() else { return };
    let mut doc = fixture();
    let program = doc.add(Object::Stream(Stream::flate(Dict::new(), pdfcraft_fonts::thai_faces::bytes(sarabun))));
    let mut descriptor = Dict::new();
    descriptor.set(b"Type".to_vec(), Object::name("FontDescriptor"));
    descriptor.set(b"FontFile2".to_vec(), Object::Ref(program));
    let descriptor = doc.add(Object::Dict(descriptor));
    let mut cid = Dict::new();
    cid.set(b"Type".to_vec(), Object::name("Font"));
    cid.set(b"Subtype".to_vec(), Object::name("CIDFontType2"));
    cid.set(b"FontDescriptor".to_vec(), Object::Ref(descriptor));
    let cid = doc.add(Object::Dict(cid));
    let mut font = Dict::new();
    font.set(b"Type".to_vec(), Object::name("Font"));
    font.set(b"Subtype".to_vec(), Object::name("Type0"));
    font.set(b"BaseFont".to_vec(), Object::name("PCNoSuchThaiFace"));
    font.set(b"Encoding".to_vec(), Object::name("Identity-H"));
    font.set(b"DescendantFonts".to_vec(), Object::Array(vec![Object::Ref(cid)]));
    let font = doc.add(Object::Dict(font));
    let mut fonts = Dict::new();
    fonts.set(b"Helv".to_vec(), Object::Ref(ObjRef::new(5, 0)));
    fonts.set(b"PCX".to_vec(), Object::Ref(font));
    let mut dr = Dict::new();
    dr.set(b"Font".to_vec(), Object::Dict(fonts));
    doc.update_dict(ObjRef::new(4, 0), |d| d.set(b"DR".to_vec(), Object::Dict(dr))).unwrap();
    doc.update_dict(ObjRef::new(11, 0), |d| d.set(b"DA".to_vec(), PdfString::text("/PCX 10 Tf 0 g"))).unwrap();
    let f = field(&fields(&doc), "notes").clone();
    assert_eq!(appearance::parse_da(&f.da).font, "PCX", "{}", f.da);
    let default = appearance::thai_ink_leading(ShapedScript::Thai);
    let embedded = appearance::thai_ink_leading(pdfcraft_fonts::thai_faces::script(sarabun));
    assert_ne!(default, embedded, "the two faces space Thai differently");
    assert_eq!(f.widgets[0].thai_leading, default, "spaced for the default Thai face");
}

/// However far a face's glyphs claim to reach, the spacing stays finite and within a ceiling.
#[test]
fn thai_spacing_is_finite_and_bounded() {
    for face in [ShapedScript::Thai, ShapedScript::ThaiSarabun] {
        if let Some(lead) = appearance::thai_ink_leading(face) {
            assert!(lead.is_finite() && (1.15..=2.5).contains(&lead), "{face:?}: {lead}");
        }
    }
}
