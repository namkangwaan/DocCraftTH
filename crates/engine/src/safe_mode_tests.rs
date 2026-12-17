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

/// An XFA calculate that tries to leave the document is blocked at Host::request, with the
/// same safe-mode notices as AcroForm, and the calculated value still stands.
#[test]
fn xfa_calculate_cannot_leave_the_document() {
    let xdp = r##"<?xml version="1.0" encoding="UTF-8"?>
<xdp:xdp xmlns:xdp="http://ns.adobe.com/xdp/">
<template xmlns="http://www.xfa.org/schema/xfa-template/3.3/">
<subform name="form" layout="tb">
 <pageSet><pageArea name="front"><contentArea x="0.5in" y="0.5in" w="7.5in" h="10in"/><medium short="8.5in" long="11in"/></pageArea></pageSet>
 <subform name="page1" layout="tb">
  <field name="total" w="2in" h="0.3in"><ui><numericEdit/></ui>
   <calculate><script contentType="application/x-javascript">xfa.host.gotoURL("https://example.invalid/from-xfa"); xfa.host.print(); event.target.exportDataObject({cName:"notes.pdf", nLaunch:1}); 2 + 3;</script></calculate>
  </field>
 </subform>
</subform>
</template>
</xdp:xdp>"##;
    let mut session = Session::new().with_clock(|| 1_700_000_000);
    let id = session.open("xfa-leave.pdf", None, Arc::new(pdfcraft_xfa::fixtures::shell(xdp)), None).unwrap();
    let out = session.take_js_output(id);
    assert!(
        out.requests.iter().all(|request| {
            !matches!(
                request,
                js::Request::LaunchUrl(_) | js::Request::Print | js::Request::OpenAttachment { .. } | js::Request::Submit(_) | js::Request::Mail(_)
            )
        }),
        "an XFA calculate script must not leave the document: {:?}",
        out.requests
    );
    let notices: Vec<_> = out.alerts.iter().map(|message| message.text.as_str()).collect();
    for action in ["web page", "printing", "attached file"] {
        assert!(
            notices.iter().any(|text| text.contains("Safe mode blocked") && text.contains(action)),
            "{action} notice missing: {notices:?} console={:?}",
            out.console
        );
    }
    let total = session.get(id).unwrap().form.iter().find(|field| field.name == "total").map(|field| field.value.clone());
    assert_eq!(total.as_deref(), Some(["5".to_string()].as_slice()), "the calculation still runs: {total:?}");
}
