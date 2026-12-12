use qallab_core::gesture::{Gesture, Gestures, Trigger};
use qallab_core::keys::KeyInput;

const LSHIFT: u16 = 0x2A;
const RSHIFT: u16 = 0x36;
const CTRL: u16 = 0x1D;
const ALT: u16 = 0x38;
const A: u16 = 0x1E;
const B: u16 = 0x30;
const SCROLL_LOCK: u16 = 0x46;

fn event(scan: u16, down: bool, time_ms: u64) -> KeyInput {
    KeyInput {
        scan,
        down,
        time_ms,
        ..KeyInput::default()
    }
}

/// Feeds `(scan, down, time)` events and returns every gesture that fired.
fn run(gestures: &mut Gestures, events: &[(u16, bool, u64)]) -> Vec<Gesture> {
    events
        .iter()
        .filter_map(|&(scan, down, time)| gestures.key(&event(scan, down, time)))
        .collect()
}

fn double_shift() -> Gestures {
    Gestures::new(Trigger::DoubleShift, 400)
}

#[test]
fn fires_on_second_release() {
    let mut g = double_shift();
    assert!(
        run(
            &mut g,
            &[(LSHIFT, true, 0), (LSHIFT, false, 50), (LSHIFT, true, 100)]
        )
        .is_empty()
    );
    assert_eq!(g.key(&event(LSHIFT, false, 150)), Some(Gesture::FixWord));
}

#[test]
fn different_shifts_do_not_fire() {
    let events = [
        (LSHIFT, true, 0),
        (LSHIFT, false, 50),
        (RSHIFT, true, 100),
        (RSHIFT, false, 150),
    ];
    assert!(run(&mut double_shift(), &events).is_empty());
}

#[test]
fn slow_taps_do_not_fire() {
    let events = [
        (LSHIFT, true, 0),
        (LSHIFT, false, 50),
        (LSHIFT, true, 400),
        (LSHIFT, false, 451),
    ];
    assert!(run(&mut double_shift(), &events).is_empty());
}

#[test]
fn a_long_press_is_not_a_tap() {
    let events = [
        (LSHIFT, true, 0),
        (LSHIFT, false, 401),
        (LSHIFT, true, 450),
        (LSHIFT, false, 500),
    ];
    assert!(run(&mut double_shift(), &events).is_empty());
}

#[test]
fn two_capitals_do_not_fire() {
    let events = [
        (LSHIFT, true, 0),
        (A, true, 20),
        (A, false, 40),
        (LSHIFT, false, 60),
        (LSHIFT, true, 80),
        (B, true, 100),
        (B, false, 120),
        (LSHIFT, false, 140),
    ];
    assert!(run(&mut double_shift(), &events).is_empty());
}

#[test]
fn releasing_the_last_letter_late_still_fires() {
    let events = [
        (A, true, 0),
        (LSHIFT, true, 30),
        (A, false, 40),
        (LSHIFT, false, 60),
        (LSHIFT, true, 100),
        (LSHIFT, false, 150),
    ];
    assert_eq!(run(&mut double_shift(), &events), [Gesture::FixWord]);
}

#[test]
fn ctrl_gives_selection() {
    let events = [
        (CTRL, true, 0),
        (LSHIFT, true, 10),
        (LSHIFT, false, 50),
        (LSHIFT, true, 100),
        (LSHIFT, false, 150),
    ];
    assert_eq!(run(&mut double_shift(), &events), [Gesture::FixSelection]);
}

#[test]
fn ctrl_released_between_taps_gives_nothing() {
    let events = [
        (CTRL, true, 0),
        (LSHIFT, true, 10),
        (LSHIFT, false, 50),
        (CTRL, false, 60),
        (LSHIFT, true, 100),
        (LSHIFT, false, 150),
    ];
    assert!(run(&mut double_shift(), &events).is_empty());
}

