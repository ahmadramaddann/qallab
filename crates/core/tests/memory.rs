mod common;

use common::stroke;
use qallap_core::memory::Word;

fn word(typed: &[&str]) -> Word {
    let mut word = Word::default();
    for (i, text) in typed.iter().enumerate() {
        let scan = if *text == " " {
            0x39
        } else {
            0x10 + i as u16 % 10
        };
        word.push(stroke(scan), text);
    }
    word
}

#[test]
fn new_word_after_space() {
    assert_eq!(word(&["a", "b", " ", "c"]).typed(), "c");
}

#[test]
fn trailing_spaces_are_kept() {
    let word = word(&["a", "b", " ", " "]);
    assert_eq!(word.typed(), "ab  ");
    assert_eq!(word.strokes().len(), 4);
}

#[test]
fn lam_alef_counts_two() {
    let word = word(&["لا"]);
    assert_eq!(word.char_count(), 2);
    assert_eq!(word.strokes().len(), 1);
}

#[test]
fn backspace_splitting_lam_alef_forgets() {
    let mut word = word(&["a", "لا"]);
    word.backspace();
    assert!(word.is_empty());
}

#[test]
fn backspace_removes_one() {
    let mut word = word(&["a", "b"]);
    word.backspace();
    assert_eq!(word.typed(), "a");
    word.backspace();
    word.backspace();
    assert!(word.is_empty());
}

#[test]
fn too_long_is_forgotten() {
    let mut word = word(&["a"; 101]);
    assert!(word.is_empty());
    word.push(stroke(0x10), "q");
    assert!(
        word.is_empty(),
        "the rest of a forgotten word is not remembered"
    );
}

#[test]
fn hundred_strokes_are_still_remembered() {
    assert_eq!(word(&["a"; 100]).char_count(), 100);
}

#[test]
fn spoiled_word_stays_forgotten_until_a_space() {
    let mut word = word(&["a"]);
    word.spoil();
    word.push(stroke(0x11), "b");
    assert!(word.is_empty());
    word.push(stroke(0x39), " ");
    word.push(stroke(0x12), "c");
    assert_eq!(word.typed(), "c");
}

#[test]
fn clear_ends_a_spoiled_word() {
    let mut word = word(&["a"]);
    word.spoil();
    word.clear();
    word.push(stroke(0x11), "b");
    assert_eq!(word.typed(), "b");
}

#[test]
fn debug_hides_text() {
    let shown = format!("{:?}", word(&["s", "e", "c", "r", "e", "t"]));
    assert_eq!(shown, "Word { strokes: 6 }");
}
