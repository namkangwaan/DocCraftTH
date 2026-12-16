//! How the editable-text output sets its words: one size and one baseline per line, upright text
//! for pages that are only slightly skewed, and a real space where the page shows a gap.
//!
//! A word's box is tight around its ink, so its height says how tall its tallest mark is, not how
//! big its letters are: "ที่" (tone mark above the vowel) comes out much taller than "ศธ๐๒๐๖" in
//! the same line. Setting each word from its own box gave words of different sizes along one line,
//! each on a baseline of its own, and no space between them where the scan had a gap. The size of a
//! line is instead what makes its words as wide as their boxes in the face that draws them (the
//! median over the line), which holds for any face, and each word is stretched at most a little.

use crate::{BOX_EM, DESCENT, PlacedWord};

/// Helvetica's space advance (em fraction).
const SPACE_EM: f64 = 0.278;

/// A skew up to this many radians (5 degrees) is a scan's tilt, not text set at an angle: the
/// words are drawn upright so the text can be edited as ordinary horizontal text.
const UPRIGHT_LIMIT: f64 = 0.09;

/// A gap wider than this many em, between two words of a line, is written as a space. Words the
/// reader separated are separate words, so even a narrow gap is a space in the text.
const SPACE_GAP_EM: f64 = 0.02;

/// Some readers draw a word's box up to the start of the next one, so the space between them
/// belongs to no gap. Where two words of a line touch, the first is drawn this many em shorter, so
/// the space the reader saw shows between them.
const RESERVED_SPACE_EM: f64 = 0.2;

/// A gap wider than this many em, between two words at one height, is a column break: the words
/// on either side are different lines (a reference number and an address on one row).
const COLUMN_GAP_EM: f64 = 2.5;

/// How far the size that fits the widths may differ from the size the box heights suggest: the
/// glyphs of a face stand taller or shorter in its em than Helvetica's do.
const SIZE_RANGE: (f64, f64) = (0.5, 1.8);

/// The horizontal scaling (percent) a word may be stretched or squeezed by to fill its box.
pub(crate) const TZ_RANGE: (f64, f64) = (85.0, 115.0);

/// Where and how one word is drawn.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct WordSetting {
    pub size: f64,
    /// The horizontal scaling that fits the word to its box, within [`TZ_RANGE`].
    pub tz: f64,
    /// Unit vectors along the baseline and up.
    pub across: [f64; 2],
    pub up: [f64; 2],
    /// The baseline's start.
    pub origin: [f64; 2],
    /// A space after the word: its start and its width (user space units), when the page shows a gap.
    pub space: Option<([f64; 2], f64)>,
}

#[derive(Clone, Copy)]
struct Measured {
    index: usize,
    left: f64,
    right: f64,
    baseline: f64,
    /// The size its box height suggests (a rough one: only used to group words).
    height_size: f64,
    /// The size that fills its box in the drawing face, when that is known.
    fit_size: Option<f64>,
    /// Its natural advance at one point.
    natural: f64,
    /// Whether it is Thai: a Thai face and a Latin face fill the same em differently, so the two
    /// scripts of a line are each sized to their own widths.
    thai: bool,
}

fn median(values: &mut [f64]) -> f64 {
    values.sort_by(|a, b| a.total_cmp(b));
    let n = values.len();
    if n == 0 {
        return 0.0;
    }
    if n % 2 == 1 { values[n / 2] } else { (values[n / 2 - 1] + values[n / 2]) / 2.0 }
}

fn finite_box(w: &PlacedWord) -> bool {
    let (a, h) = (w.across[0].hypot(w.across[1]), w.up[0].hypot(w.up[1]));
    a.is_finite() && h.is_finite() && a > 0.0 && h > 0.0 && w.origin.iter().all(|v| v.is_finite())
}

