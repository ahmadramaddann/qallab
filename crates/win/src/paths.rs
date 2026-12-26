//! The data folder and the two files in it.

use std::fs::{self, OpenOptions};
use std::io::{self, Read, Write};
use std::path::{Path, PathBuf};

use qallap_core::settings::{Settings, parse_settings};

use crate::strings::Lang;

pub const SHORTCUTS_FILE: &str = "shortcuts.txt";
pub const SETTINGS_FILE: &str = "settings.ini";

/// Anything larger is not a file we wrote or expect.
pub const MAX_FILE_BYTES: u64 = 1024 * 1024;

/// What the installer runs the program with when its "start with Windows" box
/// is ticked.
pub const STARTUP_ARGUMENT: &str = "--start-with-windows";

/// Whether these arguments, the program's path first, carry it.
pub fn asks_to_start_with_windows(args: impl IntoIterator<Item = String>) -> bool {
    args.into_iter().skip(1).any(|arg| arg == STARTUP_ARGUMENT)
}

pub use qallap_core::shortcuts::EXAMPLE as SHORTCUTS_EXAMPLE;

/// The file 0.1.0 wrote, in which every example was switched off.
const SHORTCUTS_EXAMPLE_0_1: &str = "\
# Qallab shortcuts — اختصارات قلّاب
# One per line:   shortcut, alias = text
# Type =shortcut then Space.   اكتب ‎=الاختصار ثم مسافة
# {date} is today's date and {time} is the time.
#
# Remove the # in front of a line to use it:
# سلام = السلام عليكم ورحمة الله وبركاته
# جزاك = جزاك الله خيرًا
# بسم = بسم الله الرحمن الرحيم
# d, date = {date}
# t, time = {time}
";

pub const SETTINGS_EXAMPLE: &str = "\
# Qallap settings — إعدادات قلّاب
# Remove the # in front of a line to change it. Saved changes apply by themselves.
#
# The gesture that fixes the last word (the Keys page sets these two):
# double-shift, double-ctrl, ctrl+shift, alt+shift, pause, scroll-lock,
# f1 to f12, or a combination with ctrl or alt, such as ctrl+shift+v.
# trigger = double-shift
# The gesture that converts a selection. auto holds Ctrl (Shift for
# double-ctrl) with the one above, or Ctrl with double Shift.
# selection-trigger = auto
# The longest time between the two taps, in milliseconds (100 to 2000).
# double-tap-ms = 400
# Pause and resume.
# pause-hotkey = ctrl+shift+f12
# Paste recent copies: hold Ctrl+Alt and press V again to go further back.
# A paste key needs both ctrl and alt.
# paste-cycle = ctrl+alt+v
# Add the next older copy after it, or on a new line.
# paste-add = ctrl+alt+shift+v
# paste-add-line = ctrl+alt+shift+enter
# How many copies to remember, in memory only (0 to 100; 0 turns this off).
# paste-history-size = 20
# The two layouts, when more than two are installed (Windows layout ids).
# layouts = 00000409, 00000401
# Programs to leave alone, by file name.
# ignore = keepass.exe, mstsc.exe
# Menu language: auto, ar or en.
# language = auto
";

/// Whether the window should open by itself: after installing, and once after
/// each update. Notes `version` in the folder. A folder that cannot be written
/// is never due, so the window cannot come back every time.
pub fn welcome_due(dir: &Path, version: &str) -> bool {
    let mark = dir.join("welcomed");
    fs::read_to_string(&mark).ok().as_deref() != Some(version) && fs::write(&mark, version).is_ok()
}

/// The settings text with the menu language set, everything else as it was.
pub fn set_language(text: &str, lang: Lang) -> String {
    let value = match lang {
        Lang::Arabic => "ar",
        Lang::English => "en",
    };
    set_setting(text, "language", value)
}

/// The settings text with `key` set to `value`, everything else as it was.
pub fn set_setting(text: &str, key: &str, value: &str) -> String {
    let line = format!("{key} = {value}");
    let wanted = key;
    let ending = if text.contains("\r\n") { "\r\n" } else { "\n" };
    let mut found = false;
    let mut new: String = text
        .split_inclusive('\n')
        .map(|old| {
            let body = old.trim_end_matches(['\r', '\n']);
            let sets_it = body.split_once('=').is_some_and(|(key, _)| {
                key.trim_start_matches('\u{feff}')
                    .trim()
                    .eq_ignore_ascii_case(wanted)
            });
            if sets_it {
                found = true;
                format!("{line}{}", &old[body.len()..])
            } else {
                old.to_owned()
            }
        })
        .collect();
    if !found {
        if !new.is_empty() && !new.ends_with('\n') {
            new.push_str(ending);
        }
        new.push_str(&line);
        new.push_str(ending);
    }
    new
}

