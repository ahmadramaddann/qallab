mod common;

use common::{AR, Desk, US, now};
use qallap_core::engine::{Action, Field};
use qallap_core::shortcuts::parse_shortcuts;

const BACKSPACE: u16 = 0x0E;

fn desk(file: &str) -> Desk {
    let mut d = Desk::new();
    d.shortcuts = parse_shortcuts(file);
    d
}

fn lookups(d: &Desk) -> usize {
    d.actions
        .iter()
        .filter(|a| matches!(a, Action::Lookup(_)))
        .count()
}

#[test]
fn notepad_bom_and_crlf() {
    let list = parse_shortcuts("\u{feff}eml = a@b.c\r\n# note\r\nd, date = {date}\r\n");
    assert_eq!(list.len(), 2);
    assert_eq!(
        (list[0].names[0].as_str(), list[0].text.as_str()),
        ("eml", "a@b.c")
    );
    assert_eq!(list[1].names, ["d", "date"]);
}

#[test]
fn text_may_contain_equals_and_broken_lines_are_skipped() {
    let list = parse_shortcuts("sum = a = b\n\nno equals\n = no name\nempty =\n");
    assert_eq!(list.len(), 1);
    assert_eq!(list[0].text, "a = b");
}

#[test]
fn arabic_comma_separates_names() {
    let list = parse_shortcuts("سلام، جزاك = x");
    assert_eq!(list[0].names, ["سلام", "جزاك"]);
}

#[test]
fn expands_in_either_layout_and_restores() {
    for layout in [US, AR] {
        let mut d = desk("eml = me@example.com\n");
        d.set_layout(layout);
        d.type_keys("=eml ");
        assert_eq!(d.text, "me@example.com ");
        assert_eq!(d.layout, layout);
    }
}

#[test]
fn second_name_and_earlier_text_work() {
    let mut d = desk("eml, mail = x@y.z\n");
    d.type_keys("to =mail ");
    assert_eq!(d.text, "to x@y.z ");
}

#[test]
fn shift_is_ignored_in_the_name() {
    let mut d = desk("eml = x@y.z\n");
    d.type_keys("=EML ");
    assert_eq!(d.text, "x@y.z ");
}

#[test]
fn restore_puts_back_what_was_typed() {
    let mut d = desk("eml = me@example.com\n");
    d.type_keys("=eml ");
    d.double_shift();
    assert_eq!(d.text, "=eml ");
}

#[test]
fn click_cancels_restore() {
    let mut d = desk("eml = me@example.com\n");
    d.type_keys("=eml ");
    d.click();
    d.assert_no_fix();
}

#[test]
fn any_typing_cancels_restore() {
    for key in ["a", " "] {
        let mut d = desk("eml = me@example.com\n");
        d.type_keys("=eml ");
        d.type_keys(key);
        d.double_shift();
        assert!(d.text.starts_with("me@example.com "), "{}", d.text);
    }
    let mut d = desk("eml = me@example.com\n");
    d.type_keys("=eml ");
    d.press(BACKSPACE);
    d.assert_no_fix();
}

#[test]
fn a_space_after_an_expansion_fixes_nothing() {
    let mut d = desk("eml = me@example.com\n");
    d.type_keys("=eml  ");
    d.assert_no_fix();
}

#[test]
fn arabic_name_matches_same_keys() {
    let mut d = desk("اثم = x\n");
    d.type_keys("=hel ");
    assert_eq!(d.text, "x ");
}

#[test]
fn date_and_time() {
    let mut d = desk("d = {date}\nt = {time} {time}\n");
    d.type_keys("=d ");
    assert_eq!(d.text, "05/03/2026 ");
    d.type_keys("=t ");
    assert_eq!(d.text, "05/03/2026 07:09 07:09 ");
}

#[test]
fn long_text_is_ignored() {
    let mut d = desk(&format!("a = {}\n", "x".repeat(1001)));
    d.type_keys("=a ");
    assert_eq!(d.text, "=a ");
    let mut d = desk(&format!("a = {}\n", "x".repeat(1000)));
    d.type_keys("=a ");
    assert_eq!(d.text.len(), 1001);
}

#[test]
fn unknown_name_changes_nothing() {
    let mut d = desk("eml = x\n");
    d.type_keys("=xyz ");
    assert_eq!(d.text, "=xyz ");
    // The word can still be fixed like any other.
    d.double_shift();
    assert_eq!(d.layout, AR);
    assert_eq!(d.text.chars().count(), 5);
}

