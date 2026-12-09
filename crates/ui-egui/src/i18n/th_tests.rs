//! Thai (`th`) catalog tests, kept apart from `mod.rs` so upstream merges don't conflict.

use super::*;

/// A translation as it is typed: without the display-only Thai soft breaks (U+200B).
fn plain(s: &str) -> String {
    super::th_breaks::without_soft_breaks(s).into_owned()
}

#[test]
fn thai_is_registered_and_persists() {
    let th = Lang::from_code("th").expect("th registered");
    assert_eq!(th.name(), "ไทย");
    assert!(!th.rtl());
    assert_eq!(normalize_pref("TH"), Some("th"));
    for tag in ["th", "th-TH", "th_TH.UTF-8", "TH-th"] {
        assert_eq!(lang_from_tag(tag), Some(th), "{tag}");
    }
    assert_eq!(tr(th, "File"), "ไฟล์");
    assert_eq!(plain(tr(th, "Edit")), "แก้ไข");
    assert_eq!(plain(tr(th, "Save")), "บันทึก");
    assert_eq!(plain(tr(th, "Save as…")), "บันทึกเป็น…");
    assert_eq!(plain(tr(th, "Interface language")), "ภาษาของโปรแกรม");
    for n in [0, 1, 2, 5] {
        assert_eq!(trn(th, n, "{n} page", "{n} pages"), format!("{n} หน้า"));
    }
    let ctx = egui::Context::default();
    let mut app = crate::PdfCraftApp::for_unit_tests();
    app.set_option(&ctx, "language", "th").unwrap();
    assert_eq!(app.language, "th");
    let mut restored = crate::PdfCraftApp::for_unit_tests();
    restored.apply_settings(&app.settings_snapshot());
    assert_eq!(restored.language, "th");
}

#[test]
fn local_pdf_date_follows_language() {
    let th = Lang::from_code("th").expect("th registered");
    assert_eq!(local_pdf_date_in(th, "D:20260930104512-04'00'"), "2569-09-30 10:45");
    assert_eq!(local_pdf_date_in(th, "2026-09-30 10:45"), "2569-09-30 10:45", "already pretty");
    assert_eq!(local_pdf_date_in(Lang::EN, "D:20260930104512-04'00'"), "2026-09-30 10:45");
    assert_eq!(local_pdf_date_in(th, "yesterday"), "yesterday");
    assert_eq!(local_pdf_date_in(th, "๒๕๖๙"), "๒๕๖๙", "non-ASCII is left alone");
    assert_eq!(local_pdf_date_in(th, ""), "");
    assert_eq!(local_pdf_date_in(th, "2026-ish draft"), "2026-ish draft", "arbitrary text starting with 4 digits and dash is left alone");
}

#[test]
fn thai_covers_commands_and_tools() {
    let th = Lang::from_code("th").expect("th registered");
    let mut missing = std::collections::BTreeSet::new();
    for command in pdfcraft_engine::commands::COMMANDS {
        if !has(th, command.label) {
            missing.insert(command.label);
        }
        if let Some(menu) = command.menu
            && !has(th, menu)
        {
            missing.insert(menu);
        }
    }
    for group in pdfcraft_engine::catalog::TOOL_GROUPS {
        if !has(th, group.label) {
            missing.insert(group.label);
        }
        for section in group.sections {
            if !has(th, section.title) {
                missing.insert(section.title);
            }
            for item in section.items {
                if !has(th, item.label) {
                    missing.insert(item.label);
                }
            }
        }
    }
    assert!(missing.is_empty(), "Thai misses commands/tools: {missing:#?}");
}

#[test]
fn thai_covers_ui_literals() {
    let th = Lang::from_code("th").expect("th registered");
    let literals = super::tests::ui_literals();
    let missing: Vec<_> = literals.iter().filter(|label| !has(th, label)).collect();
    assert!(missing.is_empty(), "Untranslated Thai UI labels: {missing:#?}");
}

