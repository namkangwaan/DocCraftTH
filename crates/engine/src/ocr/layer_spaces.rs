//! Word spaces for the Unicode searchable OCR layer, inferred from the gap between two word
//! boxes on one line. Text extraction infers a space only from a gap wider than the line's
//! typical gap, so on a short Thai line, where every gap is a word gap (`ที่ ๕`, `๑ ๒ ๓`), it
//! joins the words; the layer writes a space glyph into such a gap instead. Only next to Thai:
//! extraction leaves the spaces out of Chinese and Japanese text on purpose, and finds Latin
//! word gaps by itself.

use pdfcraft_ocr::PlacedWord;

/// The smallest gap, in line heights, written as a word space.
const SPACE_GAP: f64 = 0.2;
/// The widest gap, in line heights, still on one line: the extractor parts wider gaps itself
/// (as columns or cells), so a space glyph must not bridge them.
const LINE_GAP: f64 = 3.0;

/// Unit vector of `v`, when it has a length.
fn unit(v: [f64; 2]) -> Option<[f64; 2]> {
    let len = v[0].hypot(v[1]);
    (len > 0.0 && len.is_finite()).then(|| [v[0] / len, v[1] / len])
}

/// The gap from the end of `prev` to the start of `next` along `prev`'s reading direction, with
/// the line height, when both are on one line (the same direction and baseline).
///
/// `across` is the reading direction: `PlacedWord::place` maps the box's bottom edge, left to
/// right in the image, through the deskew and the page's `/Rotate` into user space, so on a turned
/// or deskewed page it still runs along the line. The height is measured across that direction,
/// so a slanted `up` does not count its slant.
fn line_gap(prev: &PlacedWord, next: &PlacedWord) -> Option<(f64, f64)> {
    let d = unit(prev.across)?;
    let e = unit(next.across)?;
    // Same direction, within about 8 degrees.
    if d[0] * e[0] + d[1] * e[1] < 0.99 {
        return None;
    }
    let height = |w: &PlacedWord| (d[0] * w.up[1] - d[1] * w.up[0]).abs();
    let h = height(prev).max(height(next));
    if !(h > 0.0 && h.is_finite()) {
        return None;
    }
    let to = [next.origin[0] - prev.origin[0] - prev.across[0], next.origin[1] - prev.origin[1] - prev.across[1]];
    let gap = d[0] * to[0] + d[1] * to[1];
    let drop = (d[0] * to[1] - d[1] * to[0]).abs();
    (drop < 0.5 * h && gap.is_finite()).then_some((gap, h))
}

/// Whether `next` follows `prev` on the same line after a gap of at least [`SPACE_GAP`] line
/// heights along the reading direction, and either word has Thai in it: a word space. Words set
/// touching stay joined. Thai anywhere in either word, not only at its edge, so `ศธ.` before
/// `0206` counts.
pub(crate) fn gap_needs_space(prev: &PlacedWord, next: &PlacedWord) -> bool {
    let thai = |w: &PlacedWord| w.text.chars().any(|c| matches!(c, '\u{0E00}'..='\u{0E7F}'));
    (thai(prev) || thai(next)) && line_gap(prev, next).is_some_and(|(gap, h)| gap >= SPACE_GAP * h && gap < LINE_GAP * h)
}

/// The content-stream run that draws glyph `code` of font `font` (one unit wide, on a baseline
/// 0.2 em above the box like the layer's words) across the whole gap after `prev`.
pub(crate) fn space_run(prev: &PlacedWord, next: &PlacedWord, font: &str, code: u8) -> String {
    let (Some(d), Some((gap, _))) = (unit(prev.across), line_gap(prev, next)) else { return String::new() };
    format!(
        "/{font} 1 Tf\n{} {} {} {} {} {} Tm <{code:02X}> Tj\n",
        d[0] * gap,
        d[1] * gap,
        prev.up[0],
        prev.up[1],
        prev.origin[0] + prev.across[0] + 0.2 * prev.up[0],
        prev.origin[1] + prev.across[1] + 0.2 * prev.up[1]
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    fn word(origin: [f64; 2], across: [f64; 2], up: [f64; 2]) -> PlacedWord {
        PlacedWord { text: "ก".into(), origin, across, up, confidence: None, source: "test".into() }
    }

    /// The gap is measured along the line's own direction, so a turned or skewed line keeps its
    /// spaces, and words on another line, in another column or set close together are not parted.
    #[test]
    fn a_space_follows_the_reading_direction() {
        let turned = |y: f64| word([100.0, y], [0.0, 20.0], [-10.0, 0.0]);
        assert!(gap_needs_space(&turned(20.0), &turned(44.0)), "a turned line");
        let skewed = |x: f64| word([x, 50.0], [20.0, 1.0], [-1.0, 10.0]);
        assert!(gap_needs_space(&skewed(20.0), &skewed(44.0)), "a skewed line");
        assert!(!gap_needs_space(&skewed(20.0), &skewed(41.0)), "a gap under a fifth of the height");
        let flat = |x: f64, y: f64| word([x, y], [20.0, 0.0], [0.0, 10.0]);
        assert!(!gap_needs_space(&flat(20.0, 50.0), &flat(40.0, 50.0)), "touching words");
        assert!(!gap_needs_space(&flat(20.0, 50.0), &flat(44.0, 35.0)), "the next line");
        assert!(!gap_needs_space(&flat(20.0, 50.0), &flat(100.0, 50.0)), "another column");
    }
}
