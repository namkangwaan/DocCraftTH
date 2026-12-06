//! The notice shown while browsing a page whose own text is unusable (SRS §5.5, FR-17, N9,
//! S-09): its text can't be searched or copied, as when a legacy Thai font maps its glyphs to
//! private-use code points. The notice only suggests text recognition. Its button opens
//! Recognize Text set to this page, and nothing is read until the user confirms there. The bar
//! itself is drawn with the other page notices (`canvas::bars`).

use crate::PdfCraftApp;
use crate::canvas::DocView;

impl DocView {
    /// Whether `page`'s own text is unusable: `None` until the page's text has been read, so a test can wait
    /// for it.
    pub fn page_text_unusable(&self, page: usize) -> Option<bool> {
        self.session.texts.get(&page).map(|text| text.is_unusable())
    }
}

impl PdfCraftApp {
    /// Whether the active document's current page has unusable text of its own: `None` until
    /// the page's text has been read (or when there is no document).
    pub fn current_page_text_unusable(&self) -> Option<bool> {
        let (vi, _) = self.active_ids()?;
        let view = self.views.get(vi)?;
        view.page_text_unusable(view.current())
    }

    /// The notice's button: Recognize Text set to `page`, with reading over its unusable text
    /// ticked. It only opens the dialog; the user still confirms the run there.
    pub fn recognize_unusable_page(&mut self, ctx: &egui::Context, page: usize) {
        self.ocr_draft.read_unusable_text = true;
        self.recognize_text_on_page(ctx, page);
    }
}
