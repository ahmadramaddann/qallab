//! Cycling through recent copies with the paste keys.

mod common;

use common::{ALT, CTRL, Desk, ENTER, ESC, SHIFT, V};
use qallab_core::engine::{Action, Field, Hotkey, Options, PasteKeys};

/// An editor after these were copied, oldest first.
fn copied(items: &[&str]) -> Desk {
    let mut d = Desk::new();
    for item in items {
        d.copy(item);
    }
    d
}

/// One Ctrl+Alt+V, with everything released afterwards.
fn paste(d: &mut Desk) {
    d.hold(&[CTRL, ALT]);
    d.tap(V);
    d.release(&[CTRL, ALT]);
}

#[test]
fn cycles_back_and_stops() {
    let mut d = copied(&["A", "B", "C"]);
    d.type_keys("x ");
    d.hold(&[CTRL, ALT]);
    d.tap(V);
    assert_eq!(d.text, "x C");
    d.tap(V);
    assert_eq!(d.text, "x B");
    d.tap(V);
    assert_eq!(d.text, "x A");
    d.tap(V);
    assert_eq!(d.text, "x A"); // past the oldest
    d.release(&[CTRL, ALT]);
    d.hold(&[CTRL, ALT]);
    d.tap(V);
    assert_eq!(d.text, "x AC"); // a new sequence starts at the newest
}

#[test]
fn add_and_add_line() {
    let mut d = copied(&["A", "B", "C"]);
    d.hold(&[CTRL, ALT, SHIFT]);
    d.tap(V);
    d.tap(V);
    assert_eq!(d.text, "CB");
    d.tap(ENTER);
    assert_eq!(d.text, "CB\nA");
}

#[test]
fn esc_removes_the_whole_sequence() {
    let mut d = copied(&["A", "مرحبا"]);
    d.type_keys("x");
    d.hold(&[CTRL, ALT, SHIFT]);
    d.tap(V);
    d.tap(V);
    d.tap(ESC);
    assert_eq!(d.text, "x");
}

#[test]
fn esc_belongs_to_the_program_outside_a_sequence() {
    let mut d = copied(&["A"]);
    d.hold(&[CTRL, ALT]);
    d.tap(ESC);
    d.release(&[CTRL, ALT]);
    paste(&mut d);
    d.swallowed.clear();
    d.tap(ESC);
    assert_eq!((d.text.as_str(), d.swallowed.len()), ("A", 0));
}

#[test]
fn cycles_over_multiline_exactly() {
    let mut d = copied(&["a\r\nb", "c"]);
    d.type_keys("x");
    d.hold(&[CTRL, ALT]);
    d.tap(V);
    assert_eq!(d.text, "xc");
    d.tap(V);
    assert_eq!(d.text, "xa\nb");
    d.tap(ESC);
    assert_eq!(d.text, "x");
}

#[test]
fn mixed_cycle_after_add() {
    let mut d = copied(&["A", "B", "C"]);
    d.hold(&[CTRL, ALT, SHIFT]);
    d.tap(V);
    d.tap(V);
    assert_eq!(d.text, "CB");
    d.up(SHIFT);
    d.tap(V);
    assert_eq!(d.text, "CA");
}

/// The new line was asked for, so swapping the item leaves it there.
#[test]
fn cycling_after_add_line_keeps_the_new_line() {
    let mut d = copied(&["A", "B", "C"]);
    d.hold(&[CTRL, ALT, SHIFT]);
    d.tap(V);
    d.tap(ENTER);
    assert_eq!(d.text, "C\nB");
    d.up(SHIFT);
    d.tap(V);
    assert_eq!(d.text, "C\nA");
    d.tap(ESC);
    assert_eq!(d.text, "", "Esc still takes the line break");
}

#[test]
fn altgr_v_is_typing() {
    let mut d = copied(&["A"]);
    d.hold(&[0x21D, 0x138]);
    d.tap(V);
    assert!(d.actions.is_empty());
    assert!(d.swallowed.is_empty());
}