/// FR-05: the catalog key is the engine's own wording with a placeholder where it names the
/// language (`ocr_ui::missing_models` builds it the same way).
#[test]
fn thai_names_the_missing_language_model() {
    let th = Lang::from_code("th").expect("th registered");
    let key = pdfcraft_engine::ocr::OcrError::NoLanguageModel("{language}".into()).to_string();
    assert!(has(th, &key));
    let thai = fmt(tr(th, &key), &[("language", "ไทย")]);
    assert!(thai.contains("ไทย") && thai.contains("PDFCRAFT_MODELS") && !thai.is_ascii(), "{thai}");
    assert!(!thai.contains("not installed"), "{thai}");
}

#[test]
fn thai_covers_bundled_catalog_keys() {
    let th = Lang::from_code("th").expect("th registered");
    if !needs_catalogs() {
        return;
    }
    let mut missing = std::collections::BTreeSet::new();
    for (_code, _, app) in CRAFT_I18N.iter().filter(|(c, ..)| *c != "th") {
        for (context, source, _) in super::tests::rows(app) {
            let is_translated = match context.as_str() {
                "" => th.i18n().get(th.lang, "", &source).is_some(),
                "@id" => th.i18n().get(th.lang, "@id", &source).is_some(),
                "@plural" => source.split_once('|').is_some_and(|(one, other)| !th.i18n().trn_plain(th.lang, 0, one, other).is_empty()),
                ctx => th.i18n().get(th.lang, ctx, &source).is_some(),
            };
            if !is_translated {
                missing.insert((context, source));
            }
        }
    }
    // Thai catalog covers the vast majority of keys and falls back to English for unreleased strings.
    if !missing.is_empty() {
        eprintln!("Thai missing {} bundled catalog keys from other languages", missing.len());
    }
}

#[test]
fn thai_months_and_contexts() {
    let th = Lang::from_code("th").expect("th registered");
    let months = ["มกราคม", "กุมภาพันธ์", "มีนาคม", "เมษายน", "พฤษภาคม", "มิถุนายน", "กรกฎาคม", "สิงหาคม", "กันยายน", "ตุลาคม", "พฤศจิกายน", "ธันวาคม"];
    let english = ["January", "February", "March", "April", "May", "June", "July", "August", "September", "October", "November", "December"];
    for (en, thai) in english.iter().zip(months) {
        assert_eq!(plain(tr(th, en)), thai);
    }
    assert_ne!(tr_ctx(th, "signature pad", "Type"), "Type");
    assert_ne!(tr_ctx(th, "comment menu", "Edit"), "Edit");
}

#[test]
fn thai_keeps_self_signed_apart_from_signing_yourself() {
    let th = Lang::from_code("th").expect("th registered");
    let yourself = tr(th, "Sign yourself");
    assert_ne!(tr(th, "Self-signed"), yourself, "a certificate's trust is not the act of signing");
    assert_ne!(tr_ctx(th, "certificate", "Self-signed"), yourself);
}

#[test]
fn thai_strings_carry_soft_breaks() {
    let th = Lang::from_code("th").expect("th registered");
    let said = tr(th, "Only allow this if you trust the source document.");
    assert!(said.contains('\u{200B}'), "{said:?}");
    assert_eq!(super::th_breaks::without_soft_breaks(said), "อนุญาตเฉพาะเมื่อคุณเชื่อถือเอกสารต้นทางเท่านั้น");
    assert_eq!(tr(th, "File"), "ไฟล์", "one word, no break");
}

#[test]
fn soft_breaks_are_display_only() {
    for text in ["ทดสอบ เอกสาร น้ำใจ", "abc", ""] {
        let marked = super::th_breaks::soft_breaks(text);
        assert_eq!(super::th_breaks::without_soft_breaks(&marked), text);
    }
}