#[test]
fn no_equals_no_lookup() {
    let mut d = desk("eml = x\n");
    d.type_keys("eml a=eml = +eml ");
    assert_eq!(lookups(&d), 0);
}

#[test]
fn no_lookup_in_a_password_field_or_when_paused() {
    let mut d = desk("eml = x\n");
    d.focus(Field::Password);
    d.type_keys("=eml ");
    d.focus(Field::Pending);
    d.type_keys("=eml ");
    d.focus(Field::Normal);
    d.engine.toggle_pause();
    d.type_keys("=eml ");
    assert_eq!(lookups(&d), 0);
}

#[test]
fn a_late_answer_after_a_click_is_ignored() {
    let mut d = desk("eml = x\n");
    let query = capture_query(&mut d);
    d.click();
    assert_eq!(d.engine.expand(query, &d.shortcuts, now()), None);
}

#[test]
fn a_late_answer_after_more_typing_is_ignored() {
    let mut d = desk("eml = x\n");
    let query = capture_query(&mut d);
    d.type_keys("a");
    assert_eq!(d.engine.expand(query, &d.shortcuts, now()), None);
}

/// Types `=eml ` with no shortcuts loaded and returns the question asked.
fn capture_query(d: &mut Desk) -> qallap_core::engine::Query {
    let list = std::mem::take(&mut d.shortcuts);
    d.type_keys("=eml ");
    d.shortcuts = list;
    match d.actions.pop() {
        Some(Action::Lookup(query)) => query,
        other => panic!("expected a lookup, got {other:?}"),
    }
}

/// One Backspace removes a whole emoji sequence, so counting characters would
/// erase too much: such text is not restored.
#[test]
fn emoji_sequences_are_not_restored() {
    let mut d = desk("fam = \u{1F468}\u{200D}\u{1F469}\n");
    d.type_keys("=fam ");
    d.assert_no_fix();
}

#[test]
fn queries_do_not_show_text() {
    let mut d = desk("");
    let shown = format!("{:?}", capture_query(&mut d));
    assert!(!shown.contains("eml") && !shown.contains("scan"), "{shown}");
}

#[test]
fn the_published_suggestions_all_parse() {
    let path = concat!(env!("CARGO_MANIFEST_DIR"), "/../../suggestions/common.txt");
    let list = parse_shortcuts(&std::fs::read_to_string(path).expect("suggestions/common.txt"));
    let names: Vec<&str> = list.iter().map(|s| s.names[0].as_str()).collect();
    assert_eq!(names, ["سلام", "جزاك", "بسم", "d", "t", "@g", "@h"]);
}

/// لا in a name can be typed with its own key, or as ل then ا.
#[test]
fn an_arabic_name_matches_however_lam_alef_was_typed() {
    for layout in [US, AR] {
        for keys in ["=sghl ", "=sbl "] {
            let mut d = desk("سلام = x\n");
            d.set_layout(layout);
            d.type_keys(keys);
            assert_eq!(d.text, "x ", "{keys} {layout:?}");
        }
    }
}

#[test]
fn an_at_name_completes_an_address_in_either_layout() {
    for layout in [US, AR] {
        let mut d = desk("@g = @gmail.com\n");
        d.set_layout(layout);
        d.type_keys("ali=@g ");
        assert!(d.text.ends_with("@gmail.com "), "{}", d.text);
        assert!(!d.text.contains('='), "{}", d.text);
    }
}

#[test]
fn an_attached_at_name_restores_only_what_it_replaced() {
    let mut d = desk("@g = @gmail.com\n");
    d.type_keys("ali=@g ");
    assert_eq!(d.text, "ali@gmail.com ");
    d.double_shift();
    assert_eq!(d.text, "ali=@g ");
}

#[test]
fn an_at_name_also_works_on_its_own() {
    let mut d = desk("@h = @hotmail.com\n");
    d.type_keys("=@h ");
    assert_eq!(d.text, "@hotmail.com ");
}

#[test]
fn other_names_stay_a_word_of_their_own() {
    let mut d = desk("eml = x@y.z\n");
    d.type_keys("ali=eml ");
    assert_eq!(d.text, "ali=eml ");
}