/// The setting of every word that can be harmonised with its line: `None` for a word that is
/// skewed beyond [`UPRIGHT_LIMIT`] or has no usable box (it keeps being set from its own box).
/// `natural_at_one(i)` is the advance of word `i` at one point in the face that draws it.
pub(crate) fn settings(words: &[PlacedWord], natural_at_one: &dyn Fn(usize) -> f64) -> Vec<Option<WordSetting>> {
    let mut out = upright_settings(words, natural_at_one);
    // A page turned a quarter (or half) is set in its own frame: the words that read along one of
    // the other three axes are turned upright, set, and the settings turned back.
    for turns in 1..4 {
        let members: Vec<usize> = (0..words.len()).filter(|&i| quarter_turns(&words[i]) == Some(turns)).collect();
        if members.is_empty() {
            continue;
        }
        let upright: Vec<PlacedWord> = members.iter().map(|&i| turned(&words[i], 4 - turns)).collect();
        let found = upright_settings(&upright, &|k| natural_at_one(members[k]));
        for (k, set) in found.into_iter().enumerate() {
            out[members[k]] = set.map(|s| WordSetting {
                across: turn_vector(s.across, turns),
                up: turn_vector(s.up, turns),
                origin: turn_vector(s.origin, turns),
                space: s.space.map(|(at, width)| (turn_vector(at, turns), width)),
                ..s
            });
        }
    }
    out
}

/// How many quarter turns (1 to 3, counter-clockwise) the direction a word reads along is from
/// the page's horizontal, when it is within [`UPRIGHT_LIMIT`] of one (`None` for upright or
/// other words).
fn quarter_turns(w: &PlacedWord) -> Option<usize> {
    if !finite_box(w) {
        return None;
    }
    let angle = w.across[1].atan2(w.across[0]).rem_euclid(std::f64::consts::TAU);
    let quarter = (angle / std::f64::consts::FRAC_PI_2).round();
    let off = (angle - quarter * std::f64::consts::FRAC_PI_2).abs();
    let turns = quarter as usize % 4;
    (turns != 0 && off <= UPRIGHT_LIMIT).then_some(turns)
}

/// `v` turned by `turns` quarter turns counter-clockwise about the origin.
fn turn_vector(v: [f64; 2], turns: usize) -> [f64; 2] {
    match turns % 4 {
        0 => v,
        1 => [-v[1], v[0]],
        2 => [-v[0], -v[1]],
        _ => [v[1], -v[0]],
    }
}

fn turned(w: &PlacedWord, turns: usize) -> PlacedWord {
    PlacedWord { origin: turn_vector(w.origin, turns), across: turn_vector(w.across, turns), up: turn_vector(w.up, turns), ..w.clone() }
}