#[test]
fn off_and_paused_let_key_through() {
    let mut off = Desk::with(Options {
        clips_max: 0,
        ..Options::default()
    });
    off.copy("A");
    paste(&mut off);
    assert_eq!((off.text.as_str(), off.swallowed.len()), ("", 0));

    let mut paused = copied(&["A"]);
    paused.engine.toggle_pause();
    paste(&mut paused);
    assert_eq!((paused.text.as_str(), paused.swallowed.len()), ("", 0));
}

#[test]
fn password_field_does_nothing() {
    for field in [Field::Password, Field::Ignored, Field::Pending] {
        let mut d = copied(&["A"]);
        d.focus(field);
        paste(&mut d);
        assert_eq!((d.text.as_str(), d.swallowed.len()), ("", 0), "{field:?}");
    }
}

#[test]
fn copy_in_password_field_is_not_recorded() {
    for field in [Field::Password, Field::Ignored] {
        let mut d = copied(&["A"]);
        d.focus(field);
        d.copy("secret");
        d.focus(Field::Normal);
        paste(&mut d);
        assert_eq!(d.text, "A", "{field:?}");
    }
}

#[test]
fn copy_while_paused_is_not_recorded() {
    let mut d = copied(&["A"]);
    d.engine.toggle_pause();
    d.copy("B");
    d.engine.toggle_pause();
    paste(&mut d);
    assert_eq!(d.text, "A");
}

#[test]
fn history_survives_pause_and_a_lock() {
    let mut d = copied(&["A"]);
    d.engine.toggle_pause();
    d.engine.toggle_pause();
    d.engine.release_all();
    paste(&mut d);
    assert_eq!(d.text, "A");
}

#[test]
fn clearing_empties_the_history_and_ends_the_sequence() {
    let mut d = copied(&["A", "B"]);
    d.hold(&[CTRL, ALT]);
    d.tap(V);
    d.engine.clear_clips();
    d.swallowed.clear();
    d.tap(ESC);
    assert!(d.swallowed.is_empty(), "no sequence left to undo");
    d.tap(V);
    assert_eq!(d.text, "B");
}

#[test]
fn turning_the_history_off_empties_it() {
    let mut d = copied(&["A"]);
    d.engine.set_options(Options {
        clips_max: 0,
        ..Options::default()
    });
    d.engine.set_options(Options::default());
    paste(&mut d);
    assert_eq!(d.text, "");
}

#[test]
fn terminal_skips_multiline() {
    let mut d = copied(&["ls", "a\nb", "pwd"]);
    d.focus(Field::Terminal);
    d.hold(&[CTRL, ALT]);
    d.tap(V);
    d.tap(V);
    assert_eq!(d.text, "ls");
    d.tap(ENTER);
    assert_eq!(d.text, "ls", "Enter is not a paste key here");
}

#[test]
fn add_line_does_nothing_in_a_terminal() {
    let mut d = copied(&["pwd"]);
    d.focus(Field::Terminal);
    d.hold(&[CTRL, ALT, SHIFT]);
    d.tap(ENTER);
    assert_eq!((d.text.as_str(), d.actions.len()), ("", 0));
    assert!(!d.swallowed.is_empty());
}

/// A line break or a tab typed into a cell leaves the cell.
#[test]
fn a_spreadsheet_records_copies_and_skips_what_leaves_a_cell() {
    let mut d = Desk::new();
    d.focus(Field::Spreadsheet);
    for item in ["one", "a\nb", "c\td", "two"] {
        d.copy(item);
    }
    d.hold(&[CTRL, ALT]);
    d.tap(V);
    assert_eq!(d.text, "two");
    d.tap(V);
    assert_eq!(d.text, "one");
    d.release(&[CTRL, ALT]);
    d.hold(&[CTRL, ALT, SHIFT]);
    d.tap(ENTER);
    assert_eq!(d.text, "one");
}

