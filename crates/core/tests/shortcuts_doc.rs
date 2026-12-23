mod common;

use common::layouts;
use qallap_core::shortcuts_doc::{Refusal, ShortcutsDoc};

const FILE: &str =
    "\u{feff}# mine\r\n\r\nnot a shortcut\r\nسلام = السلام عليكم\r\nd, date = {date}\r\n";

#[test]
fn reading_and_writing_changes_nothing() {
    assert_eq!(ShortcutsDoc::parse(FILE).to_text(), FILE);
}

#[test]
fn an_edit_touches_only_its_line() {
    let mut doc = ShortcutsDoc::parse(FILE);
    let line = doc.entries()[0].line;
    doc.change(line, "سلام", "وعليكم السلام", None).unwrap();
    assert_eq!(doc.to_text(), FILE.replace("السلام عليكم", "وعليكم السلام"));
    doc.remove(line).unwrap();
    assert_eq!(doc.to_text(), FILE.replace("سلام = السلام عليكم\r\n", ""));
}

#[test]
fn a_new_shortcut_goes_at_the_end() {
    let mut doc = ShortcutsDoc::parse("# x");
    doc.add("ج", "جزاك الله خيرًا", None).unwrap();
    assert_eq!(doc.to_text(), "# x\nج = جزاك الله خيرًا\n");
}

#[test]
fn what_could_never_expand_is_refused() {
    let mut doc = ShortcutsDoc::parse(FILE);
    let l = layouts();
    let l = Some(&l);
    assert_eq!(doc.add(" ", "x", l), Err(Refusal::EmptyName));
    for bad in ["a b", "a=b", "#a"] {
        assert_eq!(doc.add(bad, "x", l), Err(Refusal::BadName(bad.into())));
    }
    assert_eq!(doc.add("n", "  ", l), Err(Refusal::EmptyText));
    assert_eq!(doc.add("n", "a\nb", l), Err(Refusal::LineBreak));
    assert_eq!(doc.add("n", &"a".repeat(1001), l), Err(Refusal::TooLong));
    assert_eq!(
        doc.add("date", "x", None),
        Err(Refusal::Taken("date".into()))
    );
    // The same keys as `d`, in the other layout and with Shift.
    assert_eq!(doc.add("ي", "x", l), Err(Refusal::Taken("ي".into())));
    assert_eq!(doc.add("D", "x", l), Err(Refusal::Taken("D".into())));
    assert_eq!(doc.to_text(), FILE);
}

#[test]
fn a_shortcut_may_keep_its_own_name() {
    let mut doc = ShortcutsDoc::parse(FILE);
    let line = doc.entries()[1].line;
    assert_eq!(
        doc.change(line, "d، date", "{date}.", Some(&layouts())),
        Ok(())
    );
    assert_eq!(doc.entries()[1].names, ["d", "date"]);
}

#[test]
fn only_a_shortcut_line_can_be_changed() {
    let mut doc = ShortcutsDoc::parse(FILE);
    assert_eq!(doc.remove(0), Err(Refusal::NoSuchLine));
    assert_eq!(doc.change(99, "a", "b", None), Err(Refusal::NoSuchLine));
    assert_eq!(doc.to_text(), FILE);
}
