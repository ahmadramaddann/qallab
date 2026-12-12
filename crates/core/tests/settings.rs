use qallab_core::engine::{Hotkey, Options};
use qallab_core::gesture::Trigger;
use qallab_core::settings::{Language, Settings, parse_settings};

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
        "# Qallab settings\r\n\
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

#[test]
fn bom_is_accepted() {
    let (settings, bad) = parse_settings("\u{feff}trigger = double-ctrl\n");
    assert_eq!(settings.options.trigger, Trigger::DoubleCtrl);
    assert!(bad.is_empty());
}
