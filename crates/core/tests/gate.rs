use qallab_core::gate::{Gate, Verdict};
use qallab_core::keys::KeyInput;

const A: u16 = 0x1E;
const B: u16 = 0x30;
const C: u16 = 0x2E;
const SHIFT: u16 = 0x2A;

fn down(scan: u16, time_ms: u64) -> KeyInput {
    KeyInput {
        scan,
        down: true,
        time_ms,
        ..KeyInput::default()
    }
}

fn up(scan: u16, time_ms: u64) -> KeyInput {
    KeyInput {
        scan,
        down: false,
        time_ms,
        ..KeyInput::default()
    }
}

#[test]
fn open_gate_passes() {
    let mut gate = Gate::new();
    assert_eq!(gate.observe(&down(A, 0)), Verdict::Pass);
    assert_eq!(gate.observe(&up(A, 10)), Verdict::Pass);
    assert!(!gate.expired(10_000));
    assert!(gate.drain().is_empty());
}

#[test]
fn held_events_come_back_in_order() {
    let mut gate = Gate::new();
    gate.close(100);
    let events = [down(A, 110), down(B, 120), up(A, 130), up(B, 140)];
    for event in &events {
        assert_eq!(gate.observe(event), Verdict::Hold);
    }
    assert_eq!(gate.drain(), events);
}

#[test]
fn release_of_key_already_down_passes() {
    let mut gate = Gate::new();
    gate.observe(&down(SHIFT, 0));
    gate.close(100);
    assert_eq!(gate.observe(&up(SHIFT, 110)), Verdict::Pass);
    assert!(gate.drain().is_empty());
}

#[test]
fn stops_holding_after_500ms() {
    let mut gate = Gate::new();
    gate.close(1000);
    assert_eq!(gate.observe(&down(A, 1500)), Verdict::Hold);
    assert!(!gate.expired(1500));
    assert!(gate.expired(1501));
    assert_eq!(gate.observe(&down(B, 1501)), Verdict::Pass);
}

#[test]
fn drain_keeps_it_closed() {
    let mut gate = Gate::new();
    gate.close(0);
    gate.observe(&down(A, 10));
    assert_eq!(gate.drain(), [down(A, 10)]);
    assert_eq!(gate.observe(&down(B, 20)), Verdict::Hold);
}

#[test]
fn open_lets_keys_through_again() {
    let mut gate = Gate::new();
    gate.close(0);
    gate.open();
    assert_eq!(gate.observe(&down(A, 10)), Verdict::Pass);
    assert!(!gate.expired(10_000));
}

/// Replaying a repeat after the real release has passed would leave the key stuck.
#[test]
fn auto_repeat_of_a_key_already_down_is_swallowed() {
    let mut gate = Gate::new();
    gate.observe(&down(A, 0));
    gate.close(100);
    assert_eq!(gate.observe(&down(A, 110)), Verdict::Hold);
    assert_eq!(gate.observe(&up(A, 120)), Verdict::Pass);
    assert!(gate.drain().is_empty());
}

#[test]
fn auto_repeat_of_a_held_press_is_kept() {
    let mut gate = Gate::new();
    gate.close(0);
    let events = [down(A, 10), down(A, 40), up(A, 70)];
    for event in &events {
        assert_eq!(gate.observe(event), Verdict::Hold);
    }
    assert_eq!(gate.drain(), events);
}

#[test]
fn a_release_waits_while_its_press_is_being_replayed() {
    let mut gate = Gate::new();
    gate.close(0);
    gate.observe(&down(A, 10));
    gate.drain();
    // The release arrives before the replayed press does.
    assert_eq!(gate.observe(&up(A, 20)), Verdict::Hold);
    assert_eq!(gate.replayed(&down(A, 30)), Verdict::Pass);
    assert_eq!(gate.drain(), [up(A, 20)]);
    assert_eq!(gate.replayed(&up(A, 40)), Verdict::Pass);
}

#[test]
fn a_release_passes_once_its_press_has_been_replayed() {
    let mut gate = Gate::new();
    gate.close(0);
    gate.observe(&down(A, 10));
    gate.drain();
    gate.replayed(&down(A, 20));
    assert_eq!(gate.observe(&up(A, 30)), Verdict::Pass);
}

