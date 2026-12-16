//! Whether a reading looks like text at all. Text read upside down comes out as confident
//! nonsense ("ueunวO0 pOM &LPUG1"), so the engine's confidence cannot say the page is turned; the
//! words themselves can: a word that no language writes (Thai and Latin letters in one word,
//! letters and digits fused, a symbol between letters, a Thai word that opens with a tone mark)
//! is a misreading, and a page of them is a page read the wrong way up.

use crate::Line;

/// Fewer words than this say nothing about the page.
const MIN_WORDS: usize = 5;

fn is_thai(c: char) -> bool {
    ('\u{0E00}'..='\u{0E7F}').contains(&c)
}

/// A Thai vowel sign or tone mark: it sits on a consonant and never starts a word.
fn is_thai_combining(c: char) -> bool {
    matches!(c, '\u{0E31}' | '\u{0E34}'..='\u{0E3A}' | '\u{0E47}'..='\u{0E4E}')
}

/// Whether no language writes `word`.
fn is_garbled(word: &str) -> bool {
    let mut thai = false;
    let mut latin = false;
    let mut digit = false;
    let mut symbol = false;
    let mut previous: Option<char> = None;
    for c in word.chars() {
        if is_thai(c) {
            thai = true;
            // A mark with no consonant under it, or a mark on a mark of the same kind.
            if is_thai_combining(c) && previous.is_none_or(|p| !is_thai(p) || (is_thai_combining(p) && p == c)) {
                return true;
            }
        } else if c.is_alphabetic() {
            latin = true;
        } else if c.is_numeric() {
            digit = true;
        } else if matches!(c, '&' | '#' | '$' | '^' | '*' | '<' | '>' | '{' | '}' | '[' | ']' | '|' | '~' | '_' | '=' | '+') {
            symbol = true;
        }
        previous = Some(c);
    }
    (thai && latin) || (latin && digit) || (symbol && (thai || latin || digit))
}

/// The share (0 to 1) of the reading's words that no language writes, or `None` when it has too
/// few words to judge.
pub fn garbled_fraction(lines: &[Line]) -> Option<f32> {
    let words: Vec<&str> = lines.iter().flat_map(|l| &l.words).map(|w| w.text.as_str()).collect();
    (words.len() >= MIN_WORDS).then(|| words.iter().filter(|w| is_garbled(w)).count() as f32 / words.len() as f32)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn nonsense_is_garbled_and_words_are_not() {
        for bad in ["ueunวO0", "&LPUG1", "O0", "ินก", "กี่่"] {
            assert!(is_garbled(bad), "{bad}");
        }
        for good in ["ทดสอบการใช้งาน", "เอกสาร", "Word", "Document", "ที่", "2567", "๑๒๓", "ศธ๐๒๐๖", "e-mail", "50%"]
        {
            assert!(!is_garbled(good), "{good}");
        }
    }
}
