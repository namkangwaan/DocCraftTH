//! DTHFrame fork: the product name the interface shows.
//!
//! The upstream wording names the app "PdfCraft", in English keys and in every catalog. The fork
//! shows "DTHFrame" instead, at display time, so the English keys stay upstream's (catalog rows keep
//! matching, and upstream syncs merge without touching each sentence). Code identifiers, file
//! markers, folders and the attribution text that does not go through [`super::t`] are unchanged.

use std::collections::HashMap;
use std::sync::{Mutex, OnceLock};

/// The upstream product name, as the wording spells it.
const UPSTREAM: &str = "PdfCraft";
/// The name this fork shows.
const SHOWN: &str = "DTHFrame";

/// `s` with the upstream product name replaced by the fork's; `s` itself when it has none.
///
/// Rewritten strings are kept for the process: the wordings are a fixed set (a template is
/// rewritten before its holes are filled), so each is made once and lives as long as the catalog.
pub(crate) fn shown(s: &str) -> &str {
    if !s.contains(UPSTREAM) {
        return s;
    }
    static MADE: OnceLock<Mutex<HashMap<String, &'static str>>> = OnceLock::new();
    let mut made = MADE.get_or_init(Default::default).lock().unwrap_or_else(std::sync::PoisonError::into_inner);
    if let Some(done) = made.get(s) {
        return done;
    }
    let done: &'static str = Box::leak(s.replace(UPSTREAM, SHOWN).into_boxed_str());
    made.insert(s.to_owned(), done);
    done
}

#[cfg(test)]
mod tests {
    use super::shown;

    #[test]
    fn the_upstream_name_shows_as_the_fork_name() {
        assert_eq!(shown("Check for updates when PdfCraft starts"), "Check for updates when DTHFrame starts");
        assert_eq!(shown("PdfCraft's checks found no problems"), "DTHFrame's checks found no problems");
        // Made once: the same wording comes back as the same string.
        assert!(std::ptr::eq(shown("PdfCraft can't read it"), shown("PdfCraft can't read it")));
    }

    #[test]
    fn wording_without_the_name_is_left_alone() {
        let s = "Save as…";
        assert!(std::ptr::eq(shown(s), s));
    }

    #[test]
    fn the_interface_shows_the_fork_name() {
        assert!(!crate::i18n::t("Check for updates when PdfCraft starts").contains("PdfCraft"));
    }
}
