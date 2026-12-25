mod common;

use common::{AR, Desk, US, layouts, now};
use qallap_core::engine::{Action, Engine, Field, LayoutId, Options, Replacement};
use qallap_core::gesture::Trigger;
use qallap_core::shortcuts::parse_shortcuts;

const ENTER: u16 = 0x1C;
const TAB: u16 = 0x0F;
const LEFT_ARROW: u16 = 0x14B;
const BACKSPACE: u16 = 0x0E;
const CTRL: u16 = 0x1D;
const SHIFT: u16 = 0x2A;
const WIN: u16 = 0x15B;
const ALTGR_CTRL: u16 = 0x21D;
const ALTGR: u16 = 0x138;
const E: u16 = 0x12;
const V: u16 = 0x2F;
const F12: u16 = 0x58;

fn typed(keys: &str) -> Desk {
    let mut d = Desk::new();
    d.type_keys(keys);
    d
}

#[test]
fn fixes_and_reverses() {
    let mut d = typed("lvpfh");
    d.double_shift();
    assert_eq!((d.text.as_str(), d.layout), ("مرحبا", AR));
    d.double_shift();
    assert_eq!((d.text.as_str(), d.layout), ("lvpfh", US));
}

#[test]
fn lam_alef_erases_exactly() {
    let mut d = typed("ok ");
    d.set_layout(AR);
    d.type_keys("b");
    assert_eq!(d.text, "ok لا");
    d.double_shift();
    assert_eq!(d.text, "ok b");
}

#[test]
fn only_the_last_word_and_its_spaces_are_fixed() {
    let mut d = typed("hello lvpfh  ");
    d.double_shift();
    assert_eq!(d.text, "hello مرحبا  ");
}

#[test]
fn backspace_is_followed() {
    let mut d = typed("lvpfhh");
    d.press(BACKSPACE);
    d.double_shift();
    assert_eq!(d.text, "مرحبا");
}

#[test]
fn altgr_is_not_a_hotkey() {
    let mut d = typed("hg");
    d.chord(&[ALTGR_CTRL, ALTGR], E);
    d.double_shift();
    assert_eq!(d.text, "ال€");
}

#[test]
fn click_forgets() {
    let mut d = typed("hello");
    d.click();
    d.assert_no_fix();
}

#[test]
fn ctrl_v_forgets() {
    let mut d = typed("hello");
    d.chord(&[CTRL], V);
    d.assert_no_fix();
}

#[test]
fn windows_v_forgets() {
    let mut d = typed("hello");
    d.chord(&[WIN], V);
    d.assert_no_fix();
}

#[test]
fn enter_tab_arrow_forget() {
    for code in [ENTER, TAB, LEFT_ARROW] {
        let mut d = typed("hello");
        d.press(code);
        d.assert_no_fix();
    }
}

#[test]
fn idle_forgets() {
    let mut d = typed("hello");
    d.wait(30_001);
    d.assert_no_fix();
}

#[test]
fn password_does_nothing() {
    let mut d = Desk::new();
    d.focus(Field::Password);
    d.type_keys("hello");
    d.assert_no_fix();
    d.focus(Field::Normal);
    d.assert_no_fix();
}

#[test]
fn ignored_program_does_nothing() {
    let mut d = Desk::new();
    d.focus(Field::Ignored);
    d.type_keys("hello");
    d.assert_no_fix();
}

#[test]
fn keys_before_password_answer_are_discarded() {
    let mut d = Desk::new();
    d.focus(Field::Pending);
    d.type_keys("hello");
    d.assert_no_fix();
    d.focus(Field::Password);
    d.focus(Field::Normal);
    d.assert_no_fix();
}

#[test]
fn keys_before_a_normal_answer_are_kept() {
    let mut d = Desk::new();
    d.focus(Field::Pending);
    d.type_keys("hello");
    d.focus(Field::Normal);
    d.double_shift();
    assert_eq!(d.text, "اثممخ");
}

#[test]
fn paused_does_nothing() {
    let mut d = Desk::new();
    d.chord(&[CTRL, SHIFT], F12);
    assert_eq!(d.actions, [Action::Paused(true)]);
    assert!(d.engine.is_paused());
    d.type_keys("hello");
    d.assert_no_fix();
    d.chord(&[CTRL, SHIFT], F12);
    assert_eq!(d.actions.last(), Some(&Action::Paused(false)));
    d.type_keys(" hello");
    d.double_shift();
    assert_eq!(d.text, "hello اثممخ");
}

#[test]
fn a_held_pause_hotkey_toggles_once() {
    let mut d = Desk::new();
    d.down(CTRL);
    d.down(SHIFT);
    d.down(F12);
    d.down(F12);
    d.down(F12);
    assert_eq!(d.actions, [Action::Paused(true)]);
}

#[test]
fn digits_only_does_not_switch_layout() {
    let mut d = typed("123");
    d.double_shift();
    assert_eq!((d.text.as_str(), d.layout), ("123", US));
    assert!(d.actions.is_empty());
}

