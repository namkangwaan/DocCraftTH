//! Page-open scripts from the untrusted-PDF repros stay inside the document.

use std::path::PathBuf;
use std::sync::Arc;

use super::*;

fn repro(name: &str) -> Vec<u8> {
    let path = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../docs/security/repro").join(name);
    std::fs::read(&path).unwrap_or_else(|e| panic!("read {}: {e}", path.display()))
}

#[test]
fn page_open_launch_url_is_blocked_and_told() {
    let mut session = Session::new();
    let id = session.open("page-open-launchurl.pdf", None, Arc::new(repro("page-open-launchurl.pdf")), None).unwrap();
    assert!(session.take_js_output(id).requests.is_empty(), "opening the file does not itself run the page action");
    let shown = session.show_page(id, 0, 0.0);
    assert!(
        shown.output.requests.iter().all(|request| !matches!(request, js::Request::LaunchUrl(_))),
        "a page-open script must not leave the document: {:?}",
        shown.output.requests
    );
    assert!(
        shown.output.alerts.iter().any(|message| message.text.contains("Safe mode blocked") && message.text.contains("web page")),
        "the block is announced: {:?}",
        shown.output.alerts
    );
}

#[test]
fn catalog_open_action_still_does_not_launch_or_print() {
    let mut session = Session::new();
    let id = session.open("catalog-openaction-url-print.pdf", None, Arc::new(repro("catalog-openaction-url-print.pdf")), None).unwrap();
    let opened = session.take_js_output(id);
    assert!(opened.requests.iter().all(|request| !matches!(request, js::Request::LaunchUrl(_) | js::Request::Print)), "{opened:?}");
}