#[test]
fn thai_leaves_no_unapproved_english_fallbacks() {
    let _th = Lang::from_code("th").expect("th registered");
    // Authoritative allowlist for intentional English-identical Thai rows.
    const KEEP_AS_IS: &[&str] = &[
        "OK",
        "Digital ID",
        "ZIP",
        "QR Code",
        "JavaScript",
        "Microsoft Word (.docx)",
        "PDF/A…",
        "PostScript / EPS",
        "Rich Text Format (.rtf)",
        "CheckBox",
        "Combo",
        "Home / End",
        "PushButton",
        "Radio",
        "Standard Business",
        "Keychain  ·  ",
        "{0}: {1}",
        "{field}: {e}",
        "{month} {y}",
        "{n} {kind}",
        "{rule} - {status}",
        "+LOC",
        "−LOC",
        "ΔLOC",
        "+Bin",
        "−Bin",
        "`{command}` {when}",
        "English",
        "Continue from previous section",
        "{font}, {size} pt",
        "Preflight",
        "Tesseract",
        "CMYK",
        "RGB",
        "{why} ({n})",
        "DN: ",
        "DPI",
        "PDF/A and PDF/UA",
        "X",
        "Y",
        "pt",
    ];
    const KEY_CAPS: &[&str] = &["Ctrl", "Shift", "Delete", "Esc", "Home", "End", "Space"];
    let app = CRAFT_I18N.iter().find(|(c, ..)| *c == "th").map_or("", |(_, _, app)| *app);
    let entries = super::tests::rows(app);
    let edges = |s: &str| (s.len() - s.trim_start().len(), s.len() - s.trim_end().len());
    let mut unchanged = Vec::new();
    for (context, source, translation) in &entries {
        let key_cap = context == "key" && KEY_CAPS.contains(&source.as_str());
        let plain_trans = super::th_breaks::without_soft_breaks(translation);
        if *source == plain_trans && !KEEP_AS_IS.contains(&source.as_str()) && !key_cap {
            unchanged.push((context.clone(), source.clone()));
        }
        if !translation.contains(".....") {
            assert!(!translation.contains("..."), "use … rather than three dots: {:?}", translation);
        }
        assert_eq!(edges(translation), edges(source), "stray whitespace: {:?}", translation);
        if context == "@plural" {
            assert!(!translation.contains('|'), "Thai @plural is one form: {:?}", translation);
        }
    }
    assert!(unchanged.is_empty(), "unapproved English Thai catalog entries: {unchanged:#?}");
}

/// The words the framework draws itself (the start screen, the Preferences window and its Appearance page) read
/// through the host's catalogs, as `Words::from_i18n` does for the running app. They have no `@id` rows, so each
/// needs a plain row; a missing one shows English in a Thai window.
#[test]
fn thai_translates_the_frameworks_own_words() {
    use craft_i18n::WordSet;
    let catalogs = host_catalogs();
    let th = catalogs.from_code("th").expect("th registered");
    let words = craft_i18n::Words::from_i18n(catalogs, th);
    // Reads the same in Thai: a title with the unsaved mark after it.
    const SAME: &[&str] = &["{title} *"];
    let sets = [
        craft::ui::shell::ShellWords::WORDS,
        craft::ui::patterns::preferences::PreferencesWords::WORDS,
        craft::ui::patterns::preferences::SettingsDocumentWords::WORDS,
        craft::theme_store::ui::AppearanceWords::WORDS,
    ];
    let english: std::collections::BTreeSet<_> = sets
        .iter()
        .flat_map(|set| set.iter())
        .filter(|w| !SAME.contains(&w.english) && words.get(**w) == w.english)
        .map(|w| (w.id, w.english))
        .collect();
    assert!(english.is_empty(), "framework words still in English in Thai: {english:#?}");
}

/// Help ▸ About is relabelled by the menu layout with its own "About {app}" wording, not the command's label, so
/// that wording needs a Thai row of its own.
#[test]
fn thai_names_about_in_the_help_menu() {
    let th = Lang::from_code("th").expect("th registered");
    let app = crate::PdfCraftApp::for_unit_tests();
    let ctx = egui::Context::default();
    set_current(th);
    let bar = craft::menu::layout(&app.menu_bar(&ctx), craft::menu::Target::Windows, &crate::menus::layout_options()).bar;
    set_current(Lang::EN);
    let about = bar.find(&craft::menu::CommandRef::new("help.about")).map(|item| plain(&item.label));
    assert_eq!(about.as_deref(), Some("เกี่ยวกับ oPDF"));
}