#[test]
fn no_layout_pair_does_nothing() {
    let mut d = Desk::new();
    d.engine.set_layouts(None);
    d.type_keys("hello");
    d.assert_no_fix();
}

#[test]
fn a_layout_outside_the_pair_does_nothing() {
    let mut d = Desk::new();
    d.engine.set_layout(LayoutId(0x040C));
    let key = |down| qallap_core::keys::KeyInput {
        scan: E,
        down,
        ..Default::default()
    };
    assert_eq!(d.engine.key(key(true)), None);
    assert_eq!(d.engine.key(key(false)), None);
    for down in [true, false, true, false] {
        let shift = qallap_core::keys::KeyInput {
            scan: SHIFT,
            down,
            ..Default::default()
        };
        assert_eq!(d.engine.key(shift), None);
    }
}

#[test]
fn a_dead_key_forgets_the_whole_word() {
    let mut d = Desk::new();
    let mut tables = layouts();
    tables.a.1.set_dead(common::stroke(0x28));
    d.engine.set_layouts(Some(tables));
    d.type_keys("he'llo");
    assert!(d.actions.is_empty());
    d.double_shift();
    assert!(d.actions.is_empty());
}

#[test]
fn a_single_key_trigger_does_not_forget_the_word() {
    let mut d = Desk::with(Options {
        trigger: Trigger::Key(0x46),
        ..Options::default()
    });
    d.type_keys("lvpfh");
    d.press(0x46);
    assert_eq!(d.text, "مرحبا");
}

#[test]
fn release_all_unsticks_modifiers_after_a_lock() {
    let mut d = Desk::new();
    d.engine.key(qallap_core::keys::KeyInput {
        scan: 0x5B,
        extended: true,
        down: true,
        ..Default::default()
    });
    d.engine.release_all();
    d.type_keys("lvpfh");
    d.double_shift();
    assert_eq!(d.text, "مرحبا");
}

#[test]
fn debug_hides_replacement_text() {
    let replacement = Replacement {
        erase: 6,
        text: "secret".into(),
        was: "secret".into(),
        layout: Some(AR),
    };
    let shown = format!("{:?}", Action::Replace(replacement));
    assert!(!shown.contains("secret"), "{shown}");
}

/// A lone Alt opens the menu bar and a lone Windows key opens Start, so what
/// was typed before is no longer where a fix would land.
#[test]
fn a_lone_alt_or_windows_press_forgets() {
    for code in [0x38, 0x138, WIN] {
        let mut d = typed("hello");
        d.press(code);
        d.assert_no_fix();
    }
}

#[test]
fn new_options_apply_at_once_and_forget_the_word() {
    let mut d = typed("lvpfh");
    d.engine.set_options(Options {
        trigger: Trigger::Key(0x46),
        ..Options::default()
    });
    d.press(0x46);
    assert_eq!(d.text, "lvpfh", "the word typed before is forgotten");
    d.type_keys(" lvpfh");
    d.assert_no_fix();
    d.press(0x46);
    assert_eq!(d.text, "lvpfh مرحبا");
}

/// Where the text on screen can be read, it is compared with this first.
#[test]
fn a_fix_names_the_text_it_replaces() {
    let mut engine = Engine::new(Options::default(), Some(layouts()));
    engine.set_layout(US);
    let mut time_ms = 0;
    let mut was = Vec::new();
    for scan in [0x26, 0x2F, 0x19, 0x21, 0x23, 0x2A, 0x2A, 0x2A, 0x2A] {
        for down in [true, false] {
            time_ms += 10;
            let key = qallap_core::keys::KeyInput {
                scan,
                down,
                time_ms,
                ..Default::default()
            };
            if let Some(Action::Replace(replacement)) = engine.key(key) {
                was.push(replacement.was);
            }
        }
    }
    assert_eq!(was, ["lvpfh", "مرحبا"]);
}

/// Types `=d`, Space and a double Shift, and gives back the replacements.
fn expand_and_undo() -> [Replacement; 2] {
    let mut engine = Engine::new(Options::default(), Some(layouts()));
    engine.set_layout(US);
    let mut time_ms = 0;
    let mut made = Vec::new();
    for scan in [0x0D, 0x20, 0x39, 0x2A, 0x2A] {
        for down in [true, false] {
            time_ms += 10;
            let key = qallap_core::keys::KeyInput {
                scan,
                down,
                time_ms,
                ..Default::default()
            };
            let action = match engine.key(key) {
                Some(Action::Lookup(query)) => {
                    let list = parse_shortcuts("d = {date}");
                    engine.expand(query, &list, now())
                }
                other => other,
            };
            if let Some(Action::Replace(replacement)) = action {
                made.push(replacement);
            }
        }
    }
    made.try_into().expect("an expansion and its undo")
}

#[test]
fn an_expansion_says_what_it_replaces() {
    let [expansion, _] = expand_and_undo();
    assert_eq!((expansion.was.as_str(), expansion.erase), ("=d ", 3));
}

#[test]
fn an_undo_says_what_it_replaces() {
    let [expansion, undo] = expand_and_undo();
    assert_eq!(undo.was, expansion.text);
    assert_eq!(undo.text, "=d ");
}
