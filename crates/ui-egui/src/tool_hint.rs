//! oPDF fork: the hint a form field tool shows while it waits for its click on the page.
//!
//! Each field tool picked posts its hint as a notice. Picked in turn, they stacked up over the page, one card per
//! tool, until each timed out; a new hint now takes the place of the one still shown.

use craft::ui::notices::PostedNotice;
use craft::ui::runtime::env::WindowKey;
use craft::ui::runtime::toast;

use crate::PdfCraftApp;
use crate::prepare::{FIELD_TOOLS, FieldTool};

/// The hint of `tool` in the current language.
pub(crate) fn text(tool: FieldTool) -> String {
    crate::i18n::fmt(tl!("Click on the page to add a {tool}, or drag to set its size"), &[("tool", &crate::i18n::in_sentence(tl!(tool.label())))])
}

/// Called before `notice` is posted: when it is a field tool's hint, the field tool hints still shown are closed, so
/// the new one is the only one. Any other notice leaves the cards as they are.
pub(crate) fn replace_shown(app: &PdfCraftApp, ctx: &egui::Context, notice: &PostedNotice) {
    let hints: Vec<String> = FIELD_TOOLS.into_iter().map(text).collect();
    if !hints.iter().any(|hint| *notice == PostedNotice::new(hint.as_str())) {
        return;
    }
    for card in toast::cards(ctx, &WindowKey::main()) {
        if card.toast.title.as_ref().is_some_and(|title| hints.iter().any(|hint| hint == title.as_str())) {
            app.notices.remove(ctx, card.id);
        }
    }
}
