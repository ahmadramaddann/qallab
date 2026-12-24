//! WIN-10: a letter and the vowel mark on it. Windows edit boxes, Word and
//! browsers remove one character per Backspace; bash and the newer `cmd` remove
//! the letter with its marks, so in a terminal the count cannot be trusted.
mod common;

use common::{ALT, AR, CTRL, Desk, V};
use qallap_core::engine::Field;
use qallap_core::shortcuts::parse_shortcuts;

/// Passes today and must go on passing: do not count marks as nothing.
#[test]
fn outside_terminals_each_mark_has_its_own_backspace() {
    let mut desk = Desk::new();
    desk.type_keys("one ");
    desk.set_layout(AR);
    desk.type_keys("What");
    desk.double_shift();
    assert_eq!(desk.text, "one What");
}

#[test]
fn in_a_terminal_a_word_with_marks_is_left_alone() {
    let mut desk = Desk::new();
    desk.focus(Field::Terminal);
    desk.set_layout(AR);
    desk.type_keys("What");
    desk.assert_no_fix();
}

#[test]
fn in_a_terminal_a_shortcut_with_marks_is_not_erased_again() {
    let mut desk = Desk::new();
    desk.focus(Field::Terminal);
    desk.shortcuts = parse_shortcuts("j = جزاك الله خيرًا");
    desk.type_keys("=j ");
    desk.assert_no_fix();
}

#[test]
fn in_a_terminal_a_copy_with_marks_is_not_swapped() {
    let mut desk = Desk::new();
    desk.focus(Field::Terminal);
    desk.copy("older");
    desk.copy("خيرًا");
    desk.hold(&[CTRL, ALT]);
    desk.tap(V);
    let pasted = desk.text.clone();
    desk.tap(V);
    assert_eq!(desk.text, pasted);
}
