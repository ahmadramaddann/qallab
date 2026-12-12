use qallab_core::engine::Field;
use qallab_core::field::field_for;

fn ignore() -> Vec<String> {
    vec!["KeePass.exe".to_owned()]
}

#[test]
fn password_beats_everything() {
    let field = field_for("ConsoleWindowClass", "keepass.exe", Some(true), &ignore());
    assert_eq!(field, Field::Password);
}

#[test]
fn ignored_exe_any_case() {
    let field = field_for("Edit", "KEEPASS.EXE", Some(false), &ignore());
    assert_eq!(field, Field::Ignored);
}

#[test]
fn console_is_terminal() {
    for class in ["ConsoleWindowClass", "CASCADIA_HOSTING_WINDOW_CLASS"] {
        assert_eq!(field_for(class, "x.exe", Some(false), &[]), Field::Terminal);
    }
}

#[test]
fn unknown_is_normal() {
    assert_eq!(field_for("", "", None, &ignore()), Field::Normal);
    assert_eq!(
        field_for("Edit", "notepad.exe", Some(false), &ignore()),
        Field::Normal
    );
}

/// Typing does not replace a selection in any terminal, not just Windows' own.
#[test]
fn other_terminals_are_terminals() {
    for class in ["mintty", "PuTTY", "VirtualConsoleClass"] {
        assert_eq!(
            field_for(class, "x.exe", None, &[]),
            Field::Terminal,
            "{class}"
        );
    }
}

#[test]
fn spreadsheets_are_told_apart() {
    for exe in ["excel.exe", "EXCEL.EXE", "et.exe", "soffice.bin"] {
        assert_eq!(
            field_for("", exe, Some(false), &[]),
            Field::Spreadsheet,
            "{exe}"
        );
    }
    assert_eq!(field_for("", "excel.exe", Some(true), &[]), Field::Password);
}
