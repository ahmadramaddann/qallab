//! The shortcuts file: `name, alias = text`, one per line.

/// What a new shortcuts file holds.
pub const EXAMPLE: &str = "\
# Qallap shortcuts — اختصارات قلّاب
# One per line:   shortcut, alias = text
# Type =shortcut then Space.   اكتب ‎=الاختصار ثم مسافة
# {date} is today's date and {time} is the time.
#
سلام = السلام عليكم ورحمة الله وبركاته
جزاك = جزاك الله خيرًا
بسم = بسم الله الرحمن الرحيم
d, date = {date}
t, time = {time}
";

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Shortcut {
    pub names: Vec<String>,
    pub text: String,
}

/// The local date and time, for `{date}` and `{time}`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct LocalTime {
    pub year: u16,
    pub month: u8,
    pub day: u8,
    pub hour: u8,
    pub minute: u8,
}

/// Reads a shortcuts file. Lines that are not shortcuts are skipped.
pub fn parse_shortcuts(src: &str) -> Vec<Shortcut> {
    src.trim_start_matches('\u{feff}')
        .lines()
        .filter_map(parse_line)
        .collect()
}

pub(crate) fn parse_line(line: &str) -> Option<Shortcut> {
    let line = line.trim();
    if line.starts_with('#') {
        return None;
    }
    let (names, text) = line.split_once('=')?;
    let names: Vec<String> = names
        .split([',', '،'])
        .map(str::trim)
        .filter(|name| !name.is_empty())
        .map(str::to_owned)
        .collect();
    let text = text.trim();
    if names.is_empty() || text.is_empty() {
        return None;
    }
    Some(Shortcut {
        names,
        text: text.to_owned(),
    })
}

/// Fills in `{date}` (DD/MM/YYYY) and `{time}` (HH:MM).
pub fn fill(text: &str, now: LocalTime) -> String {
    let date = format!("{:02}/{:02}/{:04}", now.day, now.month, now.year);
    let time = format!("{:02}:{:02}", now.hour, now.minute);
    text.replace("{date}", &date).replace("{time}", &time)
}