/// The folder's name before 0.2.0.
const OLD_FOLDER: &str = "qallab";

fn app_data(folder: &str) -> Option<PathBuf> {
    let appdata = std::env::var_os("APPDATA").filter(|v| !v.is_empty())?;
    Some(Path::new(&appdata).join(folder))
}

/// `%APPDATA%\qallap`, if Windows says where that is.
pub fn data_dir() -> Option<PathBuf> {
    app_data("qallap")
}

/// Where 0.1.0 kept the files.
pub fn old_data_dir() -> Option<PathBuf> {
    app_data(OLD_FOLDER)
}

/// Copies the user's two files to the new folder, once. The old ones stay.
pub fn migrate_data(old: &Path, new: &Path) -> io::Result<()> {
    if new.exists() || !old.is_dir() {
        return Ok(());
    }
    fs::create_dir_all(new)?;
    for name in [SHORTCUTS_FILE, SETTINGS_FILE] {
        match fs::copy(old.join(name), new.join(name)) {
            Err(error) if error.kind() != io::ErrorKind::NotFound => return Err(error),
            _ => {}
        }
    }
    Ok(())
}

/// Writes the commented examples where a file is missing. Never overwrites.
pub fn ensure_files_in(dir: &Path) -> io::Result<()> {
    fs::create_dir_all(dir)?;
    for (name, example) in [
        (SHORTCUTS_FILE, SHORTCUTS_EXAMPLE),
        (SETTINGS_FILE, SETTINGS_EXAMPLE),
    ] {
        match OpenOptions::new()
            .write(true)
            .create_new(true)
            .open(dir.join(name))
        {
            Ok(mut file) => file.write_all(example.as_bytes())?,
            Err(error) if error.kind() == io::ErrorKind::AlreadyExists => {}
            Err(error) => return Err(error),
        }
    }
    replace_old_example(&dir.join(SHORTCUTS_FILE))
}

/// Gives the working examples to someone who never changed the old file.
fn replace_old_example(path: &Path) -> io::Result<()> {
    let untouched = read_limited(path).is_some_and(|text| {
        text.trim_start_matches('\u{feff}').replace("\r\n", "\n") == SHORTCUTS_EXAMPLE_0_1
    });
    if untouched {
        fs::write(path, SHORTCUTS_EXAMPLE)?;
    }
    Ok(())
}

/// The settings to use for the file's text, as [`load_text`] gives it, and the
/// numbers of the lines not understood. For an unreadable file there are no
/// numbers: what is in force stays, or at the start the defaults with no copies
/// kept, so that a choice we cannot read is not undone.
pub fn settings_from(
    text: Option<&str>,
    in_force: Option<&Settings>,
) -> (Settings, Option<Vec<usize>>) {
    if let Some(text) = text {
        let (settings, bad) = parse_settings(text);
        return (settings, Some(bad));
    }
    let settings = in_force.cloned().unwrap_or_else(|| {
        let mut settings = Settings::default();
        settings.options.clips_max = 0;
        settings
    });
    (settings, None)
}

/// Why the shortcuts file was not saved.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SaveError {
    /// Someone else changed it since it was read.
    Changed,
    /// It holds something we cannot read, so we leave it.
    Unreadable,
    Io,
}

/// The text of one of the two files: empty if there is none, `None` if it is there
/// but cannot be read.
pub fn load_text(path: &Path) -> Option<String> {
    match fs::metadata(path) {
        Err(error) if error.kind() == io::ErrorKind::NotFound => Some(String::new()),
        _ => read_limited(path),
    }
}

