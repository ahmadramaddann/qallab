mod common;

use common::{AR, Desk, US};
use qallap_core::engine::{Action, Field};

const CTRL: u16 = 0x1D;
const SHIFT: u16 = 0x2A;
const V: u16 = 0x2F;

fn asked(d: &Desk) -> usize {
    d.actions
        .iter()
        .filter(|a| **a == Action::ReadSelection)
        .count()
}

/// Ctrl + double Shift on a selection, which the editor then answers with.
fn select_and_fix(d: &mut Desk, selected: &str) {
    d.text.push_str(selected);
    d.selected = Some(selected.to_owned());
    d.ctrl_double_shift();
}

#[test]
fn waits_for_ctrl_release() {
    let mut d = Desk::new();
    d.down(CTRL);
    d.double_shift();
    assert_eq!(asked(&d), 0, "Ctrl is still down");
    d.up(CTRL);
    assert_eq!(asked(&d), 1);
}

#[test]
fn waits_for_shift_release_too() {
    let mut d = Desk::new();
    d.down(CTRL);
    d.double_shift();
    d.down(SHIFT);
    d.up(CTRL);
    assert_eq!(asked(&d), 0, "Shift is still down");
    d.up(SHIFT);
    assert_eq!(asked(&d), 1);
}

#[test]
fn typing_while_waiting_cancels() {
    let mut d = Desk::new();
    d.down(CTRL);
    d.double_shift();
    d.press(V);
    d.up(CTRL);
    assert_eq!(asked(&d), 0);
}

#[test]
fn converts_by_majority_script() {
    let mut d = Desk::new();
    select_and_fix(&mut d, "اثممخ");
    assert_eq!((d.text.as_str(), d.layout), ("hello", US));

    let mut d = Desk::new();
    select_and_fix(&mut d, "lvpfh 12");
    assert_eq!((d.text.as_str(), d.layout), ("مرحبا 12", AR));
}

#[test]
fn nothing_to_convert_changes_nothing() {
    let mut d = Desk::new();
    select_and_fix(&mut d, "123 456");
    assert_eq!((d.text.as_str(), d.layout), ("123 456", US));
    assert_eq!(asked(&d), 1);
}

#[test]
fn too_long_is_ignored() {
    let mut d = Desk::new();
    let long = "h".repeat(5001);
    select_and_fix(&mut d, &long);
    assert_eq!(d.text, long);
    let mut d = Desk::new();
    select_and_fix(&mut d, &"h".repeat(5000));
    assert_eq!(d.text, "ا".repeat(5000));
}

#[test]
fn terminal_has_no_selection_fix() {
    for field in [
        Field::Terminal,
        Field::Password,
        Field::Pending,
        Field::Ignored,
    ] {
        let mut d = Desk::new();
        d.focus(field);
        d.ctrl_double_shift();
        assert_eq!(asked(&d), 0, "{field:?}");
    }
}

#[test]
fn paused_has_no_selection_fix() {
    let mut d = Desk::new();
    d.engine.toggle_pause();
    d.ctrl_double_shift();
    assert_eq!(asked(&d), 0);
}

#[test]
fn an_answer_after_a_click_is_ignored() {
    let mut d = Desk::new();
    d.ctrl_double_shift();
    assert_eq!(asked(&d), 1);
    d.click();
    assert_eq!(d.engine.selection("hello"), None);
}

#[test]
fn an_unasked_answer_is_ignored() {
    assert_eq!(Desk::new().engine.selection("hello"), None);
}

/// The replaced selection is not part of the word typed before it.
#[test]
fn the_word_is_forgotten_after_a_selection_fix() {
    let mut d = Desk::new();
    d.type_keys("abc");
    select_and_fix(&mut d, "hello");
    d.assert_no_fix();
}

#[test]
fn windows_line_breaks_are_normalised() {
    let mut d = Desk::new();
    d.ctrl_double_shift();
    let answer = d.engine.selection("hello\r\nhello\rhello");
    let Some(Action::Replace(replacement)) = answer else {
        panic!("expected a replacement, got {answer:?}");
    };
    assert_eq!(replacement.text, "اثممخ\nاثممخ\nاثممخ");
}

/// A line break typed into a cell leaves it, and the rest would be written
/// over another cell.
#[test]
fn several_lines_are_left_alone_in_a_spreadsheet() {
    for selected in ["اثممخ\nاثممخ", "اثممخ\r\nاثممخ"] {
        let mut d = Desk::new();
        d.engine.focus(Field::Spreadsheet);
        select_and_fix(&mut d, selected);
        assert_eq!(asked(&d), 1);
        assert_eq!(d.text, selected);
    }
}

#[test]
fn one_line_is_still_converted_in_a_spreadsheet() {
    let mut d = Desk::new();
    d.engine.focus(Field::Spreadsheet);
    select_and_fix(&mut d, "اثممخ");
    assert_eq!(d.text, "hello");
}

#[test]
fn the_last_word_is_still_fixed_in_a_spreadsheet() {
    let mut d = Desk::new();
    d.engine.focus(Field::Spreadsheet);
    d.type_keys("lvpfh");
    d.double_shift();
    assert_eq!(d.text, "مرحبا");
}
