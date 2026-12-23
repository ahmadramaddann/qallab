use qallap_core::engine::Field;
use qallap_core::field::field_for;

fn ignore() -> Vec<String> {
    vec!["KeePass.exe".to_owned()]
}

#[test]
fn password_beats_everything() {
    let field = field_for(
        "ConsoleWindowClass",
        "",
        "keepass.exe",
        Some(true),
        &ignore(),
    );
    assert_eq!(field, Field::Password);
}

#[test]
fn ignored_exe_any_case() {
    let field = field_for("Edit", "", "KEEPASS.EXE", Some(false), &ignore());
    assert_eq!(field, Field::Ignored);
}

#[test]
fn console_is_terminal() {
    for class in ["ConsoleWindowClass", "CASCADIA_HOSTING_WINDOW_CLASS"] {
        assert_eq!(
            field_for(class, "", "x.exe", Some(false), &[]),
            Field::Terminal
        );
    }
}

#[test]
fn unknown_is_normal() {
    assert_eq!(field_for("", "", "", None, &ignore()), Field::Normal);
    assert_eq!(
        field_for("Edit", "", "notepad.exe", Some(false), &ignore()),
        Field::Normal
    );
}

/// Typing does not replace a selection in any terminal, not just Windows' own.
#[test]
fn other_terminals_are_terminals() {
    for class in ["mintty", "PuTTY", "VirtualConsoleClass"] {
        assert_eq!(
            field_for(class, "", "x.exe", None, &[]),
            Field::Terminal,
            "{class}"
        );
    }
}

#[test]
fn spreadsheets_are_told_apart() {
    for exe in ["excel.exe", "EXCEL.EXE", "et.exe", "soffice.bin"] {
        assert_eq!(
            field_for("", "", exe, Some(false), &[]),
            Field::Spreadsheet,
            "{exe}"
        );
    }
    assert_eq!(
        field_for("", "", "excel.exe", Some(true), &[]),
        Field::Password
    );
}

/// Terminals that share their window class with other programs.
#[test]
fn terminals_known_by_their_program() {
    for exe in [
        "alacritty.exe",
        "wezterm-gui.exe",
        "Hyper.exe",
        "Tabby.exe",
        "MobaXterm.exe",
        "SecureCRT.exe",
        "Xshell.exe",
        "kitty.exe",
    ] {
        assert_eq!(
            field_for("", "", exe, Some(false), &[]),
            Field::Terminal,
            "{exe}"
        );
    }
}

/// VS Code and many web pages draw their terminal with xterm.js, which takes
/// the keys in a box of this class.
#[test]
fn a_terminal_inside_another_program_is_known_by_its_box() {
    let field = |element| field_for("Chrome_WidgetWin_1", element, "Code.exe", Some(false), &[]);
    assert_eq!(field("xterm-helper-textarea"), Field::Terminal);
    assert_eq!(field("a xterm-helper-textarea b"), Field::Terminal);
    assert_eq!(field("inputarea monaco-mouse-cursor-text"), Field::Normal);
}