/// A replayed key asked for another replacement: the rest of the replay must
/// wait for it, ahead of anything typed since.
#[test]
fn replayed_keys_are_held_again_after_a_new_action() {
    let mut gate = Gate::new();
    gate.close(0);
    for event in [down(A, 10), down(B, 20), down(C, 30)] {
        gate.observe(&event);
    }
    let replay = gate.drain();
    assert_eq!(gate.replayed(&replay[0]), Verdict::Pass);
    gate.close(40); // the replayed key triggered something
    assert_eq!(gate.observe(&up(C, 45)), Verdict::Hold);
    assert_eq!(gate.replayed(&replay[1]), Verdict::Hold);
    assert_eq!(gate.replayed(&replay[2]), Verdict::Hold);
    assert_eq!(gate.drain(), [down(B, 20), down(C, 30), up(C, 45)]);
}

#[test]
fn a_release_waits_behind_held_presses() {
    let mut gate = Gate::new();
    gate.observe(&down(SHIFT, 0));
    gate.close(100);
    gate.observe(&down(A, 110));
    assert_eq!(gate.observe(&up(SHIFT, 120)), Verdict::Hold);
    assert_eq!(gate.drain(), [down(A, 110), up(SHIFT, 120)]);
}

#[test]
fn a_release_waits_behind_keys_still_being_replayed() {
    let mut gate = Gate::new();
    gate.observe(&down(SHIFT, 0));
    gate.close(100);
    gate.observe(&down(A, 110));
    gate.drain();
    assert_eq!(gate.observe(&up(SHIFT, 120)), Verdict::Hold);
}

#[test]
fn a_key_pressed_again_after_a_held_release_is_not_lost() {
    let mut gate = Gate::new();
    gate.observe(&down(SHIFT, 0));
    gate.close(100);
    let held = [down(A, 110), up(SHIFT, 120), down(SHIFT, 130)];
    for event in &held {
        assert_eq!(gate.observe(event), Verdict::Hold);
    }
    assert_eq!(gate.drain(), held);
}

#[test]
fn closing_again_does_not_extend_the_wait_of_a_held_key() {
    let mut gate = Gate::new();
    gate.close(0);
    gate.observe(&down(A, 10));
    gate.close(400);
    assert!(gate.expired(501));
}

/// A long copy takes longer than the usual limit to type.
#[test]
fn close_for_holds_longer() {
    let mut gate = Gate::new();
    gate.close_for(0, 3_000);
    assert_eq!(gate.deadline(), Some(3_000));
    assert_eq!(gate.observe(&down(A, 2_999)), Verdict::Hold);
    assert_eq!(gate.observe(&down(B, 3_001)), Verdict::Pass);
    gate.drain();
    gate.open();
    gate.close(4_000);
    assert_eq!(gate.deadline(), Some(4_000 + Gate::LIMIT_MS));
}

#[test]
fn closing_again_with_nothing_held_restarts_the_limit() {
    let mut gate = Gate::new();
    gate.close(0);
    gate.close(400);
    assert!(!gate.expired(900));
    assert!(gate.expired(901));
}

const CTRL: u16 = 0x1D;
const ALT: u16 = 0x38;

#[test]
fn lift_returns_alt_first() {
    let mut gate = Gate::new();
    for scan in [CTRL, SHIFT, ALT, A] {
        gate.observe(&down(scan, 0));
    }
    let lifted: Vec<u16> = gate.lift().iter().map(|k| k.scan).collect();
    assert_eq!(lifted, [ALT, SHIFT, CTRL]);
    assert!(gate.has_lifted());
    let again: Vec<u16> = gate.lift().iter().map(|k| k.scan).collect();
    assert_eq!(again, lifted, "released again: the first may never be sent");
    gate.forget_down();
    assert!(!gate.has_lifted());
}

#[test]
fn a_lifted_release_waits_behind_held_keys() {
    let mut gate = Gate::new();
    gate.observe(&down(CTRL, 0));
    gate.close(10);
    gate.lift();
    gate.observe(&down(A, 20));
    assert_eq!(gate.observe(&up(CTRL, 30)), Verdict::Hold);
}

#[test]
fn extend_for_restarts_the_wait_with_keys_held() {
    let mut gate = Gate::new();
    gate.close(0);
    gate.observe(&down(A, 10));
    gate.extend_for(400, 3_000);
    assert_eq!(gate.deadline(), Some(3_400));
}

/// A fix made right after a long paste gets the usual time, not the paste's.
#[test]
fn a_later_job_does_not_inherit_the_long_wait() {
    let mut gate = Gate::new();
    gate.close_for(0, 15_000);
    gate.observe(&down(A, 10));
    gate.close(2_000);
    assert_eq!(gate.deadline(), Some(2_000 + Gate::LIMIT_MS));
}
