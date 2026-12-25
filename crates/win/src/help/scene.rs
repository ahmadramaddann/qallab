//! What a tab's picture shows at a given moment.

use qallap_core::engine::{Hotkey, Options};
use qallap_core::gesture::{Trigger, selection_keys};
use qallap_core::keys::Modifier;
use qallap_core::shortcuts::{LocalTime, fill};

use crate::help::Feature;
use crate::strings::{Lang, key_name};

/// How long a key stays down when tapped.
const TAP: u32 = 150;

/// A key on the picture.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Cap {
    pub label: String,
    pub down: bool,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Frame {
    /// What the pictured text box holds.
    pub text: String,
    /// Whether all of it is selected.
    pub selected: bool,
    pub caps: Vec<Cap>,
    /// The tray icon's letter, grey when `paused`.
    pub letter: char,
    pub paused: bool,
}

/// How long one round of a feature's animation takes.
pub fn period_ms(feature: Feature) -> u32 {
    match feature {
        Feature::FixWord | Feature::Shortcuts | Feature::Pause => 4500,
        Feature::Selection | Feature::Paste => 5000,
    }
}

/// The picture `ms` after the animation started.
pub fn frame(feature: Feature, options: &Options, lang: Lang, now: LocalTime, ms: u32) -> Frame {
    let ms = ms % period_ms(feature);
    let mut frame = Frame {
        text: String::new(),
        selected: false,
        caps: Vec::new(),
        letter: 'Q',
        paused: false,
    };
    match feature {
        Feature::FixWord => {
            frame.caps = gesture(options, false, 1200, ms);
            let done = ms >= 1800;
            frame.text = if done { "مرحبا" } else { "lvpfh" }.to_owned();
            frame.letter = if done { 'ق' } else { 'Q' };
        }
        Feature::Selection => {
            frame.caps = gesture(options, true, 1600, ms);
            let done = ms >= 2400;
            frame.text = if done {
                "السلام عليكم"
            } else {
                "hgsghl ugd;l"
            }
            .to_owned();
            frame.selected = !done && ms >= 800;
            frame.letter = if done { 'ق' } else { 'Q' };
        }
        Feature::Shortcuts => {
            let space = match lang {
                Lang::Arabic => "مسافة",
                Lang::English => "Space",
            };
            frame.caps = vec![cap(space, pressed(ms, 1400))];
            frame.text = match ms {
                0..500 => String::new(),
                500..900 => "=".to_owned(),
                900..1650 => "=d".to_owned(),
                _ => fill("{date} ", now),
            };
        }
        Feature::Paste => {
            let held = (600..4000).contains(&ms);
            let tapped = pressed(ms, 1000) || pressed(ms, 2400);
            frame.caps = hotkey(options.paste.cycle, held, tapped);
            let (address, number) = match lang {
                Lang::Arabic => ("١٢ شارع الورود", "0100 555"),
                Lang::English => ("12 Rose Street", "555 0100"),
            };
            frame.text = match ms {
                0..1150 => "",
                1150..2550 => address,
                _ => number,
            }
            .to_owned();
        }
        Feature::Pause => {
            let tapped = pressed(ms, 1000) || pressed(ms, 2800);
            frame.caps = hotkey(options.pause, tapped, tapped);
            frame.text = "lvpfh".to_owned();
            frame.paused = (1300..3100).contains(&ms);
        }
    }
    frame
}

/// For when nothing may move: the picture before, and the finished one.
pub fn still(feature: Feature, options: &Options, lang: Lang, now: LocalTime) -> (Frame, Frame) {
    let (before, after) = match feature {
        Feature::FixWord => (0, 1800),
        Feature::Selection => (800, 2400),
        Feature::Shortcuts => (900, 1650),
        Feature::Paste => (0, 2550),
        Feature::Pause => (0, 1300),
    };
    let at = |ms| frame(feature, options, lang, now, ms);
    (at(before), at(after))
}

fn pressed(ms: u32, from: u32) -> bool {
    (from..from + TAP).contains(&ms)
}

fn cap(label: &str, down: bool) -> Cap {
    Cap {
        label: label.to_owned(),
        down,
    }
}

/// The keys of the gesture that fixes a word or a selection, starting at `from`.
fn gesture(options: &Options, selection: bool, from: u32, ms: u32) -> Vec<Cap> {
    let (trigger, with) = if selection {
        selection_keys(options.trigger, options.selection)
    } else {
        (options.trigger, None)
    };
    // With a key held first, the others follow it.
    let start = if with.is_some() { from + 50 } else { from };
    let tapped = pressed(ms, start);
    let twice = tapped || pressed(ms, start + 300);
    let mut caps = Vec::new();
    if let Some(held) = with {
        let label = if held == Modifier::Shift {
            "Shift"
        } else {
            "Ctrl"
        };
        caps.push(cap(label, (from..from + 600).contains(&ms)));
    }
    match trigger {
        Trigger::DoubleShift => caps.push(cap("Shift", twice)),
        Trigger::DoubleCtrl => caps.push(cap("Ctrl", twice)),
        Trigger::CtrlShift => caps.extend([cap("Ctrl", tapped), cap("Shift", tapped)]),
        Trigger::AltShift => caps.extend([cap("Alt", tapped), cap("Shift", tapped)]),
        Trigger::Key(scan) => caps.push(cap(&key_name(scan), tapped)),
        Trigger::Combo(key) => caps.extend(hotkey(key, tapped, tapped)),
    }
    caps
}

