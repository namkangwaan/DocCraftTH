//! Community links: the About dialog shows the credits, and the home screen's community card
//! closes for the run.

use egui_kittest::Harness;
use egui_kittest::kittest::Queryable;
use pdfcraft_ui_egui::PdfCraftApp;

fn harness(setup: impl FnOnce(&mut PdfCraftApp) + 'static) -> Harness<'static, PdfCraftApp> {
    let mut h = Harness::builder().with_size(egui::vec2(1400.0, 900.0)).build_eframe(move |cc| {
        crate::support::install_runtime(&cc.egui_ctx);
        {
            let mut app = crate::control::new_app();
            app.set_option(&egui::Context::default(), "language", "en").unwrap();
            setup(&mut app);
            app
        }
    });
    h.run_steps(4);
    h
}

/// Labels of the ArtCraft community links this fork took off the screen.
const COMMUNITY_LABELS: [&str; 7] = [
    "Join the ArtCraft community",
    "Join our Discord",
    "Join the ArtCraft Discord",
    "Discord",
    "ArtCraft website",
    "PdfCraft web page",
    "oPDF web page",
];

fn shows_no_community_links(h: &Harness<'static, PdfCraftApp>, place: &str) {
    for label in COMMUNITY_LABELS {
        assert!(h.query_all_by_label(label).next().is_none(), "{place} shows {label:?}");
    }
    assert!(h.query_all_by_label_contains("Discord").next().is_none(), "{place} names Discord");
}

#[test]
fn home_shows_no_community_card() {
    // oPDF fork: Home has no ArtCraft community card, even with the card's flag open.
    let h = harness(|app| app.community_card_closed = false);
    shows_no_community_links(&h, "Home");
    let fresh = harness(|_| {});
    shows_no_community_links(&fresh, "a fresh Home");
}

#[test]
fn help_menu_has_no_community_links() {
    let app = crate::control::new_app();
    let bar = app.menu_bar(&egui::Context::default());
    for item in bar.items() {
        let id = item.command.id.as_str();
        assert!(!["help.discord", "help.website", "help.app_page"].contains(&id), "the menus list {id}");
        let label = format!("{:?}", item.label);
        assert!(!label.contains("Discord") && !label.contains("ArtCraft website"), "the menus show {label}");
    }
}

#[test]
fn about_shows_no_community_links_or_artcraft_marks_but_keeps_the_credit() {
    let mut h = harness(|app| app.set_option(&egui::Context::default(), "dialog", "about").unwrap());
    settled(&mut h, "Contributors");
    shows_no_community_links(&h, "About");
    // oPDF fork (docs/brand/LICENSE-brand.txt): no ArtCraft mark or wordmark picture, a plain-text credit instead.
    assert!(h.query_all_by_label("ArtCraft").next().is_none(), "About draws an ArtCraft mark or wordmark");
    assert!(h.query_all_by_label_contains("Based on PdfCraft by the ArtCraft team").next().is_some(), "About credits PdfCraft in text");
    assert!(h.query_all_by_label_contains("Rendering: hayro").next().is_some(), "About keeps the built-with credit");
    assert!(h.query_all_by_label_contains("MIT OR Apache-2.0").next().is_some(), "About keeps the licence");
    assert!(h.query_all_by_label("oPDF on GitHub").next().is_some(), "About keeps the source link");
}

/// Runs frames until the node labelled `label` exists and has stopped moving, then returns it. A table row is named by
/// its first cell, so a name may be the row's and its cell's: the first (outer) node is the one returned.
///
/// The About dialog is a modal centred on its own size, and switching tabs changes that size, so
/// for a few frames afterwards the modal grows and recentres and every control in it moves. A
/// fixed number of frames is a guess at how long that takes: it was too few after the 0.5.0
/// contributors refresh (78 names instead of 5) on some machines, the click on Table landed where
/// the button had been, and the table never opened (#671).
fn settled<'a>(h: &'a mut Harness<'static, PdfCraftApp>, label: &'a str) -> egui_kittest::Node<'a> {
    let mut last = None;
    for _ in 0..60 {
        h.run_steps(1);
        let now = h.query_all_by_label(label).next().map(|n| n.rect());
        if now.is_some() && now == last {
            return h.query_all_by_label(label).next().expect("the node was just found");
        }
        last = now;
    }
    panic!("{label:?} never appeared or never stopped moving");
}

#[test]
fn about_dialog_has_contributors_and_models_tabs() {
    let mut h = harness(|app| app.set_option(&egui::Context::default(), "dialog", "about").unwrap());
    settled(&mut h, "Contributors").click();
    // The owner is always in the compiled-in credits (contributors/contributors.json), shown by username.
    settled(&mut h, "@echelon");
    settled(&mut h, "Table").click();
    settled(&mut h, "PRs");
    settled(&mut h, "Display name").click();
    settled(&mut h, "Brandon Thomas");
    settled(&mut h, "Models").click();
    h.run_steps(4);
    assert!(h.query_all_by_label("Anthropic").count() >= 1);
}

#[test]
fn embedded_mode_hides_community_links_and_discord_button() {
    let h = harness(|app| {
        app.embedded = true;
    });
    shows_no_community_links(&h, "embedded mode");
    assert!(h.query_by_label("oPDF on GitHub").is_none());
}

#[test]
fn set_option_embedded_configures_flag() {
    let mut app = crate::control::new_app();
    let ctx = egui::Context::default();
    assert!(!app.embedded);
    app.set_option(&ctx, "embedded", "true").unwrap();
    assert!(app.embedded);
    app.set_option(&ctx, "embedded", "off").unwrap();
    assert!(!app.embedded);
    app.set_option(&ctx, "embedded", "1").unwrap();
    assert!(app.embedded);
    app.set_option(&ctx, "embedded", "0").unwrap();
    assert!(!app.embedded);
    app.set_option(&ctx, "embedded", "on").unwrap();
    assert!(app.embedded);
    app.set_option(&ctx, "embedded", "false").unwrap();
    assert!(!app.embedded);
    for value in ["yes", ""] {
        assert!(app.set_option(&ctx, "embedded", value).is_err());
        assert!(!app.embedded, "a refused value leaves the flag unchanged");
    }
}