/// Saves `new` if the file still says `loaded`. The file is replaced in one
/// step, so it is never left half written.
pub fn save_shortcuts(path: &Path, loaded: &str, new: &str) -> Result<(), SaveError> {
    match load_text(path) {
        None => return Err(SaveError::Unreadable),
        Some(current) if current != loaded => return Err(SaveError::Changed),
        Some(_) => {}
    }
    if new.len() as u64 > MAX_FILE_BYTES {
        return Err(SaveError::Io);
    }
    let beside = path.with_extension("tmp");
    let written = fs::write(&beside, new).and_then(|()| fs::rename(&beside, path));
    written.map_err(|_| {
        let _ = fs::remove_file(&beside);
        SaveError::Io
    })
}

/// The file's text, or `None` if it is missing, too large or not text.
/// Accepts UTF-8, and UTF-16 with a byte order mark.
pub fn read_limited(path: &Path) -> Option<String> {
    let mut bytes = Vec::new();
    fs::File::open(path)
        .ok()?
        .take(MAX_FILE_BYTES + 1)
        .read_to_end(&mut bytes)
        .ok()?;
    if bytes.len() as u64 > MAX_FILE_BYTES {
        return None;
    }
    let utf16 = |bytes: &[u8], read: fn([u8; 2]) -> u16| {
        let (pairs, odd) = bytes.as_chunks::<2>();
        if !odd.is_empty() {
            return None;
        }
        let units: Vec<u16> = pairs.iter().map(|&pair| read(pair)).collect();
        String::from_utf16(&units).ok()
    };
    match bytes.as_slice() {
        [0xFF, 0xFE, rest @ ..] => utf16(rest, u16::from_le_bytes),
        [0xFE, 0xFF, rest @ ..] => utf16(rest, u16::from_be_bytes),
        _ => String::from_utf8(bytes).ok(),
    }
}

#[cfg(test)]
mod tests {
    use std::fs;
    use std::path::PathBuf;

    use qallap_core::settings::Language;
    use qallap_core::shortcuts::parse_shortcuts;

    use super::*;

    /// A new empty folder, removed when the test ends.
    struct Folder(PathBuf);

    impl Folder {
        fn new(name: &str) -> Self {
            let path = std::env::temp_dir().join(format!("qallap-{name}-{}", std::process::id()));
            let _ = fs::remove_dir_all(&path);
            fs::create_dir_all(&path).unwrap();
            Self(path)
        }
    }

    impl Drop for Folder {
        fn drop(&mut self) {
            let _ = fs::remove_dir_all(&self.0);
        }
    }

    #[test]
    fn only_the_installer_argument_asks_to_start_with_windows() {
        let args = |list: &[&str]| list.iter().map(|a| a.to_string()).collect::<Vec<_>>();
        assert!(asks_to_start_with_windows(args(&[
            "qallap.exe",
            STARTUP_ARGUMENT
        ])));
        assert!(!asks_to_start_with_windows(args(&["qallap.exe"])));
        // The program's own path is not an argument.
        assert!(!asks_to_start_with_windows(args(&[STARTUP_ARGUMENT])));
    }

    /// The installer's box, ticked from the start, runs the program with it.
    #[test]
    fn the_installer_offers_to_start_with_windows() {
        let script = include_str!("../../../installer/qallap.iss");
        let task = script.lines().find(|l| l.starts_with("Name: \"startup\""));
        let task = task.expect("no startup task");
        assert!(task.contains("checkedonce"), "{task}");
        let run = script
            .lines()
            .find(|l| l.contains(STARTUP_ARGUMENT))
            .expect("not run");
        assert!(
            run.contains("Tasks: startup") && run.contains("runasoriginaluser"),
            "{run}"
        );
    }

    #[test]
    fn ensure_files_creates_what_is_missing_and_never_overwrites() {
        let folder = Folder::new("ensure");
        let dir = folder.0.join("qallap");
        ensure_files_in(&dir).unwrap();
        assert!(dir.join(SETTINGS_FILE).exists());
        fs::write(dir.join(SHORTCUTS_FILE), "mine = kept").unwrap();
        ensure_files_in(&dir).unwrap();
        assert_eq!(
            fs::read_to_string(dir.join(SHORTCUTS_FILE)).unwrap(),
            "mine = kept"
        );
    }

    #[test]
    fn a_new_file_has_working_examples() {
        let names: Vec<String> = parse_shortcuts(SHORTCUTS_EXAMPLE)
            .into_iter()
            .map(|shortcut| shortcut.names.join(" "))
            .collect();
        assert_eq!(names, ["سلام", "جزاك", "بسم", "d date", "t time"]);
    }

