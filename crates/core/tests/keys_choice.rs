//! The gestures a person may choose.
mod common;

use common::{Desk, US};
use qallap_core::engine::{Action, Hotkey, Options};
use qallap_core::gesture::Trigger;
use qallap_core::keys::scan;

const CTRL: u16 = scan::CTRL;
const SHIFT: u16 = scan::LSHIFT;
const ALT: u16 = scan::ALT;
const V: u16 = 0x2F;
const F8: u16 = 0x42;

fn ctrl_shift_v() -> Hotkey {
    Hotkey {
        ctrl: true,
        shift: true,
        alt: false,
        scan: V,
    }
}

fn desk(trigger: Trigger, selection: Option<Trigger>) -> Desk {
    Desk::with(Options {
        trigger,
        selection,
        ..Options::default()
    })
}

fn typed(trigger: Trigger) -> Desk {
    let mut desk = desk(trigger, None);
    desk.type_keys("lvpfh");
    desk
}

fn together(desk: &mut Desk, keys: &[u16]) {
    desk.hold(keys);
    desk.release(keys);
}

fn asked(desk: &Desk) -> usize {
    let read = |a: &&Action| matches!(a, Action::ReadSelection);
    desk.actions.iter().filter(read).count()
}

#[test]
fn ctrl_shift_tapped_together_fixes_and_undoes() {
    let mut d = typed(Trigger::CtrlShift);
    together(&mut d, &[CTRL, SHIFT]);
    assert_eq!(d.text, "مرحبا");
    together(&mut d, &[SHIFT, CTRL]);
    assert_eq!(d.text, "lvpfh");
}

#[test]
fn alt_shift_keeps_the_word_whichever_is_let_go_first() {
    let mut d = typed(Trigger::AltShift);
    d.hold(&[ALT, SHIFT]);
    d.up(ALT);
    d.up(SHIFT);
    assert_eq!(d.text, "مرحبا");
}

#[test]
fn alt_alone_still_forgets_the_word_with_alt_shift() {
    let mut d = typed(Trigger::AltShift);
    d.press(ALT);
    together(&mut d, &[ALT, SHIFT]);
    assert_eq!(d.text, "lvpfh");
}

#[test]
fn a_chord_used_for_something_else_is_not_a_tap() {
    let mut d = typed(Trigger::CtrlShift);
    d.chord(&[CTRL, SHIFT], 0x14); // Ctrl+Shift+T
    together(&mut d, &[CTRL, SHIFT]);
    assert_eq!(d.text, "lvpfh", "the word was forgotten");

    let mut d = typed(Trigger::CtrlShift);
    d.hold(&[CTRL, SHIFT]);
    d.click();
    d.release(&[CTRL, SHIFT]);
    assert_eq!(d.text, "lvpfh");

    let mut d = typed(Trigger::CtrlShift);
    d.hold(&[CTRL, SHIFT]);
    d.wait(2000);
    d.release(&[CTRL, SHIFT]);
    assert_eq!(d.text, "lvpfh", "held too long");

    let mut d = typed(Trigger::CtrlShift);
    together(&mut d, &[CTRL, ALT, SHIFT]);
    assert_eq!(d.text, "lvpfh");
}

#[test]
fn ctrl_double_shift_still_converts_a_selection_beside_a_chord() {
    let mut d = desk(Trigger::CtrlShift, None);
    d.text = "lvpfh".into();
    d.selected = Some("lvpfh".into());
    d.ctrl_double_shift();
    assert_eq!(d.text, "مرحبا");
    assert_eq!(asked(&d), 1);
}

#[test]
fn a_combination_fires_when_everything_is_let_go() {
    let mut d = typed(Trigger::Combo(ctrl_shift_v()));
    d.hold(&[CTRL, SHIFT]);
    d.press(V);
    assert_eq!(d.text, "lvpfh", "typing now would go with Ctrl held");
    assert_eq!(d.swallowed, [V, V]);
    d.release(&[CTRL, SHIFT]);
    assert_eq!(d.text, "مرحبا");
}

#[test]
fn a_combination_is_left_to_the_program_where_nothing_is_typed() {
    use qallap_core::engine::Field;
    let mut d = desk(Trigger::Combo(ctrl_shift_v()), None);
    d.focus(Field::Password);
    d.chord(&[CTRL, SHIFT], V);
    assert!(d.swallowed.is_empty());
}

#[test]
fn a_click_before_letting_go_cancels_a_combination() {
    let mut d = typed(Trigger::Combo(ctrl_shift_v()));
    d.hold(&[CTRL, SHIFT]);
    d.press(V);
    d.click();
    d.release(&[CTRL, SHIFT]);
    assert_eq!(d.text, "lvpfh");
}

#[test]
fn a_selection_may_have_its_own_keys() {
    let mut d = desk(Trigger::DoubleShift, Some(Trigger::Combo(ctrl_shift_v())));
    d.text = "lvpfh".into();
    d.selected = Some("lvpfh".into());
    d.ctrl_double_shift();
    assert_eq!(asked(&d), 0, "the old gesture is given up");
    d.chord(&[CTRL, SHIFT], V);
    assert_eq!(d.text, "مرحبا");
}

#[test]
fn a_selection_on_a_single_key_and_on_a_chord() {
    for (selection, keys) in [
        (Trigger::Key(F8), &[F8][..]),
        (Trigger::CtrlShift, &[CTRL, SHIFT][..]),
        (Trigger::DoubleCtrl, &[CTRL][..]),
    ] {
        let mut d = desk(Trigger::DoubleShift, Some(selection));
        d.selected = Some("lvpfh".into());
        d.text = "lvpfh".into();
        d.set_layout(US);
        together(&mut d, keys);
        if selection == Trigger::DoubleCtrl {
            together(&mut d, keys);
        }
        assert_eq!(d.text, "مرحبا", "{selection:?}");
    }
}

#[test]
fn the_same_keys_for_both_mean_the_word() {
    let mut d = desk(Trigger::CtrlShift, Some(Trigger::CtrlShift));
    d.type_keys("lvpfh");
    together(&mut d, &[CTRL, SHIFT]);
    assert_eq!(d.text, "مرحبا");
}
