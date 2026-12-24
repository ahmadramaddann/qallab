//! What "How to use" teaches: one feature to a tab.

use qallap_core::engine::Options;

pub mod scene;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Feature {
    FixWord,
    Selection,
    Shortcuts,
    Paste,
    Pause,
}

/// The tabs, in order. Paste is left out when no copies are kept.
pub fn features(options: &Options) -> Vec<Feature> {
    use Feature::{FixWord, Paste, Pause, Selection, Shortcuts};
    [FixWord, Selection, Shortcuts, Paste, Pause]
        .into_iter()
        .filter(|&feature| feature != Paste || options.clips_max > 0)
        .collect()
}

/// The chosen tab if it is still there, otherwise the first.
pub fn keep(chosen: Feature, options: &Options) -> Feature {
    if features(options).contains(&chosen) {
        chosen
    } else {
        Feature::FixWord
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn without_copies() -> Options {
        Options {
            clips_max: 0,
            ..Options::default()
        }
    }

    #[test]
    fn features_leave_paste_out_when_copies_are_off() {
        use Feature::{FixWord, Paste, Pause, Selection, Shortcuts};
        assert_eq!(
            features(&Options::default()),
            [FixWord, Selection, Shortcuts, Paste, Pause]
        );
        assert_eq!(
            features(&without_copies()),
            [FixWord, Selection, Shortcuts, Pause]
        );
    }

    #[test]
    fn a_tab_that_is_gone_falls_back_to_the_first() {
        assert_eq!(keep(Feature::Paste, &without_copies()), Feature::FixWord);
        assert_eq!(keep(Feature::Pause, &without_copies()), Feature::Pause);
        assert_eq!(keep(Feature::Paste, &Options::default()), Feature::Paste);
    }
}
