//! A multi-line field's text laid out on screen with its lines as far apart as its page appearance
//! draws them ([`form_appearance::thai_text_leading`]): Thai in a Thai face, whose tone marks over
//! upper vowels and vowels under consonants need more room than egui's rows of the interface font
//! give, or they run into the next line while it is typed. Other text keeps egui's own rows.

use egui::text::LayoutJob;
use egui::{Color32, FontId};
use pdfcraft_engine::{FormWidget, form_appearance};

/// `text` at `font` screen points wrapped at `wrap`, as `egui::Painter::layout` lays it out, with
/// its rows `font` times the page's line spacing apart when widget `w` of a `multiline` field
/// spaces them wider than 1.15 em on the page.
pub(crate) fn field_text_job(w: &FormWidget, multiline: bool, text: String, font: f32, wrap: f32) -> LayoutJob {
    let lead = if multiline { form_appearance::thai_text_leading(w, &text) } else { None };
    let mut job = LayoutJob::simple(text, FontId::proportional(font), Color32::BLACK, wrap);
    if let Some(lead) = lead {
        for section in &mut job.sections {
            section.format.line_height = Some(font * lead as f32);
        }
    }
    job
}
