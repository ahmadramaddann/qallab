//! The settings file: `key = value`, one per line.

use crate::clips::Clips;
use crate::engine::{Hotkey, Options};
use crate::gesture::Trigger;
use crate::keys::scan;

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub enum Language {
    /// Follow Windows.
    #[default]
    Auto,
    Arabic,
    English,
}

#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Settings {
    pub options: Options,
    /// Two Windows layout ids, such as `00000409` and `00000401`.
    pub layouts: Option<(String, String)>,
    /// Program file names to leave alone.
    pub ignore: Vec<String>,
    pub language: Language,
}

/// Reads a settings file. Returns the settings and the numbers (from 1) of the
/// lines that could not be understood; those lines change nothing, except that
/// the good names of an `ignore` line still count.
pub fn parse_settings(src: &str) -> (Settings, Vec<usize>) {
    let mut settings = Settings::default();
    let mut bad = Vec::new();
    for (index, line) in src.trim_start_matches('\u{feff}').lines().enumerate() {
        let line = line.trim();
        if line.is_empty() || line.starts_with('#') {
            continue;
        }
        if apply(&mut settings, line).is_none() {
            bad.push(index + 1);
        }
    }
    (settings, bad)
}

fn apply(settings: &mut Settings, line: &str) -> Option<()> {
    let (key, value) = line.split_once('=')?;
    let value = value.trim();
    let lower = value.to_ascii_lowercase();
    match key.trim().to_ascii_lowercase().as_str() {
        "trigger" => settings.options.trigger = trigger(&lower)?,
        "selection-trigger" => {
            settings.options.selection = match lower.as_str() {
                "auto" => None,
                value => Some(trigger(value)?),
            };
        }
        "double-tap-ms" => {
            settings.options.double_tap_ms =
                lower.parse().ok().filter(|ms| (100..=2000).contains(ms))?;
        }
        "pause-hotkey" => settings.options.pause = hotkey(&lower)?,
        "paste-cycle" => settings.options.paste.cycle = paste_key(&lower)?,
        "paste-add" => settings.options.paste.add = paste_key(&lower)?,
        "paste-add-line" => settings.options.paste.add_line = paste_key(&lower)?,
        "paste-history-size" => {
            settings.options.clips_max = lower
                .parse()
                .ok()
                .filter(|&size| size <= Clips::MAX_ITEMS)?;
        }
        "layouts" => settings.layouts = Some(layouts(value)?),
        "ignore" => return ignore(&mut settings.ignore, value),
        "language" => {
            settings.language = match lower.as_str() {
                "auto" => Language::Auto,
                "ar" => Language::Arabic,
                "en" => Language::English,
                _ => return None,
            }
        }
        _ => return None,
    }
    Some(())
}

/// Adds the program names, forgiving an Arabic comma, quotes and folders.
/// `None` if a name has no extension, as it would match no program.
fn ignore(list: &mut Vec<String>, value: &str) -> Option<()> {
    let mut understood = Some(());
    for entry in value.split([',', '،']) {
        let path = entry.trim().trim_matches(['"', '\'']);
        let name = path.rsplit(['\\', '/']).next().unwrap_or_default().trim();
        match name.rsplit_once('.') {
            Some((stem, extension)) if !stem.is_empty() && !extension.is_empty() => {
                list.push(name.to_owned());
            }
            _ if path.is_empty() => {}
            _ => understood = None,
        }
    }
    understood
}

fn trigger(value: &str) -> Option<Trigger> {
    match value {
        "double-shift" => Some(Trigger::DoubleShift),
        "double-ctrl" => Some(Trigger::DoubleCtrl),
        "ctrl+shift" => Some(Trigger::CtrlShift),
        "alt+shift" => Some(Trigger::AltShift),
        _ if value.contains('+') => hotkey(value).map(Trigger::Combo),
        _ => named_key(value).map(Trigger::Key),
    }
}

/// The value a settings file gives this trigger.
pub fn trigger_name(trigger: Trigger) -> String {
    match trigger {
        Trigger::DoubleShift => "double-shift".to_owned(),
        Trigger::DoubleCtrl => "double-ctrl".to_owned(),
        Trigger::CtrlShift => "ctrl+shift".to_owned(),
        Trigger::AltShift => "alt+shift".to_owned(),
        Trigger::Key(scan) => name_of(scan),
        Trigger::Combo(key) => {
            let held = [
                (key.ctrl, "ctrl+"),
                (key.shift, "shift+"),
                (key.alt, "alt+"),
            ];
            let mut name: String = held.iter().filter(|h| h.0).map(|h| h.1).collect();
            name.push_str(&name_of(key.scan));
            name
        }
    }
}

/// The name of a key that [`hotkey`] accepts.
fn name_of(scan: u16) -> String {
    match scan {
        scan::ENTER => "enter".to_owned(),
        0x45 => "pause".to_owned(),
        0x46 => "scroll-lock".to_owned(),
        0x57 => "f11".to_owned(),
        0x58 => "f12".to_owned(),
        0x3B..=0x44 => format!("f{}", scan - 0x3A),
        _ => TYPING_ROWS
            .iter()
            .find_map(|&(row, first)| row.chars().nth(usize::from(scan.checked_sub(first)?)))
            .map_or_else(String::new, String::from),
    }
}

const TYPING_ROWS: [(&str, u16); 4] = [
    ("1234567890", 0x02),
    ("qwertyuiop", 0x10),
    ("asdfghjkl", 0x1E),
    ("zxcvbnm", 0x2C),
];

/// Keys that type nothing, by name.
fn named_key(name: &str) -> Option<u16> {
    match name {
        "pause" => Some(0x45),
        "scroll-lock" => Some(0x46),
        "f11" => Some(0x57),
        "f12" => Some(0x58),
        _ => {
            let number: u16 = name.strip_prefix('f')?.parse().ok()?;
            (1..=10).contains(&number).then(|| 0x3A + number)
        }
    }
}

/// Letters and digits, by their US positions.
fn typing_key(name: &str) -> Option<u16> {
    let mut chars = name.chars();
    let (c, None) = (chars.next()?, chars.next()) else {
        return None;
    };
    TYPING_ROWS
        .iter()
        .find_map(|&(row, first)| Some(first + u16::try_from(row.find(c)?).ok()?))
}

/// Such as `ctrl+shift+f12`.
fn hotkey(value: &str) -> Option<Hotkey> {
    let mut parts: Vec<&str> = value.split('+').map(str::trim).collect();
    let key = parts.pop()?;
    let (mut ctrl, mut shift, mut alt) = (false, false, false);
    for part in parts {
        match part {
            "ctrl" => ctrl = true,
            "shift" => shift = true,
            "alt" => alt = true,
            _ => return None,
        }
    }
    let scan = match named_key(key) {
        Some(scan) => scan,
        // A letter, a digit or Enter alone, or with Shift, is ordinary typing.
        None if !(ctrl || alt) => return None,
        None if key == "enter" => scan::ENTER,
        None => typing_key(key)?,
    };
    Some(Hotkey {
        ctrl,
        shift,
        alt,
        scan,
    })
}

/// A paste sequence lasts while Ctrl and Alt are held, so a key needs both.
fn paste_key(value: &str) -> Option<Hotkey> {
    hotkey(value).filter(|key| key.ctrl && key.alt)
}

fn layouts(value: &str) -> Option<(String, String)> {
    let id = |id: &str| {
        let id = id.trim();
        (id.len() == 8 && id.bytes().all(|b| b.is_ascii_hexdigit())).then(|| id.to_owned())
    };
    let (a, b) = value.split_once(',')?;
    Some((id(a)?, id(b)?))
}