    #[test]
    fn the_untouched_old_example_is_replaced() {
        // What 0.1.0 wrote, under its old name, also as re-saved by Notepad.
        assert!(SHORTCUTS_EXAMPLE_0_1.starts_with("# Qallab shortcuts"));
        let crlf = format!("\u{feff}{}", SHORTCUTS_EXAMPLE_0_1.replace('\n', "\r\n"));
        for (i, old) in [SHORTCUTS_EXAMPLE_0_1, &crlf].into_iter().enumerate() {
            let folder = Folder::new(&format!("old-{i}"));
            fs::write(folder.0.join(SHORTCUTS_FILE), old).unwrap();
            ensure_files_in(&folder.0).unwrap();
            assert_eq!(
                fs::read_to_string(folder.0.join(SHORTCUTS_FILE)).unwrap(),
                SHORTCUTS_EXAMPLE
            );
        }
        let folder = Folder::new("changed");
        let changed = format!("{SHORTCUTS_EXAMPLE_0_1}me = mine\n");
        fs::write(folder.0.join(SHORTCUTS_FILE), &changed).unwrap();
        ensure_files_in(&folder.0).unwrap();
        assert_eq!(
            fs::read_to_string(folder.0.join(SHORTCUTS_FILE)).unwrap(),
            changed
        );
    }

    #[test]
    fn a_save_refuses_to_overwrite_a_newer_file() {
        let folder = Folder::new("newer");
        let path = folder.0.join(SHORTCUTS_FILE);
        fs::write(&path, "b = 2").unwrap();
        assert_eq!(
            save_shortcuts(&path, "a = 1", "a = 3"),
            Err(SaveError::Changed)
        );
        assert_eq!(fs::read_to_string(&path).unwrap(), "b = 2");
    }

    #[test]
    fn an_unreadable_file_is_never_replaced() {
        let folder = Folder::new("unreadable");
        let path = folder.0.join(SHORTCUTS_FILE);
        fs::write(&path, [0xC3, 0x28]).unwrap();
        assert_eq!(load_text(&path), None);
        assert_eq!(
            save_shortcuts(&path, "", "a = 1"),
            Err(SaveError::Unreadable)
        );
        assert_eq!(fs::read(&path).unwrap(), [0xC3, 0x28]);
    }

    #[test]
    fn a_save_replaces_the_file_whole() {
        let folder = Folder::new("save");
        let path = folder.0.join(SHORTCUTS_FILE);
        // A missing file reads as empty and may be created.
        assert_eq!(load_text(&path).as_deref(), Some(""));
        save_shortcuts(&path, "", "a = 1\n").unwrap();
        save_shortcuts(&path, "a = 1\n", "a = 2\n").unwrap();
        assert_eq!(fs::read_to_string(&path).unwrap(), "a = 2\n");
        assert_eq!(fs::read_dir(&folder.0).unwrap().count(), 1);
    }

    #[test]
    fn the_settings_example_changes_nothing_until_edited() {
        let (settings, bad) = parse_settings(SETTINGS_EXAMPLE);
        assert_eq!((settings, bad), (Settings::default(), Vec::new()));
    }

    #[test]
    fn the_settings_example_shows_the_paste_settings() {
        for key in [
            "paste-cycle",
            "paste-add",
            "paste-add-line",
            "paste-history-size",
        ] {
            let line = SETTINGS_EXAMPLE
                .lines()
                .find_map(|line| {
                    line.strip_prefix("# ")
                        .filter(|l| l.starts_with(&format!("{key} =")))
                })
                .unwrap_or_else(|| panic!("{key} is not shown"));
            // Uncommented as it stands, it is the default.
            assert_eq!(
                parse_settings(line),
                (Settings::default(), Vec::new()),
                "{line}"
            );
        }
    }

    #[test]
    fn a_settings_file_that_cannot_be_read_keeps_what_is_in_force() {
        let (mine, _) = parse_settings("ignore = keepass.exe");
        assert_eq!(settings_from(None, Some(&mine)), (mine, None));
    }

    /// Nothing is known of what the person chose, so nothing is kept of what
    /// they copy.
    #[test]
    fn an_unreadable_file_at_the_start_keeps_no_copies() {
        let (settings, bad) = settings_from(None, None);
        assert_eq!(settings.options.clips_max, 0);
        assert_eq!(bad, None);
    }