fn upright_settings(words: &[PlacedWord], natural_at_one: &dyn Fn(usize) -> f64) -> Vec<Option<WordSetting>> {
    let mut out: Vec<Option<WordSetting>> = vec![None; words.len()];
    let mut measured: Vec<Measured> = Vec::new();
    let mut slopes: Vec<f64> = Vec::new();
    for (index, w) in words.iter().enumerate() {
        if !finite_box(w) {
            continue;
        }
        let angle = w.across[1].atan2(w.across[0]);
        let upright = w.up[0].atan2(w.up[1]).abs() <= UPRIGHT_LIMIT * 2.0 && w.across[0] > 0.0;
        if angle.abs() > UPRIGHT_LIMIT || !upright {
            continue;
        }
        let height = w.up[0].hypot(w.up[1]);
        let height_size = height / BOX_EM;
        let baseline = w.origin[1] + w.up[1] / height * DESCENT * height_size;
        let across = w.across[0].hypot(w.across[1]);
        let natural = natural_at_one(index);
        let fit_size = (natural.is_finite() && natural > 0.0).then(|| across / natural);
        slopes.push(w.across[1] / w.across[0]);
        measured.push(Measured {
            index,
            left: w.origin[0],
            right: w.origin[0] + across,
            baseline,
            height_size,
            fit_size,
            natural,
            thai: w.text.chars().any(|c| ('\u{0E00}'..='\u{0E7F}').contains(&c)),
        });
    }
    if measured.is_empty() {
        return out;
    }
    let slope = median(&mut slopes);
    // The baseline with the page's tilt taken out, so words of one line sit at the same height
    // whatever their place along it.
    let level = |m: &Measured| m.baseline - slope * m.left;
    measured.sort_by(|a, b| level(b).total_cmp(&level(a)).then(a.left.total_cmp(&b.left)));
    let mut lines: Vec<Vec<usize>> = Vec::new();
    let mut centre: Vec<f64> = Vec::new();
    for (i, m) in measured.iter().enumerate() {
        match (lines.last_mut(), centre.last().copied()) {
            (Some(line), Some(c)) if (level(m) - c).abs() <= m.height_size * 0.45 => {
                line.push(i);
                let n = line.len() as f64;
                if let Some(last) = centre.last_mut() {
                    *last = c + (level(m) - c) / n;
                }
            }
            _ => {
                lines.push(vec![i]);
                centre.push(level(m));
            }
        }
    }
    for line in lines {
        let mut members: Vec<&Measured> = line.iter().map(|&i| &measured[i]).collect();
        members.sort_by(|a, b| a.left.total_cmp(&b.left));
        // Split the row where the gap is a column break.
        let rough = median(&mut members.iter().map(|m| m.height_size).collect::<Vec<_>>());
        let mut segments: Vec<Vec<&Measured>> = vec![Vec::new()];
        for (k, m) in members.iter().enumerate() {
            if k > 0 && m.left - members[k - 1].right > COLUMN_GAP_EM * rough {
                segments.push(Vec::new());
            }
            if let Some(last) = segments.last_mut() {
                last.push(m);
            }
        }
        for seg in segments {
            let mut seg: Vec<Measured> = seg.into_iter().copied().collect();
            for k in 0..seg.len().saturating_sub(1) {
                let (this, next_left) = (seg[k], seg[k + 1].left);
                let reserve = RESERVED_SPACE_EM * this.height_size;
                if next_left - this.right < SPACE_GAP_EM * this.height_size && this.right - this.left > 2.0 * reserve {
                    let right = next_left - reserve;
                    seg[k].right = right;
                    seg[k].fit_size = (this.natural.is_finite() && this.natural > 0.0).then(|| (right - this.left) / this.natural);
                }
            }
            let by_height = median(&mut seg.iter().map(|m| m.height_size).collect::<Vec<_>>());
            let size_of = |thai: bool| {
                let mut fits: Vec<f64> = seg.iter().filter(|m| m.thai == thai).filter_map(|m| m.fit_size).collect();
                if fits.is_empty() {
                    fits = seg.iter().filter_map(|m| m.fit_size).collect();
                }
                // A box measured badly (too wide for its word, say) must not make the line absurdly
                // large or small: the height of the boxes bounds what the widths may suggest.
                if fits.is_empty() { by_height } else { median(&mut fits).clamp(by_height * SIZE_RANGE.0, by_height * SIZE_RANGE.1) }
            };
            let (thai_size, latin_size) = (size_of(true), size_of(false));
            let base = median(&mut seg.iter().map(&level).collect::<Vec<_>>());
            // The scan's tilt is not kept, so the line is flat, turned about its middle.
            let middle = seg.iter().map(|m| m.left + m.right).sum::<f64>() / (2.0 * seg.len() as f64);
            let flat = base + slope * middle;
            for (k, m) in seg.iter().enumerate() {
                let y = |_x: f64| flat;
                let size = if m.thai { thai_size } else { latin_size };
                let space = seg.get(k + 1).and_then(|next| {
                    let gap = next.left - m.right;
                    (gap > SPACE_GAP_EM * size).then_some(([m.right, y(m.right)], gap))
                });
                let tz = if m.natural.is_finite() && m.natural > 0.0 {
                    ((m.right - m.left) / (m.natural * size) * 100.0).clamp(TZ_RANGE.0, TZ_RANGE.1)
                } else {
                    100.0
                };
                out[m.index] = Some(WordSetting { size, tz, across: [1.0, 0.0], up: [0.0, 1.0], origin: [m.left, y(m.left)], space });
            }
        }
    }
    out
}

/// The `Tz` percentage that makes a space of `size` fill `width`.
pub(crate) fn space_scaling(width: f64, size: f64) -> f64 {
    (width / (SPACE_EM * size) * 100.0).max(1.0)
}
