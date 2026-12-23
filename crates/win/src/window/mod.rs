//! The window: the shortcuts and a box to try them in. It runs on the tray's
//! thread.

use qallap_core::shortcuts::{LocalTime, fill};
use qallap_core::shortcuts_doc::Entry;

/// Each shortcut as it is typed, and what comes out now.
pub fn rows(entries: &[Entry], now: LocalTime) -> Vec<(String, String)> {
    entries
        .iter()
        .map(|entry| {
            let typed = format!("={}", entry.names.join(", "));
            (typed, fill(&entry.text, now))
        })
        .collect()
}

/// The window's two pages.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Tab {
    Shortcuts,
    HowTo,
}

/// A size given for a 96 dpi screen, on a screen of `dpi`.
pub fn scale(size: i32, dpi: u32) -> i32 {
    (size * dpi as i32 + 48) / 96
}

#[cfg(windows)]
mod sys;
#[cfg(windows)]
pub use sys::{handle_message, set_layouts, set_options, show, tick};

#[cfg(test)]
mod tests {
    use qallap_core::shortcuts::LocalTime;
    use qallap_core::shortcuts_doc::ShortcutsDoc;

    use super::*;

    #[test]
    fn sizes_follow_the_screen_scale() {
        assert_eq!(scale(100, 96), 100);
        assert_eq!(scale(100, 144), 150);
        assert_eq!(scale(10, 120), 13);
    }

    #[test]
    fn a_row_shows_what_to_type_and_what_comes_out() {
        let now = LocalTime {
            year: 2026,
            month: 12,
            day: 23,
            hour: 9,
            minute: 5,
        };
        let doc = ShortcutsDoc::parse("# x\nd, date = {date}\nسلام = أهلًا\n");
        assert_eq!(
            rows(&doc.entries(), now),
            [
                ("=d, date".to_owned(), "23/12/2026".to_owned()),
                ("=سلام".to_owned(), "أهلًا".to_owned()),
            ]
        );
    }
}
