//! Thai vowel and tone marks in a [`TextPlan`]: the face's shaper decides where a mark sits (a
//! tone over an upper vowel is raised, one beside an ascender moves left), which the character map
//! alone cannot say.
//!
//! A cluster of several characters is drawn by its first character's glyph, which holds the ink of
//! every shaped glyph at its position; the other characters get empty glyphs of no width. Each
//! character keeps its own code, so the text extracts as it was written. The same font also holds
//! each of those characters alone at a lower code, which is what editing the text reuses.

use super::{MAX_PLAN_GLYPHS, TextPlan};
use crate::{EmbeddedFace, GlyphOutline, ShapedCluster, face_glyph};

/// Bounds on one composite glyph: more than any written Thai cluster needs, so hostile input
/// (a letter under a thousand marks) is drawn character by character instead.
const MAX_CLUSTER_CHARS: usize = 8;
const MAX_CLUSTER_CONTOURS: usize = 256;

/// Whether `c` is a character whose drawing depends on its neighbours (a vowel, tone or other
/// mark above or below, or Sara Am).
fn needs_shaping(c: char) -> bool {
    matches!(u32::from(c), 0x0e31 | 0x0e33..=0x0e3a | 0x0e47..=0x0e4e)
}

impl TextPlan {
    /// The codes of a Thai `word` with marks, in `face`, one per character. `None` for any other
    /// word, or one the face cannot shape within bounds: those are planned character by character.
    pub(super) fn thai_word(&mut self, face: &EmbeddedFace, word: &str) -> Option<Vec<(usize, u8)>> {
        if !word.chars().any(needs_shaping) {
            return None;
        }
        let clusters = crate::shaping::shape_thai_face(face.bytes, word).ok()?;
        let mut codes = Vec::with_capacity(word.len());
        for cluster in &clusters {
            codes.extend(self.thai_cluster(face, cluster)?);
        }
        (codes.len() == word.chars().count()).then_some(codes)
    }

    fn thai_cluster(&mut self, face: &EmbeddedFace, cluster: &ShapedCluster) -> Option<Vec<(usize, u8)>> {
        let chars: Vec<char> = cluster.text.chars().take(MAX_CLUSTER_CHARS + 1).collect();
        if let [ch] = chars[..] {
            if let Some(&code) = self.index.get(&ch) {
                return Some(vec![code]);
            }
            if self.planned_glyphs() >= MAX_PLAN_GLYPHS {
                return None;
            }
            let (font, code) = self.add_glyph(face, ch, crate::craft_glyph(face, ch).ok()?)?;
            self.index.insert(ch, (font, code));
            return Some(vec![(font, code)]);
        }
        if chars.is_empty() || chars.len() > MAX_CLUSTER_CHARS {
            return None;
        }
        let key = (face.family, cluster.text.clone());
        if let Some(codes) = self.clusters.get(&key) {
            return Some(codes.clone());
        }
        let ink = composite(face, cluster)?;
        // Room for the cluster and, before it, each of its characters alone.
        let most = chars.len().saturating_mul(2);
        if self.planned_glyphs().saturating_add(most) > MAX_PLAN_GLYPHS {
            return None;
        }
        // One font for the whole cluster, so it is shown in one run.
        let font = self.font_with_room(face.family, most)?;
        // Text typed into the line later takes the lowest code of each character
        // (`Metrics::encode`), so that code must be the character alone, not a cluster's.
        for &ch in &chars {
            if self.fonts.get(font)?.glyphs.iter().any(|(c, _)| *c == ch) {
                continue;
            }
            let alone = crate::craft_glyph(face, ch).ok()?;
            let code = self.fonts.get_mut(font)?.push(ch, alone);
            self.index.entry(ch).or_insert((font, code));
        }
        let mut ink = Some(ink);
        let mut codes = Vec::with_capacity(chars.len());
        for ch in chars {
            let target = self.fonts.get_mut(font)?;
            let glyph = ink.take().unwrap_or_else(|| GlyphOutline { contours: Vec::new(), width: 0.0, bbox: [0.0; 4] });
            codes.push((font, target.push(ch, glyph)));
        }
        self.clusters.insert(key, codes.clone());
        Some(codes)
    }
}

/// The ink of every glyph of `cluster`, each at its shaped position, advancing as the cluster does.
fn composite(face: &EmbeddedFace, cluster: &ShapedCluster) -> Option<GlyphOutline> {
    let mut contours: Vec<Vec<[f64; 2]>> = Vec::new();
    for &(id, at) in &cluster.glyphs {
        if !at.iter().all(|v| v.is_finite()) {
            return None;
        }
        let glyph = face_glyph(face.bytes, id).ok()?;
        if contours.len().saturating_add(glyph.contours.len()) > MAX_CLUSTER_CONTOURS {
            return None;
        }
        contours.extend(glyph.contours.into_iter().map(|c| c.into_iter().map(|p| [p[0] + at[0], p[1] + at[1]]).collect()));
    }
    let width = cluster.advance;
    if !width.is_finite() || !(0.0..=8.0).contains(&width) {
        return None;
    }
    let mut points = contours.iter().flatten();
    let first = points.next().copied().unwrap_or_default();
    let bbox = points.fold([first[0], first[1], first[0], first[1]], |b, p| [b[0].min(p[0]), b[1].min(p[1]), b[2].max(p[0]), b[3].max(p[1])]);
    Some(GlyphOutline { contours, width, bbox })
}
