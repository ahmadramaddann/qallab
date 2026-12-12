//! The settings file: `key = value`, one per line.

use crate::engine::{Hotkey, Options};
use crate::gesture::Trigger;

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
/// lines that could not be understood; those lines change nothing.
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
        "double-tap-ms" => {
            settings.options.double_tap_ms =
                lower.parse().ok().filter(|ms| (100..=2000).contains(ms))?;
        }
        "pause-hotkey" => settings.options.pause = hotkey(&lower)?,
        "layouts" => settings.layouts = Some(layouts(value)?),
        "ignore" => settings.ignore.extend(
            value
                .split(',')
                .map(str::trim)
                .filter(|name| !name.is_empty())
                .map(str::to_owned),
        ),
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

fn trigger(value: &str) -> Option<Trigger> {
    match value {
        "double-shift" => Some(Trigger::DoubleShift),
        "double-ctrl" => Some(Trigger::DoubleCtrl),
        _ => named_key(value).map(Trigger::Key),
    }
}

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
    const ROWS: [(&str, u16); 4] = [
        ("1234567890", 0x02),
        ("qwertyuiop", 0x10),
        ("asdfghjkl", 0x1E),
        ("zxcvbnm", 0x2C),
    ];
    let mut chars = name.chars();
    let (c, None) = (chars.next()?, chars.next()) else {
        return None;
    };
    ROWS.iter()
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
        // A letter or digit alone, or with Shift, is ordinary typing.
        None if ctrl || alt => typing_key(key)?,
        None => return None,
    };
    Some(Hotkey {
        ctrl,
        shift,
        alt,
        scan,
    })
}

fn layouts(value: &str) -> Option<(String, String)> {
    let id = |id: &str| {
        let id = id.trim();
        (id.len() == 8 && id.bytes().all(|b| b.is_ascii_hexdigit())).then(|| id.to_owned())
    };
    let (a, b) = value.split_once(',')?;
    Some((id(a)?, id(b)?))
}
