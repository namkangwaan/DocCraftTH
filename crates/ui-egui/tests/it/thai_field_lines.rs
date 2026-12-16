//! Typing several lines of Thai into a multi-line form field: the editor spaces the lines as the
//! page appearance does, so tone marks over upper vowels stay clear of the lower vowels of the
//! line above. Latin keeps the editor's own rows.

use egui_kittest::Harness;
use egui_kittest::kittest::Queryable;
use pdfcraft_ui_egui::PdfCraftApp;

/// Two multi-line fields 12 pt, 300 x 120: `thai` is set in Sarabun, `latin` keeps Helvetica.
fn two_notes() -> Vec<u8> {
    let objs = [
        "<< /Type /Catalog /Pages 2 0 R /AcroForm << /Fields [4 0 R 6 0 R] /DA (/Helv 12 Tf 0 g) /DR << /Font << /Helv 5 0 R >> >> >> >>",
        "<< /Type /Pages /Kids [3 0 R] /Count 1 /MediaBox [0 0 600 800] >>",
        "<< /Type /Page /Parent 2 0 R /Annots [4 0 R 6 0 R] >>",
        "<< /Type /Annot /Subtype /Widget /FT /Tx /T (thai) /Ff 4096 /Rect [50 600 350 720] /P 3 0 R /F 4 >>",
        "<< /Type /Font /Subtype /Type1 /BaseFont /Helvetica /Encoding /WinAnsiEncoding >>",
        "<< /Type /Annot /Subtype /Widget /FT /Tx /T (latin) /Ff 4096 /Rect [50 400 350 520] /P 3 0 R /F 4 >>",
    ];
    let mut out = b"%PDF-1.7\n".to_vec();
    let mut offsets = Vec::new();
    for (i, o) in objs.iter().enumerate() {
        offsets.push(out.len());
        out.extend_from_slice(format!("{} 0 obj\n{o}\nendobj\n", i + 1).as_bytes());
    }
    let xref = out.len();
    out.extend_from_slice(format!("xref\n0 {}\n0000000000 65535 f \n", objs.len() + 1).as_bytes());
    for o in offsets {
        out.extend_from_slice(format!("{o:010} 00000 n \n").as_bytes());
    }
    out.extend_from_slice(format!("trailer\n<< /Size {} /Root 1 0 R >>\nstartxref\n{xref}\n%%EOF\n", objs.len() + 1).as_bytes());
    out
}

fn harness() -> Harness<'static, PdfCraftApp> {
    let mut h = Harness::builder().with_size(egui::vec2(1400.0, 900.0)).build_eframe(|cc| {
        crate::support::install_runtime(&cc.egui_ctx);
        let mut app = crate::control::new_app();
        app.set_option(&egui::Context::default(), "language", "en").unwrap();
        app.open_bytes(&egui::Context::default(), "notes.pdf", None, two_notes()).unwrap();
        app.set_option(&egui::Context::default(), "zoom", "150").unwrap();
        app
    });
    crate::support::settle(&mut h);
    h
}

fn field(h: &Harness<'static, PdfCraftApp>, name: &str) -> pdfcraft_engine::FormField {
    let s = h.state();
    s.session.get(s.views[0].id).unwrap().form.iter().find(|f| f.name == name).unwrap().clone()
}

fn click_at(h: &mut Harness<'static, PdfCraftApp>, at: egui::Pos2) {
    h.hover_at(at);
    h.run_steps(1);
    h.drag_at(at);
    h.run_steps(1);
    h.drop_at(at);
    h.run_steps(3);
}

/// The editor's rows (its text runs showing one of `lines`), from the top.
fn rows(h: &Harness<'static, PdfCraftApp>, lines: &[&str]) -> Vec<egui::Rect> {
    let mut rows: Vec<egui::Rect> = h
        .query_all_by(|n| n.role() == egui::accesskit::Role::TextRun && n.value().is_some_and(|v| lines.contains(&v.trim_end())))
        .map(|n| n.rect())
        .collect();
    rows.sort_by(|a, b| a.top().total_cmp(&b.top()));
    rows
}

