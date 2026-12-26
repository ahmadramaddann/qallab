//! The Keys page: what each list offers, and what choosing does to the settings.

use qallap_core::engine::{Hotkey, Options};
use qallap_core::gesture::{Trigger, selection_keys};
use qallap_core::keys::Modifier;
use qallap_core::settings::{parse_settings, trigger_name};

use crate::paths::set_setting;
use crate::strings::{Lang, Text, combination, key_name, say};

/// Which gesture a list is for.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Which {
    Word,
    Selection,
}

impl Which {
    fn setting(self) -> &'static str {
        match self {
            Self::Word => "trigger",
            Self::Selection => "selection-trigger",
        }
    }
}

/// One line of a list.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Choice {
    /// The selection goes with the word's gesture.
    Auto,
    Use(Trigger),
    /// A combination typed into the box beside the list.
    Own,
}

pub fn choices(which: Which) -> Vec<Choice> {
    let ready = [
        Trigger::DoubleShift,
        Trigger::DoubleCtrl,
        Trigger::CtrlShift,
        Trigger::AltShift,
    ];
    // F1 to F12, Pause and Scroll Lock.
    let keys = (0x3B..=0x44).chain([0x57, 0x58, 0x45, 0x46]);
    let auto = (which == Which::Selection).then_some(Choice::Auto);
    auto.into_iter()
        .chain(ready.map(Choice::Use))
        .chain(keys.map(|scan| Choice::Use(Trigger::Key(scan))))
        .chain([Choice::Own])
        .collect()
}

pub fn label(choice: Choice, lang: Lang) -> String {
    let arabic = lang == Lang::Arabic;
    let twice = |key: &str| {
        if arabic {
            format!("{key} مرتين")
        } else {
            format!("{key} twice")
        }
    };
    match choice {
        Choice::Auto => say(Text::KeysAuto, lang).to_owned(),
        Choice::Own => say(Text::KeysOwn, lang).to_owned(),
        Choice::Use(Trigger::DoubleShift) => twice("Shift"),
        Choice::Use(Trigger::DoubleCtrl) => twice("Ctrl"),
        Choice::Use(Trigger::CtrlShift) => "Ctrl + Shift".to_owned(),
        Choice::Use(Trigger::AltShift) => "Alt + Shift".to_owned(),
        Choice::Use(Trigger::Key(scan)) => key_name(scan),
        Choice::Use(Trigger::Combo(key)) => combination(key),
    }
}

/// The automatic line of the selection's list, naming the keys it means while
/// `word` fixes the last word.
pub fn auto_label(word: Trigger, lang: Lang) -> String {
    let auto = say(Text::KeysAuto, lang);
    let arabic = lang == Lang::Arabic;
    let (trigger, held) = selection_keys(word, None);
    let held = match held {
        Some(Modifier::Shift) => "Shift",
        _ => "Ctrl",
    };
    let twice = |key: &str| {
        if arabic {
            format!("{auto}: أمسك {held} واضغط {key} مرتين")
        } else {
            format!("{auto}: hold {held}, press {key} twice")
        }
    };
    match trigger {
        Trigger::DoubleShift => twice("Shift"),
        Trigger::DoubleCtrl => twice("Ctrl"),
        Trigger::Key(scan) => format!("{auto}: {held} + {}", key_name(scan)),
        _ => auto.to_owned(),
    }
}

/// The line of the list that shows what is in force, and the combination to
/// show beside it.
pub fn current(which: Which, options: &Options) -> (usize, Option<Hotkey>) {
    let trigger = match which {
        Which::Word => Some(options.trigger),
        // The same keys as the word's count as no choice.
        Which::Selection => options
            .selection
            .filter(|&chosen| chosen != options.trigger),
    };
    let choice = match trigger {
        None => Choice::Auto,
        Some(Trigger::Combo(_)) => Choice::Own,
        Some(trigger) => Choice::Use(trigger),
    };
    let own = match trigger {
        Some(Trigger::Combo(key)) => Some(key),
        _ => None,
    };
    let at = choices(which).iter().position(|&c| c == choice);
    (at.unwrap_or(0), own)
}

/// The settings text with `choice` made, or why it is refused. `own` is what the
/// box holds.
pub fn choose(
    text: &str,
    which: Which,
    choice: Choice,
    own: Option<Trigger>,
) -> Result<String, Text> {
    let trigger = match choice {
        Choice::Auto => None,
        Choice::Use(trigger) => Some(trigger),
        Choice::Own => Some(own.ok_or(Text::KeysTyping)?),
    };
    let options = parse_settings(text).0.options;
    let other = match which {
        // Automatic keys follow the word's, so only a chosen one can be taken.
        Which::Word => options
            .selection
            .filter(|&chosen| chosen != options.trigger),
        Which::Selection => Some(options.trigger),
    };
    if trigger.is_some() && trigger == other {
        return Err(Text::KeysSame);
    }
    let value = trigger.map_or_else(|| "auto".to_owned(), trigger_name);
    let new = set_setting(text, which.setting(), &value);
    if parse_settings(&new).0.options.clashes() {
        return Err(Text::KeysClash);
    }
    Ok(new)
}