    /// A missing file reads as empty, and gives the defaults again.
    #[test]
    fn a_file_that_can_be_read_replaces_what_is_in_force() {
        let (mine, _) = parse_settings("ignore = keepass.exe");
        assert_eq!(
            settings_from(Some(""), Some(&mine)),
            (Settings::default(), Some(Vec::new()))
        );
        assert_eq!(settings_from(Some("x"), None).1, Some(vec![1]));
    }

    #[test]
    fn old_files_are_copied_once_and_left_in_place() {
        let folder = Folder::new("migrate");
        let (old, new) = (folder.0.join("qallab"), folder.0.join("qallap"));
        fs::create_dir_all(&old).unwrap();
        fs::write(old.join(SHORTCUTS_FILE), "mine = kept").unwrap();
        migrate_data(&old, &new).unwrap();
        assert_eq!(
            fs::read_to_string(new.join(SHORTCUTS_FILE)).unwrap(),
            "mine = kept"
        );
        assert!(old.join(SHORTCUTS_FILE).exists());
        fs::write(old.join(SHORTCUTS_FILE), "later = no").unwrap();
        migrate_data(&old, &new).unwrap();
        assert_eq!(
            fs::read_to_string(new.join(SHORTCUTS_FILE)).unwrap(),
            "mine = kept"
        );
    }

    #[test]
    fn nothing_to_migrate_creates_nothing() {
        let folder = Folder::new("nothing");
        migrate_data(&folder.0.join("qallab"), &folder.0.join("qallap")).unwrap();
        assert!(!folder.0.join("qallap").exists());
    }

    #[test]
    fn the_window_is_due_once_after_installing_and_after_an_update() {
        let folder = Folder::new("welcome");
        assert!(welcome_due(&folder.0, "0.2.3"));
        assert!(!welcome_due(&folder.0, "0.2.3"));
        assert!(welcome_due(&folder.0, "0.2.4"));
        assert!(!welcome_due(&folder.0, "0.2.4"));
        // 0.2.3 and earlier left the file empty.
        fs::write(folder.0.join("welcomed"), "").unwrap();
        assert!(welcome_due(&folder.0, "0.2.3"));
        assert!(!welcome_due(&folder.0, "0.2.3"));
        assert!(!welcome_due(&folder.0.join("absent"), "0.2.3"));
    }

    #[test]
    fn choosing_a_language_changes_only_that_line() {
        let added = set_language("# c\r\n# language = auto\r\n", Lang::Arabic);
        assert_eq!(added, "# c\r\n# language = auto\r\nlanguage = ar\r\n");
        let replaced = set_language("Language = en\ntrigger = f5", Lang::Arabic);
        assert_eq!(replaced, "language = ar\ntrigger = f5");
        assert_eq!(
            set_language("x = 1", Lang::English),
            "x = 1\nlanguage = en\n"
        );
        let (settings, bad) = parse_settings(&added);
        assert_eq!(settings.language, Language::Arabic);
        assert!(bad.is_empty());
    }

    #[test]
    fn reads_utf8_and_the_utf16_that_notepad_can_save() {
        let folder = Folder::new("read");
        let path = folder.0.join("f");
        fs::write(&path, "\u{feff}سلام = x").unwrap();
        assert_eq!(read_limited(&path).as_deref(), Some("\u{feff}سلام = x"));
        for big_endian in [false, true] {
            let bytes: Vec<u8> = "\u{feff}سلام = x"
                .encode_utf16()
                .flat_map(|u| {
                    if big_endian {
                        u.to_be_bytes()
                    } else {
                        u.to_le_bytes()
                    }
                })
                .collect();
            fs::write(&path, bytes).unwrap();
            assert_eq!(read_limited(&path).as_deref(), Some("سلام = x"));
        }
    }

    #[test]
    fn missing_huge_or_broken_files_are_ignored() {
        let folder = Folder::new("bad");
        assert_eq!(read_limited(&folder.0.join("absent")), None);
        let path = folder.0.join("f");
        fs::write(&path, vec![b'a'; MAX_FILE_BYTES as usize + 1]).unwrap();
        assert_eq!(read_limited(&path), None);
        fs::write(&path, [0xC3, 0x28]).unwrap();
        assert_eq!(read_limited(&path), None);
    }
}
