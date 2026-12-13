use qallab_core::clips::Clips;

fn with(items: &[&str]) -> Clips {
    let mut clips = Clips::new(20);
    for item in items {
        clips.add(item);
    }
    clips
}

#[test]
fn newest_first() {
    let clips = with(&["a", "b"]);
    assert_eq!(clips.get(0), Some("b"));
    assert_eq!(clips.get(1), Some("a"));
    assert_eq!(clips.get(2), None);
}

#[test]
fn repeat_moves_to_top() {
    let clips = with(&["a", "b", "a"]);
    assert_eq!(clips.len(), 2);
    assert_eq!(clips.get(0), Some("a"));
}

#[test]
fn drops_oldest_past_max() {
    let mut clips = Clips::new(20);
    for i in 0..21 {
        assert!(clips.add(&i.to_string()));
    }
    assert_eq!(clips.len(), 20);
    assert_eq!(clips.get(0), Some("20"));
    assert_eq!(clips.get(19), Some("1"));
}

#[test]
fn too_long_is_ignored() {
    let mut clips = Clips::new(20);
    assert!(!clips.add(&"x".repeat(5_001)));
    assert!(clips.is_empty());
    assert!(clips.add(&"x".repeat(5_000)));
}

#[test]
fn arabic_counts_scalars() {
    let mut clips = Clips::new(20);
    assert!(clips.add(&"لا".repeat(2_500)));
}

#[test]
fn empty_is_ignored() {
    let mut clips = Clips::new(20);
    assert!(!clips.add(""));
    assert!(clips.is_empty());
}

#[test]
fn zero_means_off() {
    let mut clips = Clips::new(0);
    assert!(!clips.add("a"));
    assert!(clips.is_empty());
}

#[test]
fn max_is_capped() {
    let mut clips = Clips::new(1_000);
    for i in 0..150 {
        clips.add(&i.to_string());
    }
    assert_eq!(clips.len(), Clips::MAX_ITEMS);
}

#[test]
fn crlf_becomes_one_char() {
    let clips = with(&["a\r\nb\rc"]);
    assert_eq!(clips.get(0), Some("a\nb\nc"));
}

/// A soft line break copied from some programs must be handled as one.
#[test]
fn other_line_separators_become_line_breaks() {
    let clips = with(&["a\u{b}b\u{c}c\u{85}d\u{2028}e\u{2029}f"]);
    assert_eq!(clips.get(0), Some("a\nb\nc\nd\ne\nf"));
}

/// Typed into a terminal, these would act as commands.
#[test]
fn control_characters_are_not_kept() {
    let mut clips = Clips::new(20);
    for text in [
        "a\u{3}",
        "\u{1b}[2J",
        "a\u{8}b",
        "a\0",
        "a\u{7f}",
        "a\u{9b}",
    ] {
        assert!(!clips.add(text), "{text:?}");
    }
    assert!(clips.add("a\tb"));
}

#[test]
fn set_max_trims() {
    let mut clips = with(&["a", "b", "c"]);
    clips.set_max(2);
    assert_eq!(clips.len(), 2);
    assert_eq!(clips.get(0), Some("c"));
    clips.set_max(0);
    assert!(clips.is_empty());
    assert!(!clips.add("d"));
}

#[test]
fn clear_empties_but_keeps_recording() {
    let mut clips = with(&["a"]);
    clips.clear();
    assert!(clips.is_empty());
    assert!(clips.add("b"));
}

#[test]
fn debug_hides_text() {
    let clips = with(&["secret-one", "سري"]);
    let shown = format!("{clips:?}");
    assert!(
        !shown.contains("secret") && !shown.contains("سري"),
        "{shown}"
    );
    assert!(shown.contains('2'), "{shown}");
}

/// A copied whole line ends in a line break, which would run it in a terminal
/// or send it from a box where Enter sends.
#[test]
fn trailing_line_breaks_are_dropped() {
    let mut clips = Clips::new(20);
    for copy in ["ls\n", "ls\r\n\r\n", "ls\n    ", "ls\n\t\n"] {
        assert!(clips.add(copy), "{copy:?}");
        assert_eq!(clips.get(0), Some("ls"), "{copy:?}");
    }
    assert_eq!(clips.len(), 1);
    assert!(!clips.add("\r\n \n"), "nothing but line breaks");
    assert!(clips.add("a  "), "spaces alone are kept");
    assert_eq!(clips.get(0), Some("a  "));
}