/// Click into field `name`, type `lines` with Enter between them, and return the tops of the
/// editor's rows (from the top) and its screen font size.
fn typed_rows(h: &mut Harness<'static, PdfCraftApp>, name: &str, lines: &[&str]) -> (Vec<f32>, f32) {
    let at = {
        let s = h.state();
        let doc = s.session.get(s.views[0].id).unwrap();
        let f = doc.form.iter().find(|f| f.name == name).unwrap();
        pdfcraft_ui_egui::forms_ui::field_screen_rect(&s.views[0], &doc.info, f, 0).expect("on screen").center()
    };
    click_at(h, at);
    for (i, line) in lines.iter().enumerate() {
        if i > 0 {
            h.key_press(egui::Key::Enter);
            h.run_steps(1);
        }
        h.event(egui::Event::Text((*line).into()));
        h.run_steps(2);
    }
    let text = h.state().views[0].session.forms.focus.clone().expect("the editor is open").text;
    assert_eq!(text, lines.join("\n"), "typed as given");
    let f = field(h, name);
    let painter = egui::Painter::new(h.ctx.clone(), egui::LayerId::background(), egui::Rect::EVERYTHING);
    let font = pdfcraft_ui_egui::forms_ui::field_text_size(&painter, &f, &f.widgets[0], &text);
    (rows(h, lines).iter().map(|r| r.top()).collect(), font)
}

/// Rows of Thai are at least as far apart on screen as the interface font's stacked Thai marks
/// need and as the page appearance spaces them, in a Sarabun field and in a Helvetica field alike,
/// and a click on a row puts the caret on it; rows of Latin keep the editor's own spacing.
#[test]
fn typed_thai_lines_are_spaced_as_the_page_spaces_them() {
    let Some(sarabun) = pdfcraft_fonts::thai_faces::sarabun() else { return };
    let mut h = harness();
    let ctx = h.ctx.clone();
    let props = pdfcraft_engine::FieldProps {
        appearance: Some(pdfcraft_engine::FieldLookPatch { font: Some(pdfcraft_engine::FieldFont::Thai(sarabun)), ..Default::default() }),
        ..Default::default()
    };
    h.state_mut().apply_edit(&ctx, pdfcraft_engine::Edit::SetFieldProps { name: "thai".into(), props: Box::new(props) });
    h.run_steps(3);

    let thai = ["ฐู ญุ", "ปี่ กิ้ง"];
    let (tops, font) = typed_rows(&mut h, "thai", &thai);
    assert_eq!(tops.len(), 2, "one text run a line: {tops:?}");
    let page = pdfcraft_engine::form_appearance::thai_text_leading(&field(&h, "thai").widgets[0], &thai.join("\n")).expect("Thai spaced wider");
    // The interface draws Thai in Sarabun, which leads its fonts in a build that has it.
    let screen = pdfcraft_engine::form_appearance::thai_ink_leading(pdfcraft_fonts::ShapedScript::ThaiSarabun).expect("Sarabun draws Thai");
    // Screen points per page point at 150 %.
    let zoom = 1.5 * 96.0 / 72.0;
    let gap = (tops[1] - tops[0]) / zoom;
    let need = page.max(screen) as f32 * font;
    assert!(gap >= need - 0.05, "rows {gap} pt apart, {need} pt needed at {font} pt");
    // A click at the start of the second row puts the caret there, on that row.
    let second = rows(&h, &thai)[1];
    click_at(&mut h, second.left_top() + egui::vec2(1.0, second.height() / 2.0));
    h.event(egui::Event::Text("X".into()));
    h.run_steps(2);
    let text = h.state().views[0].session.forms.focus.clone().expect("the editor is open").text;
    assert_eq!(text, "ฐู ญุ\nXปี่ กิ้ง", "typed at the click");
    h.key_press(egui::Key::Escape);
    h.run_steps(3);

    let latin = ["Hello", "World"];
    let (tops, font) = typed_rows(&mut h, "latin", &latin);
    assert_eq!(tops.len(), 2, "one text run a line: {tops:?}");
    let painter = egui::Painter::new(h.ctx.clone(), egui::LayerId::background(), egui::Rect::EVERYTHING);
    let own = painter.layout("Hello\nWorld".into(), egui::FontId::proportional(font * zoom), egui::Color32::BLACK, f32::INFINITY);
    let own_gap = own.rows[1].pos.y - own.rows[0].pos.y;
    assert!(((tops[1] - tops[0]) - own_gap).abs() < 0.05, "Latin rows {} apart, the editor's own {own_gap}", tops[1] - tops[0]);
    h.key_press(egui::Key::Escape);
    h.run_steps(3);

    // Thai typed into the Helvetica field: the page draws it in the default Thai face, the screen
    // in Sarabun; the rows make room for both.
    let (tops, font) = typed_rows(&mut h, "latin", &thai);
    assert_eq!(tops.len(), 2, "one text run a line: {tops:?}");
    let page = pdfcraft_engine::form_appearance::thai_text_leading(&field(&h, "latin").widgets[0], &thai.join("\n")).unwrap_or(1.15);
    let gap = (tops[1] - tops[0]) / zoom;
    let need = page.max(screen) as f32 * font;
    assert!(gap >= need - 0.05, "Helvetica field: rows {gap} pt apart, {need} pt needed at {font} pt");
    assert!(gap > own_gap / zoom, "wider than Latin rows: {gap} vs {}", own_gap / zoom);
}
