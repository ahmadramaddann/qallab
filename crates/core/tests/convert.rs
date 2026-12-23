mod common;

use common::{arabic101, shifted, stroke, us};
use qallap_core::convert::{Direction, convert_strokes, convert_text, direction};
use qallap_core::table::KeyOut;

#[test]
fn words_convert_both_ways() {
    for (en, ar) in [("lvpfh", "مرحبا"), ("hello", "اثممخ")] {
        assert_eq!(convert_text(en, &us(), &arabic101()), ar);
        assert_eq!(convert_text(ar, &arabic101(), &us()), en);
    }
}

/// The examples the "How to use" page gives.
#[test]
fn the_help_examples_are_true() {
    for (typed, meant) in [("sghl", "سلام"), ("hgsghl ugd;l", "السلام عليكم")] {
        assert_eq!(convert_text(typed, &us(), &arabic101()), meant);
    }
}

#[test]
fn lam_alef_is_one_key() {
    assert_eq!(convert_text("b", &us(), &arabic101()), "لا");
    assert_eq!(convert_text("لا", &arabic101(), &us()), "b");
}

/// From text alone, ل then ا cannot be told apart from the single لا key, so the
/// single key wins (b is far commoner than gh). Fixing the last word is exact,
/// because it works from the keys that were pressed.
#[test]
fn lam_then_alef_reads_back_as_the_single_key() {
    assert_eq!(convert_text("hgsghl", &us(), &arabic101()), "السلام");
    assert_eq!(convert_text("السلام", &arabic101(), &us()), "hgsbl");
}

#[test]
fn unknown_characters_stay() {
    assert_eq!(convert_text("a 1 🙂", &us(), &arabic101()), "ش 1 🙂");
}

#[test]
fn direction_follows_the_majority() {
    assert_eq!(
        direction("مرحبا abc", &us(), &arabic101()),
        Some(Direction::BToA)
    );
    assert_eq!(
        direction("hello", &us(), &arabic101()),
        Some(Direction::AToB)
    );
    assert_eq!(direction("123", &us(), &arabic101()), None);
}

#[test]
fn unshifted_key_is_preferred() {
    let mut table = us();
    table.set(shifted(0x2B), "-");
    assert_eq!(table.stroke_for("-x"), Some((stroke(0x0C), 1)));
}

#[test]
fn longest_output_wins() {
    let table = arabic101();
    assert_eq!(table.stroke_for("لأ"), Some((shifted(0x22), "لأ".len())));
    assert_eq!(table.stroke_for("ل"), Some((stroke(0x22), "ل".len())));
}

#[test]
fn dead_or_missing_keys_do_not_convert() {
    let mut table = us();
    table.set_dead(stroke(0x28));
    assert!(matches!(table.get(stroke(0x28)), KeyOut::Dead));
    assert!(matches!(table.get(stroke(0x01)), KeyOut::Nothing));
    assert_eq!(convert_strokes(&[stroke(0x1E), stroke(0x28)], &table), None);
    assert_eq!(convert_strokes(&[stroke(0x01)], &table), None);
    assert_eq!(
        convert_strokes(&[stroke(0x1E), stroke(0x39)], &table),
        Some("a ".into())
    );
}