/// Programs remove an emoji sequence with one Backspace, and a tab may have
/// moved to another box, so counting characters would erase the wrong amount.
#[test]
fn what_cannot_be_counted_is_never_erased() {
    for tricky in ["\u{1F44D}\u{1F3FD}", "\u{2764}\u{FE0F}", "a\tb"] {
        let mut d = copied(&["oldest", "old", tricky]);
        d.hold(&[CTRL, ALT]);
        d.tap(V);
        assert_eq!(d.text, tricky);
        d.tap(V);
        assert_eq!(d.text, tricky, "it cannot be taken back");
        d.hold(&[SHIFT]);
        d.tap(V);
        d.release(&[SHIFT]);
        assert_eq!(d.text, format!("{tricky}old"));
        d.tap(V);
        assert_eq!(d.text, format!("{tricky}oldest"));
        d.tap(ESC);
        assert_eq!(d.text, tricky, "Esc stops at it");
    }
}

#[test]
fn copy_ends_sequence() {
    let mut d = copied(&["A", "B"]);
    d.hold(&[CTRL, ALT]);
    d.tap(V);
    assert_eq!(d.text, "B");
    d.copy("D");
    d.tap(V);
    assert_eq!(d.text, "BD");
}

#[test]
fn held_v_repeats_do_nothing() {
    let mut d = copied(&["A", "B", "C"]);
    d.hold(&[CTRL, ALT]);
    d.down(V);
    d.down(V);
    d.down(V);
    d.up(V);
    assert_eq!(d.text, "C");
    assert_eq!(d.swallowed, [V, V, V, V]);
}

/// The program never saw V go down, so its repeats are not typing either.
#[test]
fn letting_go_of_ctrl_and_alt_before_v_adds_nothing() {
    let mut d = copied(&["hello"]);
    d.hold(&[CTRL, ALT]);
    d.down(V);
    d.release(&[CTRL, ALT]);
    d.down(V);
    d.up(V);
    d.assert_no_fix();
    assert_eq!(d.text, "hello");
}

/// Taking away the release would leave the key stuck in the program.
#[test]
fn a_v_the_program_already_has_is_still_released_to_it() {
    let mut d = copied(&["A"]);
    d.down(V);
    d.hold(&[CTRL, ALT]);
    d.down(V);
    d.swallowed.clear();
    d.up(V);
    assert!(d.swallowed.is_empty());
}

#[test]
fn release_alt_ends_sequence() {
    let mut d = copied(&["A", "B"]);
    d.hold(&[CTRL, ALT]);
    d.tap(V);
    d.up(ALT);
    d.down(ALT);
    d.tap(V);
    assert_eq!(d.text, "BB");
}

#[test]
fn a_click_a_focus_change_or_another_key_ends_the_sequence() {
    let endings: [fn(&mut Desk); 4] = [
        |d| d.click(),
        |d| d.focus(Field::Normal),
        |d| d.tap(0x1E),
        |d| d.tap(0x15B),
    ];
    for end in endings {
        let mut d = copied(&["A", "B"]);
        d.hold(&[CTRL, ALT]);
        d.tap(V);
        end(&mut d);
        d.tap(V);
        assert_eq!(d.text, "BB");
    }
}

#[test]
fn empty_history_is_consumed_and_silent() {
    let mut d = Desk::new();
    paste(&mut d);
    assert!(d.actions.is_empty());
    assert_eq!(d.swallowed, [V, V]);
}

#[test]
fn paste_key_forgets_word() {
    let mut d = copied(&["A"]);
    d.type_keys("lvpfh");
    paste(&mut d);
    d.assert_no_fix();
    assert_eq!(d.text, "lvpfhA");
}

