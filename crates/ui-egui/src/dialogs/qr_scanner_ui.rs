//! QR code and barcode scanner dialog for PDF pages: lists the codes found on the current page, with Copy and
//! Open link for each. Owned by the dialog host; the page is scanned in [`PdfCraftApp::qr_scanner_pass`].

use craft::ui::buttons::Button;
use craft::ui::contract::{Bind, Show as _, ShowContainer as _};
use craft::ui::dialog::{DialogId, DialogResult, DialogStack, StackDialog, dialog_id};
use craft::ui::display::{Shade, Spinner, Text};
use craft::ui::layout_components::Row;
use craft::ui::patterns::form_dialogs::FormDialog;
use craft::ui::sections::{DialogRole, FooterButton};
use craft::ui::style::TypeRole;
use egui::Ui;
use pdfcraft_engine::qr::{QrCodeInfo, scan_page_qr};

use crate::PdfCraftApp;

/// What the dialog is asked to do by a click, taken by the next pass.
#[derive(Default)]
struct Requests {
    copy: Option<String>,
    open: Option<String>,
    rescan: bool,
}

/// The QR code scanner, owned by the dialog host.
pub(crate) struct QrScannerDialog {
    id: DialogId,
    /// The page whose scan is shown.
    page: Option<usize>,
    results: Option<Result<Vec<QrCodeInfo>, String>>,
    requests: Requests,
}

impl QrScannerDialog {
    fn new() -> Self {
        QrScannerDialog { id: dialog_id("qr-scanner"), page: None, results: None, requests: Requests::default() }
    }
}

impl StackDialog for QrScannerDialog {
    type Result = ();

    fn id(&self) -> DialogId {
        self.id
    }

    fn show(&mut self, ui: &mut Ui, _: &DialogStack) -> Option<DialogResult<()>> {
        let QrScannerDialog { results, page, requests, .. } = self;
        let close = FooterButton::new(tl!("Close").to_string(), DialogRole::Cancel);
        let mut unit = ();
        let out = FormDialog::new(tl!("QR Code Scanner").to_string(), Bind::bound(&mut unit)).shaped(|d| d.buttons([close])).show(ui, |ui, _, _| {
            match results {
                None => {
                    Row::new().show(ui, |ui, _| {
                        Spinner::new().show(ui);
                        Text::new(tl!("Scanning page for QR codes…").to_string()).show(ui);
                    });
                }
                Some(Err(error)) => {
                    Text::new(crate::i18n::fmt(tl!("Scan error: {error}"), &[("error", error)])).show(ui);
                }
                Some(Ok(items)) if items.is_empty() => {
                    Text::new(tl!("No QR code was found on this page.").to_string()).show(ui);
                }
                Some(Ok(items)) => {
                    let n = items.len().to_string();
                    Text::new(crate::i18n::fmt(tl!("{n} QR codes found:"), &[("n", &n)])).show(ui);
                    for (index, item) in items.iter().enumerate() {
                        let link = crate::canvas::qr_hover::menu_for(&item.content);
                        let kind = if matches!(link, crate::canvas::qr_hover::QrMenu::Link(_)) { tl!("Link") } else { tl!("Text") };
                        Text::new(format!("#{} · {kind}", index + 1)).role(TypeRole::Caption).shade(Shade::Muted).show(ui);
                        Text::new(pdfcraft_engine::qr::preview_text(&item.content, 240)).show(ui);
                        Row::new().show(ui, |ui, _| {
                            if Button::new(tl!("Copy")).show(ui).clicked() {
                                requests.copy = Some(item.content.clone());
                            }
                            if let crate::canvas::qr_hover::QrMenu::Link(url) = &link
                                && Button::new(tl!("Open in Browser")).show(ui).clicked()
                            {
                                requests.open = Some(url.clone());
                            }
                        });
                    }
                }
            }
            if let Some(page) = page {
                Text::new(crate::i18n::fmt(tl!("Page {page}"), &[("page", &(*page + 1).to_string())]))
                    .role(TypeRole::Caption)
                    .shade(Shade::Muted)
                    .show(ui);
            }
            if Button::new(tl!("Rescan this page")).show(ui).clicked() {
                requests.rescan = true;
            }
            true
        });
        out.closed.map(|_| DialogResult::Cancel)
    }
}

impl PdfCraftApp {
    /// Opens the QR code scanner over the current page.
    pub(crate) fn open_qr_scanner(&mut self) {
        crate::dialogs::host::open(self, QrScannerDialog::new());
    }

    /// Scans the current page for the open scanner (again when the page changes or a rescan is asked for) and
    /// carries out the Copy and Open clicks.
    pub(crate) fn qr_scanner_pass(&mut self, ctx: &egui::Context) {
        if self.dialogs.get::<QrScannerDialog>().is_none() {
            return;
        }
        let Some((view, id)) = self.active_ids() else {
            self.dialogs.cancel::<QrScannerDialog>(ctx);
            return;
        };
        let current = self.views[view].current();
        let requests = self.dialogs.get_mut::<QrScannerDialog>().map(|d| std::mem::take(&mut d.requests)).unwrap_or_default();
        if let Some(text) = requests.copy {
            ctx.copy_text(text);
        }
        if let Some(url) = requests.open {
            self.request_document_url(&url, crate::LinkOrigin::QrCode);
        }
        let Some(doc) = self.session.get(id) else {
            self.dialogs.cancel::<QrScannerDialog>(ctx);
            return;
        };
        let stale = self.dialogs.get::<QrScannerDialog>().is_some_and(|d| d.page != Some(current));
        if stale || requests.rescan {
            let source = doc.export_source();
            let results = scan_page_qr(source.bytes, source.config, current);
            if let Some(dialog) = self.dialogs.get_mut::<QrScannerDialog>() {
                dialog.page = Some(current);
                dialog.results = Some(results);
            }
        }
    }
}
