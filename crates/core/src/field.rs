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

/// Programs where a line break typed into a cell leaves the cell.
const SPREADSHEETS: [&str; 3] = ["excel.exe", "et.exe", "soffice.bin"];

/// `is_password` is `None` when the program does not say.
pub fn field_for(
    window_class: &str,
    exe: &str,
    is_password: Option<bool>,
    ignore: &[String],
) -> Field {
    let exe = exe.to_lowercase();
    if is_password == Some(true) {
        Field::Password
    } else if ignore.iter().any(|name| name.to_lowercase() == exe) {
        Field::Ignored
    } else if TERMINALS.contains(&window_class) {
        Field::Terminal
    } else if SPREADSHEETS.contains(&exe.as_str()) {
        Field::Spreadsheet
    } else {
        Field::Normal
    }
}
