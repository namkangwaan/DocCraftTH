//! How far apart a multi-line text field's lines are drawn (`crate::appearance`): 1.15 em, unless
//! its Thai is drawn from a Thai face, whose tone marks over upper vowels and vowels under
//! consonants reach further from the baseline than Latin does, so 1.15 em lets the marks of one
//! line run into the next.

use std::collections::HashMap;

use pdfcraft_cos::{Dict, Document};
use pdfcraft_fonts::shaped_text::{self, thai_reach_in};
use pdfcraft_fonts::{ShapedScript, embedding, thai_faces};

use crate::Widget;
use crate::appearance::parse_da;

/// The line spacing of text without Thai, in em: Helvetica's ascent and descent with room to spare.
const LATIN_LEADING: f64 = 1.15;

/// The most a Thai face's marks may widen the line spacing, in em: a ceiling for a face (one a
/// document embeds, say) whose glyphs claim to reach absurdly far.
const MAX_LEADING: f64 = 2.5;

/// Syllables whose ink reaches far above and below the baseline in everyday text: tone marks over
/// upper vowels on a tall consonant, and lower vowels under consonants whose tail they replace.
/// ฎ and ฏ, whose tails stay under a lower vowel and reach a fifth of an em further, are rare
/// enough that spacing every line for them would leave ordinary Thai looking loose.
const THAI_REACH_PROBE: &str = "ปี่ กิ้ง ฐู ญุ";

/// The distance between baselines, in em, of lines drawn with their Thai in `thai_face` (`None`
/// when no Thai is drawn from a Thai face): 1.15, or the lowest to the highest ink of stacked Thai
/// in that face when it is more (at most 2.5), so the lower marks of one line end above the upper
/// marks of the next. Always finite.
pub(crate) fn leading(thai_face: Option<ShapedScript>) -> f64 {
    thai_face.and_then(thai_ink_leading).unwrap_or(LATIN_LEADING)
}

/// How far apart, in em, lines of Thai drawn in `face` must be so that the lower marks of one end
/// above the upper marks of the next: the lowest to the highest ink of stacked Thai in it, from
/// 1.15 to 2.5 em. `None` when the face can't draw Thai. For screens that draw a field's Thai in
/// a face of their own.
pub fn thai_ink_leading(face: ShapedScript) -> Option<f64> {
    // A NaN reach gives 1.15; an infinite one stops at the ceiling.
    thai_reach_in(THAI_REACH_PROBE, face).map(|[lo, hi]| {
        let span = hi - lo;
        if span.is_nan() { LATIN_LEADING } else { span.clamp(LATIN_LEADING, MAX_LEADING) }
    })
}

/// The Thai line spacing of multi-line text widgets, by the face their `/DA` font names, worked
/// out once for one reading of the form's fields.
#[derive(Default)]
pub(crate) struct LeadingCache {
    /// Each `/BaseFont` family met ([`embedding::face_key`]), and the Thai face it names.
    faces: HashMap<String, ShapedScript>,
    /// Each Thai face met, and its spacing when that is wider than 1.15.
    leads: HashMap<ShapedScript, Option<f64>>,
}

impl LeadingCache {
    /// [`leading`] for Thai in widget `wd` of a multi-line text field whose `/DA` is `f_da`, when it
    /// is wider than 1.15. The face is the one its `/DA` font's `/BaseFont` names among the Thai
    /// faces this process knows, else the default Thai face: no font program is read or
    /// registered here, so reading a form's fields stays cheap whatever fonts it embeds.
    pub(crate) fn widget(&mut self, doc: &Document, f_da: &str, wd: &Dict) -> Option<f64> {
        let da = parse_da(wd.get(b"DA").and_then(|o| doc.resolve(o).as_string().map(|s| s.to_text())).as_deref().unwrap_or(f_da));
        let family = crate::author::dr_base_font(doc, &da.font).map(|b| embedding::face_key(&b)).unwrap_or_default();
        let face =
            *self.faces.entry(family).or_insert_with_key(|family| thai_faces::by_family(family).map_or(ShapedScript::Thai, thai_faces::script));
        *self.leads.entry(face).or_insert_with(|| Some(leading(Some(face))).filter(|lead| *lead > LATIN_LEADING))
    }
}

/// How far apart, in em, the page appearance of multi-line text widget `w` draws the lines of
/// `text`, when that differs from 1.15: `Some` for text with Thai, drawn from a Thai face that
/// reaches further than 1.15 em lets it ([`Widget::thai_leading`]). The face is known by name
/// only: a form whose own simple font holds its Thai draws it 1.15 em apart all the same.
pub fn thai_text_leading(w: &Widget, text: &str) -> Option<f64> {
    w.thai_leading.filter(|_| text.chars().any(shaped_text::is_thai))
}
