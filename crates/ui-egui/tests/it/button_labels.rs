//! Buttons with room to spare show their whole label ("Open…", not "Op…"). The framework elides by drawing a
//! shortened string, so this reads the text actually painted.

use egui_kittest::Harness;
use pdfcraft_ui_egui::PdfCraftApp;

fn texts(shape: &egui::Shape, out: &mut Vec<String>) {
    match shape {
        egui::Shape::Text(text) => out.push(text.galley.rows.iter().flat_map(|row| row.row.glyphs.iter().map(|g| g.chr)).collect()),
        egui::Shape::Vec(shapes) => shapes.iter().for_each(|s| texts(s, out)),
        _ => {}
    }
}

#[test]
fn home_screen_buttons_are_not_cut_in_a_wide_window() {
    let mut cut = Vec::new();
    for scale in [1.0f32, 1.5, 2.0] {
        let mut h: Harness<'_, PdfCraftApp> =
            Harness::builder().with_size(egui::vec2(1280.0, 800.0)).with_pixels_per_point(scale).build_eframe(move |cc| {
                crate::support::install_runtime(&cc.egui_ctx);
                let mut app = crate::control::new_app();
                app.set_option(&cc.egui_ctx, "language", "en").unwrap();
                // oPDF fork: even with the community card's flag open, Home shows no community card.
                app.community_card_closed = false;
                app
            });
        h.run_steps(6);
        let mut painted = Vec::new();
        h.output().shapes.iter().for_each(|clipped| texts(&clipped.shape, &mut painted));
        for want in ["Open…", "Find tools and commands"] {
            if !painted.iter().any(|t| t == want) {
                let near: Vec<&String> = painted.iter().filter(|t| t.ends_with('…') || t.ends_with("...")).collect();
                cut.push(format!("@{scale}: {want:?} not painted whole; shortened texts: {near:?}"));
            }
        }
        // oPDF fork: no Discord button in the title bar and no Discord button on Home.
        for gone in ["Discord", "Join our Discord"] {
            assert!(!painted.iter().any(|t| t.contains(gone)), "@{scale}: {gone:?} is painted");
        }
    }
    let mut h: Harness<'_, PdfCraftApp> = Harness::builder().with_size(egui::vec2(1280.0, 800.0)).build_eframe(move |cc| {
        crate::support::install_runtime(&cc.egui_ctx);
        let mut app = crate::control::new_app();
        app.set_option(&cc.egui_ctx, "language", "th").unwrap();
        // oPDF fork: even with the community card's flag open, Home shows no community card.
        app.community_card_closed = false;
        app
    });
    h.run_steps(6);
    let mut painted = Vec::new();
    h.output().shapes.iter().for_each(|clipped| texts(&clipped.shape, &mut painted));
    // The community and GitHub buttons carry the product or Discord name: cut, they end in the ellipsis.
    cut.extend(
        painted.iter().filter(|t| t.ends_with('…') && (t.contains("Disco") || t.contains("DTH") || t.contains("Git"))).map(|t| format!("th: {t:?}")),
    );
    eprintln!("th shortened or ellipsis texts: {:?}", painted.iter().filter(|t| t.ends_with('…')).collect::<Vec<_>>());
    assert!(!painted.iter().any(|t| t.contains("Discord")), "th: a Discord label is painted");
    assert!(cut.is_empty(), "cut labels: {cut:#?}");
}

/// A notification with a Thai file name is painted whole, in an English and a Thai interface.
#[test]
fn a_notification_with_a_thai_file_name_is_painted_whole() {
    let name = "\u{e23}\u{e48}\u{e32}\u{e07} TOR \u{e23}\u{e30}\u{e1a}\u{e1a} DPA Phase 3 1.1 (30\u{e1e}.\u{e04}.67) \u{e2a}\u{e48}\u{e07}\u{e43}\u{e2b}\u{e49}\u{e01}\u{e23}\u{e23}\u{e21}\u{e01}\u{e32}\u{e23}.pdf";
    for code in ["en", "th"] {
        let mut h: Harness<'_, PdfCraftApp> = Harness::builder().with_size(egui::vec2(1280.0, 800.0)).build_eframe(move |cc| {
            crate::support::install_runtime(&cc.egui_ctx);
            let mut app = crate::control::new_app();
            app.set_option(&cc.egui_ctx, "language", code).unwrap();
            app
        });
        h.run_steps(3);
        h.state_mut().notify(format!("Saved {name}"));
        h.run_steps(12);
        let mut painted = Vec::new();
        h.output().shapes.iter().for_each(|clipped| texts(&clipped.shape, &mut painted));
        let toast: Vec<&String> = painted.iter().filter(|t| t.starts_with("Saved")).collect();
        let squeeze = |t: &str| t.chars().filter(|c| !c.is_whitespace()).collect::<String>();
        assert!(toast.iter().any(|t| squeeze(t).ends_with(".pdf")), "{code}: notification not painted whole: {toast:?}");
    }
}