/// What the combination box holds, from its flags (Shift 1, Ctrl 2, Alt 4) and
/// the key's scan code. `None` for what would be ordinary typing.
pub fn typed(flags: u8, scan: u16) -> Option<Trigger> {
    let key = Hotkey {
        shift: flags & 1 != 0,
        ctrl: flags & 2 != 0,
        alt: flags & 4 != 0,
        scan,
    };
    let name = trigger_name(Trigger::Combo(key));
    let (settings, bad) = parse_settings(&format!("trigger = {name}"));
    bad.is_empty().then_some(settings.options.trigger)
}

/// What to watch out for with the keys in use, a line each.
pub fn warnings(options: &Options, lang: Lang) -> Vec<String> {
    let arabic = lang == Lang::Arabic;
    let pick = |ar: &str, en: &str| if arabic { ar } else { en }.to_owned();
    let selection = selection_keys(options.trigger, options.selection).0;
    let used = [options.trigger, selection];
    let mut lines = Vec::new();
    if used
        .iter()
        .any(|t| matches!(t, Trigger::CtrlShift | Trigger::AltShift))
    {
        lines.push(pick(
            "Ctrl+Shift وAlt+Shift يبدّلان لغة الكتابة في كثير من الأجهزة، فيتعارضان.",
            "Ctrl+Shift and Alt+Shift switch the typing language on many computers, and clash.",
        ));
    }
    if used
        .iter()
        .any(|t| matches!(t, Trigger::Key(_) | Trigger::Combo(_)))
    {
        lines.push(pick(
            "البرامج لن ترى هذا المفتاح ما دام قلّاب يعمل. مثلًا Ctrl+Shift+V لصق بلا تنسيق.",
            "Programs no longer see this key. For instance Ctrl+Shift+V pastes as plain text.",
        ));
    }
    lines
}

#[cfg(test)]
mod tests {
    use super::*;

    const V: u16 = 0x2F;

    fn options(text: &str) -> Options {
        parse_settings(text).0.options
    }

    #[test]
    fn choosing_changes_only_its_own_line() {
        let text = "# mine\nlanguage = ar\n";
        let new = choose(text, Which::Word, Choice::Use(Trigger::CtrlShift), None).unwrap();
        assert_eq!(new, "# mine\nlanguage = ar\ntrigger = ctrl+shift\n");
        let again = choose(&new, Which::Selection, Choice::Own, typed(3, V)).unwrap();
        assert!(again.ends_with("selection-trigger = ctrl+shift+v\n"));
        let back = choose(&again, Which::Selection, Choice::Auto, None).unwrap();
        assert!(back.ends_with("selection-trigger = auto\n"));
    }

    #[test]
    fn keys_in_use_are_refused() {
        let pause = Some(Trigger::Combo(Options::default().pause));
        assert_eq!(
            choose("", Which::Word, Choice::Own, pause),
            Err(Text::KeysClash)
        );
        assert_eq!(
            choose("", Which::Word, Choice::Own, typed(6, V)),
            Err(Text::KeysClash),
            "paste"
        );
        let double_shift = Choice::Use(Trigger::DoubleShift);
        assert_eq!(
            choose("", Which::Selection, double_shift, None),
            Err(Text::KeysSame)
        );
        assert_eq!(
            choose("", Which::Word, Choice::Own, None),
            Err(Text::KeysTyping)
        );
    }

    #[test]
    fn typing_is_not_a_combination() {
        assert_eq!(typed(0, V), None);
        assert_eq!(typed(1, V), None);
        assert_eq!(typed(0, 0x42), Some(Trigger::Key(0x42)));
    }

    #[test]
    fn the_lists_show_what_is_in_force() {
        for which in [Which::Word, Which::Selection] {
            for (at, choice) in choices(which).into_iter().enumerate() {
                let Choice::Use(trigger) = choice else {
                    continue;
                };
                let other = if trigger == Trigger::DoubleCtrl {
                    "double-shift"
                } else {
                    "double-ctrl"
                };
                let name = trigger_name(trigger);
                let text = match which {
                    Which::Word => format!("trigger = {name}"),
                    Which::Selection => {
                        format!("trigger = {other}\nselection-trigger = {name}")
                    }
                };
                assert_eq!(current(which, &options(&text)), (at, None), "{text}");
            }
        }
        let own = options("trigger = ctrl+shift+v");
        let (at, key) = current(Which::Word, &own);
        assert_eq!(choices(Which::Word)[at], Choice::Own);
        assert!(key.is_some());
        assert_eq!(current(Which::Selection, &own), (0, None));
    }

    #[test]
    fn warnings_name_the_risk() {
        assert!(warnings(&options(""), Lang::English).is_empty());
        assert_eq!(
            warnings(&options("trigger = alt+shift"), Lang::Arabic).len(),
            1
        );
        assert_eq!(
            warnings(&options("trigger = ctrl+shift+v"), Lang::English).len(),
            1
        );
    }

    #[test]
    fn the_automatic_line_names_the_keys_it_means() {
        for (word, keys) in [
            (Trigger::DoubleShift, "hold Ctrl, press Shift twice"),
            (Trigger::DoubleCtrl, "hold Shift, press Ctrl twice"),
            (Trigger::Key(0x42), "Ctrl + F8"),
            (Trigger::CtrlShift, "hold Ctrl, press Shift twice"),
        ] {
            assert_eq!(
                auto_label(word, Lang::English),
                format!("Automatic: {keys}")
            );
        }
    }
}
