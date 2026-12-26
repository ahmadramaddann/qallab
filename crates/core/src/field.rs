//! Deciding what kind of place has the keyboard.

use crate::engine::Field;

/// Window classes of terminals, where typing does not replace a selection.
const TERMINALS: [&str; 5] = [
    "ConsoleWindowClass",
    "CASCADIA_HOSTING_WINDOW_CLASS",
    "mintty",
    "PuTTY",
    "VirtualConsoleClass",
];

/// Terminals known by their program, their window class being shared.
const TERMINAL_PROGRAMS: [&str; 8] = [
    "alacritty.exe",
    "wezterm-gui.exe",
    "hyper.exe",
    "tabby.exe",
    "mobaxterm.exe",
    "securecrt.exe",
    "xshell.exe",
    "kitty.exe",
];

/// The box that takes the keys in an xterm.js terminal, as in VS Code.
const TERMINAL_ELEMENT: &str = "xterm-helper-textarea";

/// Programs where a line break typed into a cell leaves the cell.
const SPREADSHEETS: [&str; 3] = ["excel.exe", "et.exe", "soffice.bin"];

/// Words in a box's label that say it takes a password.
const PASSWORD_LABELS: [&str; 7] = [
    "password",
    "passcode",
    "passwd",
    "كلمة المرور",
    "كلمة السر",
    "الرقم السري",
    "mot de passe",
];

/// Whether a one-line box says by its label or identifier that it takes a
/// password. A password shown in letters is an ordinary text box to Windows,
/// so this is all there is to go by. Erring towards yes costs only a fix that
/// does not happen.
pub fn names_a_password(label: &str, id: &str) -> bool {
    let label = label.to_lowercase();
    let id = id.to_lowercase();
    PASSWORD_LABELS.iter().any(|word| label.contains(word))
        || ["password", "passwd", "passcode"]
            .iter()
            .any(|word| id.contains(word))
        || id == "pass"
        || id == "pwd"
}

/// `element_class` is the class of the focused element, empty when unknown.
/// `is_password` is `None` when the program does not say.
pub fn field_for(
    window_class: &str,
    element_class: &str,
    exe: &str,
    is_password: Option<bool>,
    ignore: &[String],
) -> Field {
    let exe = exe.to_lowercase();
    if is_password == Some(true) {
        Field::Password
    } else if ignore.iter().any(|name| name.to_lowercase() == exe) {
        Field::Ignored
    } else if TERMINALS.contains(&window_class)
        || TERMINAL_PROGRAMS.contains(&exe.as_str())
        || element_class
            .split_whitespace()
            .any(|class| class == TERMINAL_ELEMENT)
    {
        Field::Terminal
    } else if SPREADSHEETS.contains(&exe.as_str()) {
        Field::Spreadsheet
    } else {
        Field::Normal
    }
}

#[cfg(test)]
mod password_labels {
    use super::names_a_password;

    #[test]
    fn a_shown_password_is_known_by_its_box() {
        for (label, id) in [
            ("Password", ""),
            ("كلمة السر", ""),
            ("أعد كتابة كلمة المرور", ""),
            ("", "pass"),
            ("", "new-password"),
        ] {
            assert!(names_a_password(label, id), "{label} {id}");
        }
        for (label, id) in [
            ("Search", "q"),
            ("البريد الإلكتروني", "email"),
            ("Passport number", "passport"),
            ("", ""),
        ] {
            assert!(!names_a_password(label, id), "{label} {id}");
        }
    }
}