#[test]
fn a_changed_paste_key_works() {
    let ctrl_alt_b = Hotkey {
        ctrl: true,
        shift: false,
        alt: true,
        scan: 0x30,
    };
    let mut d = Desk::with(Options {
        paste: PasteKeys {
            cycle: ctrl_alt_b,
            ..PasteKeys::default()
        },
        ..Options::default()
    });
    d.copy("A");
    paste(&mut d);
    assert_eq!((d.text.as_str(), d.swallowed.len()), ("", 0));
    d.hold(&[CTRL, ALT]);
    d.tap(0x30);
    assert_eq!(d.text, "A");
}

#[test]
fn debug_hides_history() {
    let mut d = copied(&["secret-phrase"]);
    paste(&mut d);
    d.focus(Field::Pending);
    d.copy("secret-waiting");
    let shown = format!("{:?} {:?}", d.engine, d.actions);
    assert!(!shown.contains("secret"), "{shown}");
}

#[test]
fn the_paste_keys_answer_with_a_paste() {
    let mut d = copied(&["A"]);
    d.hold(&[CTRL, ALT]);
    d.tap(V);
    d.tap(ESC);
    assert!(
        matches!(d.actions[..], [Action::Paste(_), Action::Paste(_)]),
        "{:?}",
        d.actions
    );
}

/// A copy made from a button or menu can arrive before the click that made it
/// has been looked at.
#[test]
fn a_copy_waits_for_the_field() {
    for (field, expected) in [
        (Field::Normal, "B"),
        (Field::Terminal, "B"),
        (Field::Spreadsheet, "B"),
        (Field::Password, "A"),
        (Field::Ignored, "A"),
    ] {
        let mut d = copied(&["A"]);
        d.focus(Field::Pending);
        d.copy("B");
        d.click(); // a closing menu, for one
        d.focus(Field::Pending);
        d.focus(field);
        d.focus(Field::Normal);
        paste(&mut d);
        assert_eq!(d.text, expected, "{field:?}");
    }
}

#[test]
fn only_the_newest_waiting_copy_is_kept() {
    let mut d = Desk::new();
    d.focus(Field::Pending);
    d.copy("first");
    d.copy("second");
    d.focus(Field::Normal);
    d.hold(&[CTRL, ALT]);
    d.tap(V);
    d.tap(V);
    assert_eq!(d.text, "second");
}

#[test]
fn a_dropped_waiting_copy_is_not_recorded() {
    let drops: [fn(&mut Desk); 3] = [
        |d| d.engine.drop_waiting_copy(),
        |d| {
            d.engine.toggle_pause();
            d.engine.toggle_pause();
        },
        |d| d.engine.clear_clips(),
    ];
    for drop_it in drops {
        let mut d = Desk::new();
        d.focus(Field::Pending);
        d.copy("A");
        drop_it(&mut d);
        d.focus(Field::Normal);
        paste(&mut d);
        assert_eq!(d.text, "");
    }
}

/// Otherwise Esc after many adds could hold the keyboard for minutes.
#[test]
fn a_sequence_holds_at_most_10_000_characters() {
    let (first, second) = ("a".repeat(5_000), "b".repeat(4_999));
    let mut d = copied(&["dd", "c", &second, &first]);
    d.hold(&[CTRL, ALT, SHIFT]);
    d.tap(V);
    d.tap(V);
    d.tap(V);
    assert_eq!(d.text.len(), 10_000, "exactly the limit is allowed");
    d.swallowed.clear();
    d.tap(V);
    assert_eq!(d.text.len(), 10_000);
    assert_eq!(d.swallowed, [V, V]);
    d.tap(ESC);
    assert_eq!(d.text, "");
}

/// What Esc cannot take back still counts towards the limit.
#[test]
fn text_that_cannot_be_erased_counts_towards_the_limit() {
    let (first, second) = ("a".repeat(5_000), "b".repeat(5_000));
    let mut d = copied(&[&first, &second, "\u{1F44D}"]);
    d.hold(&[CTRL, ALT, SHIFT]);
    d.tap(V);
    d.tap(V);
    d.tap(V);
    assert_eq!(d.text.chars().count(), 5_001);
}
