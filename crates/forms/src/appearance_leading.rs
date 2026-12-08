//! How far apart a multi-line text field's lines are drawn (`crate::appearance`): 1.15 em, unless
//! its Thai is drawn from a Thai face, whose tone marks over upper vowels and vowels under
//! consonants reach further from the baseline than Latin does, so 1.15 em lets the marks of one
//! line run into the next.

use pdfcraft_cos::{Dict, Document};
use pdfcraft_fonts::ShapedScript;
use pdfcraft_fonts::shaped_text::{self, thai_reach_in};

use crate::Widget;
use crate::appearance::{parse_da, simple_dr_font_holds};

/// The line spacing of text without Thai, in em: Helvetica's ascent and descent with room to spare.
const LATIN_LEADING: f64 = 1.15;

/// Syllables whose ink reaches far above and below the baseline in everyday text: tone marks over
/// upper vowels on a tall consonant, and lower vowels under consonants whose tail they replace.
/// ฎ and ฏ, whose tails stay under a lower vowel and reach a fifth of an em further, are rare
/// enough that spacing every line for them would leave ordinary Thai looking loose.
const THAI_REACH_PROBE: &str = "ปี่ กิ้ง ฐู ญุ";

/// The distance between baselines, in em, of lines drawn with their Thai in `thai_face` (`None`
/// when no Thai is drawn from a Thai face): 1.15, or the lowest to the highest ink of stacked Thai
/// in that face when it is more, so the lower marks of one line end above the upper marks of the
/// next.
pub(crate) fn leading(thai_face: Option<ShapedScript>) -> f64 {
    thai_face.and_then(|face| thai_reach_in(THAI_REACH_PROBE, face)).map_or(LATIN_LEADING, |[lo, hi]| (hi - lo).max(LATIN_LEADING))
}

/// [`leading`] for Thai in widget `wd` of a multi-line text field whose `/DA` is `f_da`, when it is
/// wider than 1.15: `None` when the form's own simple font holds Thai and draws it, or no Thai face
/// can draw it.
pub(crate) fn widget_thai_leading(doc: &Document, f_da: &str, wd: &Dict) -> Option<f64> {
    let da = parse_da(wd.get(b"DA").and_then(|o| doc.resolve(o).as_string().map(|s| s.to_text())).as_deref().unwrap_or(f_da));
    if simple_dr_font_holds(doc, &da.font, THAI_REACH_PROBE) {
        return None;
    }
    let lead = leading(Some(crate::author::thai_script_of(doc, &da.font)));
    (lead > LATIN_LEADING).then_some(lead)
}

/// How far apart, in em, the page appearance of multi-line text widget `w` draws the lines of
/// `text`, when that differs from 1.15: `Some` for text with Thai drawn from a Thai face that
/// reaches further than 1.15 em lets it ([`Widget::thai_leading`]). Screens that lay the field out
/// themselves space its lines by this to match the page.
pub fn thai_text_leading(w: &Widget, text: &str) -> Option<f64> {
    w.thai_leading.filter(|_| text.chars().any(shaped_text::is_thai))
}
