//! How far apart a multi-line text field's lines are drawn (`crate::appearance`): 1.15 em, unless
//! its Thai is drawn from a Thai face, whose tone marks over upper vowels and vowels under
//! consonants reach further from the baseline than Latin does, so 1.15 em lets the marks of one
//! line run into the next.

use pdfcraft_fonts::ShapedScript;
use pdfcraft_fonts::shaped_text::thai_reach_in;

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
