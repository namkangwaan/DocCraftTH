//! oPDF fork: the Thai window and the panels around the form tools, checked on the running shell.

use crate::support::AppHarness as _;
use craft::ui::runtime::env::WindowKey;
use craft::ui::runtime::toast;
use egui_kittest::Harness;
use egui_kittest::kittest::Queryable;
use pdfcraft_ui_egui::PdfCraftApp;

/// The app on the host with the embedded catalogs, in `language`, with `pdf` open when given.
fn harness(language: &'static str, pdf: Option<Vec<u8>>) -> Harness<'static, PdfCraftApp> {
    let mut h = Harness::builder().with_size(egui::vec2(1400.0, 900.0)).build_eframe(move |cc| {
        crate::support::install_runtime(&cc.egui_ctx);
        let mut app = crate::control::new_app();
        app.set_option(&egui::Context::default(), "language", language).unwrap();
        if let Some(bytes) = pdf {
            app.open_bytes(&egui::Context::default(), "form.pdf", None, bytes).unwrap();
        }
        app
    });
    crate::support::settle(&mut h);
    h
}

/// The start screen's own words come from the framework; in Thai none of them is left in English.
#[test]
fn thai_start_screen_shows_the_frameworks_words_in_thai() {
    // "Last Opened" shows as the sort list's value, which the tree does not name; the unit test covers it.
    let english = ["Pin Folder…"];
    let h = harness("en", None);
    for label in english {
        assert!(h.query_by_label(label).is_some(), "the English start screen shows {label}");
    }
    let h = harness("th", None);
    for label in english {
        assert!(h.query_by_label(label).is_none(), "the Thai start screen still shows {label}");
    }
}

/// Prepare a form's own controls above the tool list sit inside the panel as the list's rows do, not against its
/// edge.
#[test]
fn form_panel_controls_keep_the_rows_inset() {
    let mut h = harness("en", Some(include_bytes!("../data/form.pdf").to_vec()));
    h.execute("form.prepare");
    h.run_steps(3);
    let check = h.get_by_label("Show tab numbers").rect();
    let row = h.get_by_label("Clear form").rect();
    assert!(check.left() > row.left(), "the checkbox {check:?} starts inside the row's edge {row:?}");
}

/// Picking field tools one after another leaves one placing hint on screen, the last tool's, not a stack of them.
#[test]
fn field_tools_picked_in_turn_show_one_hint() {
    let mut h = harness("en", Some(include_bytes!("../data/form.pdf").to_vec()));
    h.execute("form.prepare");
    h.run_steps(3);
    for tool in ["form.add.text", "form.add.checkbox", "form.add.radio"] {
        h.execute(tool);
        h.run_steps(3);
    }
    let hints: Vec<String> = toast::cards(&h.ctx, &WindowKey::main())
        .iter()
        .map(|card| card.toast.title.as_ref().unwrap_or(&card.toast.message).as_str().to_owned())
        .filter(|text| text.starts_with("Click on the page to add"))
        .collect();
    assert_eq!(hints.len(), 1, "{hints:?}");
    assert!(hints.iter().all(|hint| hint.contains("radio button")), "{hints:?}");
}