/// The keys of a hotkey: its modifiers `held`, its own key `tapped`.
fn hotkey(key: Hotkey, held: bool, tapped: bool) -> Vec<Cap> {
    let names = [(key.ctrl, "Ctrl"), (key.alt, "Alt"), (key.shift, "Shift")];
    let mut caps: Vec<Cap> = names
        .into_iter()
        .filter(|&(used, _)| used)
        .map(|(_, name)| cap(name, held))
        .collect();
    caps.push(Cap {
        label: key_name(key.scan),
        down: tapped,
    });
    caps
}

#[cfg(test)]
mod tests {
    use qallap_core::settings::parse_settings;

    use super::*;

    const NOW: LocalTime = LocalTime {
        year: 2026,
        month: 12,
        day: 24,
        hour: 9,
        minute: 5,
    };

    fn at(feature: Feature, options: &Options, ms: u32) -> Frame {
        frame(feature, options, Lang::English, NOW, ms)
    }

    fn usual(feature: Feature, ms: u32) -> Frame {
        at(feature, &Options::default(), ms)
    }

    fn down(frame: &Frame) -> Vec<&str> {
        frame
            .caps
            .iter()
            .filter(|cap| cap.down)
            .map(|cap| cap.label.as_str())
            .collect()
    }

    fn with(settings: &str) -> Options {
        let (settings, bad) = parse_settings(settings);
        assert!(bad.is_empty());
        settings.options
    }

    #[test]
    fn the_word_changes_only_after_the_second_tap() {
        let text = |ms| usual(Feature::FixWord, ms).text;
        assert_eq!(text(0), "lvpfh");
        assert_eq!(text(1500), "lvpfh");
        assert_eq!(text(2000), "مرحبا");
        assert_eq!(down(&usual(Feature::FixWord, 1250)), ["Shift"]);
        assert!(down(&usual(Feature::FixWord, 1400)).is_empty());
        assert_eq!(down(&usual(Feature::FixWord, 1550)), ["Shift"]);
        assert_eq!(usual(Feature::FixWord, 0).letter, 'Q');
        assert_eq!(usual(Feature::FixWord, 2000).letter, 'ق');
    }

    #[test]
    fn a_single_key_trigger_is_pressed_once() {
        let options = with("trigger = f5");
        assert_eq!(down(&at(Feature::FixWord, &options, 1250)), ["F5"]);
        assert!(down(&at(Feature::FixWord, &options, 1550)).is_empty());
        assert_eq!(
            down(&at(Feature::Selection, &options, 1700)),
            ["Ctrl", "F5"]
        );
    }

    #[test]
    fn double_ctrl_never_shows_shift_for_the_word() {
        let options = with("trigger = double-ctrl");
        let caps = at(Feature::FixWord, &options, 0).caps;
        assert_eq!(caps.len(), 1);
        assert_eq!(caps[0].label, "Ctrl");
    }

    #[test]
    fn the_selection_is_marked_until_it_is_converted() {
        assert!(!usual(Feature::Selection, 0).selected);
        assert!(usual(Feature::Selection, 1000).selected);
        assert_eq!(down(&usual(Feature::Selection, 1700)), ["Ctrl", "Shift"]);
        let after = usual(Feature::Selection, 2500);
        assert_eq!(after.text, "السلام عليكم");
        assert!(!after.selected);
    }

    #[test]
    fn a_shortcut_becomes_todays_date_at_the_space() {
        let text = |ms| usual(Feature::Shortcuts, ms).text;
        assert_eq!(text(0), "");
        assert_eq!(text(500), "=");
        assert_eq!(text(900), "=d");
        assert_eq!(down(&usual(Feature::Shortcuts, 1450)), ["Space"]);
        assert_eq!(text(1700), "24/12/2026 ");
    }

    #[test]
    fn paste_cycles_from_newest_to_older() {
        let text = |ms| usual(Feature::Paste, ms).text;
        assert_eq!(text(0), "");
        assert_eq!(text(1200), "12 Rose Street");
        assert_eq!(text(2600), "555 0100");
        assert_eq!(down(&usual(Feature::Paste, 700)), ["Ctrl", "Alt"]);
        assert_eq!(down(&usual(Feature::Paste, 1050)), ["Ctrl", "Alt", "V"]);
    }

    #[test]
    fn pause_greys_and_returns() {
        let paused = |ms| usual(Feature::Pause, ms).paused;
        assert!(!paused(0));
        assert!(paused(1500));
        assert!(!paused(3200));
        assert_eq!(down(&usual(Feature::Pause, 1050)), ["Ctrl", "Shift", "F12"]);
    }

    #[test]
    fn the_frame_repeats_after_its_period() {
        for feature in crate::help::features(&Options::default()) {
            let period = period_ms(feature);
            assert_eq!(usual(feature, 1250), usual(feature, period + 1250));
        }
    }

    #[test]
    fn the_still_pair_is_the_first_and_the_finished_frame() {
        let still_of = |feature| still(feature, &Options::default(), Lang::English, NOW);
        let (before, after) = still_of(Feature::FixWord);
        assert_eq!(
            (before.text.as_str(), after.text.as_str()),
            ("lvpfh", "مرحبا")
        );
        let (before, after) = still_of(Feature::Selection);
        assert!(before.selected && !after.selected);
        let (before, after) = still_of(Feature::Pause);
        assert!(!before.paused && after.paused);
        for feature in crate::help::features(&Options::default()) {
            let (before, after) = still_of(feature);
            assert_ne!(before, after, "{feature:?}");
        }
    }
}