#[test]
fn alt_or_windows_held_gives_nothing() {
    for (scan, extended) in [(ALT, false), (0x5B, true), (0x5C, true)] {
        let mut g = double_shift();
        g.key(&KeyInput {
            scan,
            extended,
            down: true,
            ..KeyInput::default()
        });
        let events = [
            (LSHIFT, true, 0),
            (LSHIFT, false, 50),
            (LSHIFT, true, 100),
            (LSHIFT, false, 150),
        ];
        assert!(run(&mut g, &events).is_empty(), "scan {scan:#x}");
    }
}

#[test]
fn held_shift_repeat_is_not_a_tap() {
    let events = [
        (LSHIFT, true, 0),
        (LSHIFT, true, 30),
        (LSHIFT, true, 60),
        (LSHIFT, false, 90),
    ];
    assert!(run(&mut double_shift(), &events).is_empty());
}

#[test]
fn cancel_between_taps() {
    let mut g = double_shift();
    run(&mut g, &[(LSHIFT, true, 0), (LSHIFT, false, 50)]);
    g.cancel();
    assert!(run(&mut g, &[(LSHIFT, true, 100), (LSHIFT, false, 150)]).is_empty());
}

#[test]
fn a_third_tap_starts_over() {
    let mut taps = Vec::new();
    for i in 0..4 {
        taps.push((LSHIFT, true, i * 100));
        taps.push((LSHIFT, false, i * 100 + 50));
    }
    assert_eq!(
        run(&mut double_shift(), &taps),
        [Gesture::FixWord, Gesture::FixWord]
    );
}

#[test]
fn right_shift_marked_extended_still_counts() {
    let mut g = double_shift();
    let key = |down, time_ms| KeyInput {
        scan: RSHIFT,
        extended: true,
        down,
        time_ms,
        caps: false,
    };
    assert_eq!(g.key(&key(true, 0)), None);
    assert_eq!(g.key(&key(false, 40)), None);
    assert_eq!(g.key(&key(true, 80)), None);
    assert_eq!(g.key(&key(false, 120)), Some(Gesture::FixWord));
}

#[test]
fn double_ctrl_trigger_uses_shift_for_selection() {
    let mut g = Gestures::new(Trigger::DoubleCtrl, 400);
    let plain = [
        (CTRL, true, 0),
        (CTRL, false, 50),
        (CTRL, true, 100),
        (CTRL, false, 150),
    ];
    assert_eq!(run(&mut g, &plain), [Gesture::FixWord]);
    let with_shift = [
        (LSHIFT, true, 1000),
        (CTRL, true, 1010),
        (CTRL, false, 1050),
        (CTRL, true, 1100),
        (CTRL, false, 1150),
    ];
    assert_eq!(run(&mut g, &with_shift), [Gesture::FixSelection]);
}

#[test]
fn single_key_trigger() {
    let mut g = Gestures::new(Trigger::Key(SCROLL_LOCK), 400);
    assert_eq!(g.key(&event(SCROLL_LOCK, true, 0)), Some(Gesture::FixWord));
    assert_eq!(g.key(&event(SCROLL_LOCK, true, 30)), None, "auto-repeat");
    assert_eq!(g.key(&event(SCROLL_LOCK, false, 60)), None);
    g.key(&event(CTRL, true, 100));
    assert_eq!(
        g.key(&event(SCROLL_LOCK, true, 110)),
        Some(Gesture::FixSelection)
    );
}

#[test]
fn release_all_unsticks_a_modifier() {
    let mut g = double_shift();
    g.key(&KeyInput {
        scan: 0x5B,
        extended: true,
        down: true,
        ..KeyInput::default()
    });
    g.release_all();
    let events = [
        (LSHIFT, true, 0),
        (LSHIFT, false, 50),
        (LSHIFT, true, 100),
        (LSHIFT, false, 150),
    ];
    assert_eq!(run(&mut g, &events), [Gesture::FixWord]);
}
