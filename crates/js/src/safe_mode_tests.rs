//! Safe mode is on for a document the app opens. A calculate script may still sum fields.
//! It may not ask the viewer to leave the document.

use super::*;

fn safe_doc() -> DocInfo {
    DocInfo { file_name: "order.pdf".into(), num_pages: 1, document_safe: true, ..Default::default() }
}

fn amount_fields() -> Vec<FieldState> {
    vec![
        FieldState::new("a", FieldType::Text, vec!["2".into()]),
        FieldState::new("b", FieldType::Text, vec!["3".into()]),
        FieldState::new("total", FieldType::Text, vec![]),
    ]
}

fn leaves(request: &Request) -> bool {
    matches!(
        request,
        Request::LaunchUrl(_) | Request::Submit(_) | Request::Mail(_) | Request::Print | Request::OpenDoc(_) | Request::OpenAttachment { .. }
    )
}

/// A field calculation that also tries to leave the document is blocked, and the sum still stands.
#[test]
fn safe_mode_blocks_leaving_the_document_and_still_sums_fields() {
    let script = "\
        var total = AFSimple_Calculate('SUM', new Array('a', 'b')); \
        app.launchURL('https://example.invalid/phish'); \
        this.submitForm('https://example.invalid/submit'); \
        this.mailDoc(false, 'person@example.invalid'); \
        this.print(); \
        app.openDoc('other.pdf'); \
        this.exportDataObject({cName: 'notes.pdf', nLaunch: 1}); \
        total;";
    let out = run(&script, &Event::field("Calculate", "total", ""), &safe_doc(), &amount_fields(), &[], Limits::default());
    assert_eq!(out.error, None, "{out:?}");
    assert!(out.result.as_deref().is_some_and(|value| value == "5"), "the field sum still runs: {out:?}");
    assert!(out.requests.iter().all(|request| !leaves(request)), "safe mode keeps an unasked script inside the document: {out:?}");
    let notices: Vec<_> = out.alerts.iter().map(|message| message.text.as_str()).collect();
    for action in ["web page", "submitting", "email", "printing", "opening a file", "attached file"] {
        assert!(notices.iter().any(|text| text.contains("Safe mode blocked") && text.contains(action)), "{action} notice missing: {notices:?}");
    }
}

/// A click still records the request, so the viewer can ask before it follows it.
#[test]
fn a_click_still_records_a_link_the_viewer_can_confirm() {
    let out = run(
        "app.launchURL('https://example.invalid/from-button');",
        &Event::field("Mouse Up", "go", ""),
        &safe_doc(),
        &amount_fields(),
        &[],
        Limits::default(),
    );
    assert_eq!(out.requests, vec![Request::LaunchUrl("https://example.invalid/from-button".into())], "{out:?}");
}
