use qallap_core::engine::{Hotkey, Options};
use qallap_core::gesture::Trigger;
use qallap_core::settings::{Language, Settings, parse_settings};

#[test]
fn empty_gives_defaults() {
    let (settings, bad) = parse_settings("");
    assert_eq!(settings, Settings::default());
    assert!(bad.is_empty());
    assert_eq!(settings.options, Options::default());
    assert_eq!(settings.language, Language::Auto);
}

#[test]
fn every_key_overrides() {
    let (settings, bad) = parse_settings(
        "# Qallap settings\r\n\
         trigger = double-ctrl\r\n\
         double-tap-ms = 300\r\n\
         pause-hotkey = ctrl+alt+p\r\n\
         layouts = 00000409, 00010401\r\n\
         ignore = keepass.exe, mstsc.exe\r\n\
         ignore = vmconnect.exe\r\n\
         Language = AR\r\n",
    );
    assert_eq!(bad, Vec::<usize>::new());
    assert_eq!(settings.options.trigger, Trigger::DoubleCtrl);
    assert_eq!(settings.options.double_tap_ms, 300);
    let pause = Hotkey {
        ctrl: true,
        shift: false,
        alt: true,
        scan: 0x19,
    };
    assert_eq!(settings.options.pause, pause);
    assert_eq!(
        settings.layouts,
        Some(("00000409".to_owned(), "00010401".to_owned()))
    );
    assert_eq!(
        settings.ignore,
        ["keepass.exe", "mstsc.exe", "vmconnect.exe"]
    );
    assert_eq!(settings.language, Language::Arabic);
}

#[test]
fn single_key_triggers() {
    for (name, scan) in [
        ("pause", 0x45),
        ("scroll-lock", 0x46),
        ("f1", 0x3B),
        ("f10", 0x44),
        ("f11", 0x57),
        ("f12", 0x58),
    ] {
        let (settings, bad) = parse_settings(&format!("trigger = {name}"));
        assert_eq!(settings.options.trigger, Trigger::Key(scan), "{name}");
        assert!(bad.is_empty());
    }
}

#[test]
fn bad_line_is_reported_and_skipped() {
    let (settings, bad) = parse_settings(
        "trigger = triple-shift\n\
         double-tap-ms = 5\n\
         nonsense\n\
         colour = red\n\
         pause-hotkey = a\n\
         layouts = 409\n\
         language = en\n",
    );
    assert_eq!(bad, [1, 2, 3, 4, 5, 6]);
    assert_eq!(settings.options, Options::default());
    assert_eq!(settings.layouts, None);
    assert_eq!(settings.language, Language::English);
}

fn ctrl_alt(shift: bool, scan: u16) -> Hotkey {
    Hotkey {
        ctrl: true,
        shift,
        alt: true,
        scan,
    }
}

#[test]
fn paste_defaults() {
    let options = Options::default();
    assert_eq!(options.paste.cycle, ctrl_alt(false, 0x2F));
    assert_eq!(options.paste.add, ctrl_alt(true, 0x2F));
    assert_eq!(options.paste.add_line, ctrl_alt(true, 0x1C));
    assert_eq!(options.clips_max, 20);
}

#[test]
fn paste_keys_and_size_parse() {
    let (settings, bad) = parse_settings(
        "paste-cycle = ctrl+alt+b\n\
         paste-add = ctrl+alt+shift+7\n\
         paste-add-line = Ctrl+Alt+Enter\n\
         paste-history-size = 0\n",
    );
    assert_eq!(bad, Vec::<usize>::new());
    assert_eq!(settings.options.paste.cycle, ctrl_alt(false, 0x30));
    assert_eq!(settings.options.paste.add, ctrl_alt(true, 0x08));
    assert_eq!(settings.options.paste.add_line, ctrl_alt(false, 0x1C));
    assert_eq!(settings.options.clips_max, 0);
}

#[test]
fn size_over_100_is_bad_line() {
    let (settings, bad) = parse_settings("paste-history-size = 100\npaste-history-size = 101\n");
    assert_eq!(bad, [2]);
    assert_eq!(settings.options.clips_max, 100);
}

/// A sequence lasts while Ctrl and Alt are held, so a paste key needs both.
#[test]
fn a_paste_key_needs_ctrl_and_alt() {
    let (settings, bad) = parse_settings(
        "paste-cycle = ctrl+b\n\
         paste-add = alt+shift+v\n\
         paste-add-line = f9\n\
         pause-hotkey = enter\n",
    );
    assert_eq!(bad, [1, 2, 3, 4]);
    assert_eq!(settings.options, Options::default());
}

#[test]
fn bom_is_accepted() {
    let (settings, bad) = parse_settings("\u{feff}trigger = double-ctrl\n");
    assert_eq!(settings.options.trigger, Trigger::DoubleCtrl);
    assert!(bad.is_empty());
}

#[test]
fn the_keys_can_be_chosen_and_written_back() {
    use qallap_core::settings::trigger_name;

    for value in [
        "double-shift",
        "double-ctrl",
        "ctrl+shift",
        "alt+shift",
        "f8",
        "scroll-lock",
        "ctrl+shift+v",
        "ctrl+alt+enter",
        "shift+f9",
    ] {
        let (settings, bad) =
            parse_settings(&format!("trigger = {value}\nselection-trigger = {value}"));
        assert!(bad.is_empty(), "{value}");
        assert_eq!(trigger_name(settings.options.trigger), value);
        assert_eq!(settings.options.selection, Some(settings.options.trigger));
    }
    let (settings, bad) = parse_settings("selection-trigger = f5\nselection-trigger = auto");
    assert!(bad.is_empty());
    assert_eq!(settings.options.selection, None);
    // Ordinary typing is never a gesture.
    let (_, bad) = parse_settings("trigger = shift+v\ntrigger = v\nselection-trigger = shift");
    assert_eq!(bad, [1, 2, 3]);
}
