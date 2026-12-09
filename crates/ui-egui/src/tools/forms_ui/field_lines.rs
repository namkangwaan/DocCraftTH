//! A multi-line field's Thai laid out on screen with room for its stacked marks: tone marks over
//! upper vowels and vowels under consonants reach further than egui's rows of the interface font
//! allow, so typed lines ran into each other. Text without Thai keeps egui's own rows.

use std::sync::OnceLock;

use egui::text::LayoutJob;
use egui::{Color32, FontId};
use pdfcraft_engine::{FormWidget, form_appearance};
use pdfcraft_fonts::ShapedScript;
use pdfcraft_fonts::shaped_text::is_thai;

/// How far apart, in em, lines of Thai in the interface font must be for their marks to clear each
/// other: the screen draws a field's Thai in the interface's Thai face (Sarabun, which leads the
/// interface fonts when the build has it, else the default Thai face), whatever face the page uses.
fn screen_thai_leading() -> Option<f64> {
    static LEADING: OnceLock<Option<f64>> = OnceLock::new();
    *LEADING.get_or_init(|| {
        let sarabun = ShapedScript::ThaiSarabun.font().is_some_and(|f| !f.bytes.is_empty());
        form_appearance::thai_ink_leading(if sarabun { ShapedScript::ThaiSarabun } else { ShapedScript::Thai })
    })
}

/// `text` at `font` screen points wrapped at `wrap`, as `egui::Painter::layout` lays it out. When
/// widget `w` belongs to a `multiline` field and `text` has Thai, its rows are as tall as the
/// tallest of egui's own row, the interface font's stacked Thai and the page appearance's line
/// spacing ([`form_appearance::thai_text_leading`]), each scaled to `font`.
pub(crate) fn field_text_job(ctx: &egui::Context, w: &FormWidget, multiline: bool, text: String, font: f32, wrap: f32) -> LayoutJob {
    let font_id = FontId::proportional(font);
    let thai = multiline && text.chars().any(is_thai);
    let page = if thai { form_appearance::thai_text_leading(w, &text) } else { None };
    let mut job = LayoutJob::simple(text, font_id.clone(), Color32::BLACK, wrap);
    if thai {
        let natural = ctx.fonts_mut(|fonts| fonts.row_height(&font_id));
        let em = |lead: Option<f64>| lead.map_or(0.0, |lead| font * lead as f32);
        let height = natural.max(em(screen_thai_leading())).max(em(page));
        if height.is_finite() && height > 0.0 {
            for section in &mut job.sections {
                section.format.line_height = Some(height);
            }
        }
    }
    job
}
