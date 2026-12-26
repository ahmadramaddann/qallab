//! The window: the shortcuts, a box to try them in, and the keys. It runs on
//! the tray's thread.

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

/// The window's pages.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Tab {
    Shortcuts,
    HowTo,
    Keys,
    About,
}

/// Whether the pictures should be moving: only on the page that shows them,
/// with the window on screen and Windows' animation effects on.
pub fn animates(tab: Tab, minimized: bool, effects_on: bool) -> bool {
    tab == Tab::HowTo && !minimized && effects_on
}

/// Whether what is in the name box still names the shortcut with these names,
/// so that Enter may save over it.
pub fn keeps_a_name(names: &[String], typed: &str) -> bool {
    typed
        .split([',', '،'])
        .map(str::trim)
        .any(|typed| names.iter().any(|name| name == typed))
}

/// A size given for a 96 dpi screen, on a screen of `dpi`.
pub fn scale(size: i32, dpi: u32) -> i32 {
    (size * dpi as i32 + 48) / 96
}

pub mod keys;
pub mod suggest;

#[cfg(windows)]
mod canvas;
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
    fn the_timer_runs_only_when_it_can_be_seen() {
        assert!(animates(Tab::HowTo, false, true));
        assert!(!animates(Tab::Shortcuts, false, true));
        assert!(!animates(Tab::HowTo, true, true));
        assert!(!animates(Tab::HowTo, false, false));
    }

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

    #[test]
    fn enter_saves_over_a_row_only_while_it_keeps_one_of_its_names() {
        let names = ["d".to_owned(), "date".to_owned()];
        assert!(keeps_a_name(&names, "d, date"));
        assert!(keeps_a_name(&names, " date "));
        assert!(keeps_a_name(&names, "x، d"));
        // A new name typed while the row is still selected is a new shortcut.
        assert!(!keeps_a_name(&names, "ج"));
        assert!(!keeps_a_name(&names, ""));
    }
}
