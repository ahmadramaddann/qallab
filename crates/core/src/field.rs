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
