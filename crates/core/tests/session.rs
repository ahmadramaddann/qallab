//! The engine, key holding and jobs together, against a simulated program and
//! the thread that types for us. These cover interrupted replacements.

mod common;

use std::collections::VecDeque;

use common::{AR, US, layouts, now, type_into};
use qallap_core::engine::{Engine, Field, LayoutId, Options};
use qallap_core::gate::{Gate, Verdict};
use qallap_core::gesture::Trigger;
use qallap_core::keys::{KeyInput, scan};
use qallap_core::session::{Job, Origin, Session, Work};
use qallap_core::shortcuts::{Shortcut, parse_shortcuts};

const CTRL: u16 = 0x1D;
const F12: u16 = 0x58;

struct Rig {
    session: Session,
    text: String,
    layout: LayoutId,
    held: Vec<u16>,
    jobs: VecDeque<Job>,
    time: u64,
    shortcuts: Vec<Shortcut>,
    selected: String,
    /// Every key event the program received, as (code, down).
    got: Vec<(u16, bool)>,
}

impl Rig {
    fn new() -> Self {
        Self::with(Options::default())
    }

    fn with(options: Options) -> Self {
        let mut engine = Engine::new(options, Some(layouts()));
        engine.set_layout(US);
        Self {
            session: Session::new(engine),
            text: String::new(),
            layout: US,
            held: Vec::new(),
            jobs: VecDeque::new(),
            time: 1000,
            shortcuts: parse_shortcuts("eml = x@y.z"),
            selected: String::new(),
            got: Vec::new(),
        }
    }

    fn input(&mut self, code: u16, down: bool) -> KeyInput {
        self.time += 5;
        let extended = (0x100..0x200).contains(&code);
        KeyInput {
            scan: if extended { code - 0x100 } else { code },
            extended,
            down,
            caps: false,
            time_ms: self.time,
        }
    }

    /// One event reaching the hook. Returns whether the program received it.
    fn feed(&mut self, k: KeyInput, origin: Origin) -> bool {
        let layout = k.down.then_some(self.layout);
        let (verdict, job) = self.session.key(k, origin, layout);
        self.jobs.extend(job);
        if verdict == Verdict::Hold {
            return false;
        }
        let code = if k.extended { 0x100 + k.scan } else { k.scan };
        self.got.push((code, k.down));
        if k.down {
            // A key is down or it is not: a second press does not stack.
            if !self.held.contains(&code) {
                self.held.push(code);
            }
            let tables = layouts();
            let table = if self.layout == US {
                &tables.a.1
            } else {
                &tables.b.1
            };
            type_into(&mut self.text, &self.held, table, code);
        } else if let Some(at) = self.held.iter().rposition(|&h| h == code) {
            self.held.remove(at);
        }
        true
    }

    fn down(&mut self, code: u16) -> bool {
        let k = self.input(code, true);
        self.feed(k, Origin::Keyboard)
    }

    fn up(&mut self, code: u16) -> bool {
        let k = self.input(code, false);
        self.feed(k, Origin::Keyboard)
    }

    fn press(&mut self, code: u16) {
        self.down(code);
        self.up(code);
    }

    fn type_keys(&mut self, us_chars: &str) {
        let us = common::us();
        for c in us_chars.chars() {
            let (stroke, _) = us.stroke_for(&c.to_string()).expect("a US key");
            self.press(stroke.scan);
        }
    }

    fn double_shift(&mut self) {
        self.press(scan::LSHIFT);
        self.press(scan::LSHIFT);
    }

    fn pop(&mut self) -> Job {
        self.jobs.pop_front().expect("a job")
    }

    /// Does one job the way the program's other threads would.
    fn run(&mut self, job: Job) {
        let ticket = job.ticket;
        let next = match job.work {
            Work::Replace(r) => {
                if self.session.live() == ticket {
                    for _ in 0..r.erase {
                        assert!(self.text.pop().is_some(), "erased more than there was");
                    }
                    self.text.push_str(&r.text);
                    self.layout = r.layout.unwrap_or(self.layout);
                }
                self.session.done(ticket, self.time)
            }
            Work::Paste { replacement, lift } => {
                if self.session.live() == ticket && self.time <= job.deadline_ms {
                    for k in lift {
                        assert!(!k.down, "lifting is letting go");
                        let code = if k.extended { 0x100 + k.scan } else { k.scan };
                        self.held.retain(|&h| h != code);
                        self.got.push((code, false));
                    }
                    let modifiers = [CTRL, 0x11D, ALT, 0x138, 0x2A, 0x36];
                    assert!(
                        !self.held.iter().any(|h| modifiers.contains(h)),
                        "typing while the program holds {:?}",
                        self.held
                    );
                    for _ in 0..replacement.erase {
                        assert!(self.text.pop().is_some(), "erased more than there was");
                    }
                    self.text.push_str(&replacement.text);
                    self.session.done(ticket, self.time)
                } else {
                    self.session.abandon(ticket, self.time)
                }
            }
            Work::Replay(keys) => {
                for mut k in keys {
                    self.time += 1;
                    k.time_ms = self.time;
                    self.feed(k, Origin::Replay);
                }
                self.session.done(ticket, self.time)
            }
            Work::Lookup => self
                .session
                .lookup_answer(ticket, &self.shortcuts, now(), self.time),
            Work::ReadSelection(lift) => {
                assert!(lift.iter().all(|k| !k.down), "lifting is letting go");
                self.held.retain(|&h| {
                    lift.iter()
                        .all(|k| h != k.scan + u16::from(k.extended) * 0x100)
                });
                self.session
                    .selection_answer(ticket, &self.selected, self.time)
            }
            Work::Paused(_) | Work::Mask => None,
        };
        self.jobs.extend(next);
    }

    fn run_all(&mut self) {
        while let Some(job) = self.jobs.pop_front() {
            self.run(job);
        }
    }
}

#[test]
fn a_fix_runs_and_the_keyboard_opens_again() {
    let mut r = Rig::new();
    r.type_keys("lvpfh");
    r.double_shift();
    r.run_all();
    assert_eq!((r.text.as_str(), r.layout), ("مرحبا", AR));
    assert!(r.down(0x1E), "not held any more");
}

#[test]
fn keys_typed_during_a_fix_land_after_it() {
    let mut r = Rig::new();
    r.type_keys("lvpfh");
    r.double_shift();
    r.type_keys(" a");
    assert_eq!(r.text, "lvpfh", "held until the fix is written");
    r.run_all();
    assert_eq!(r.text, "مرحبا ش");
}

#[test]
fn a_replayed_shortcut_waits_its_turn() {
    let mut r = Rig::new();
    r.type_keys("lvpfh");
    r.double_shift();
    r.type_keys(" =eml a");
    r.run_all();
    assert_eq!(r.text, "مرحبا x@y.z ش");
}

#[test]
fn keys_typed_during_a_lookup_follow_the_expansion() {
    let mut r = Rig::new();
    r.type_keys("=eml hi");
    assert_eq!(r.text, "=eml ");
    r.run_all();
    assert_eq!(r.text, "x@y.z hi");
}

#[test]
fn a_lookup_with_no_match_still_releases_the_keys() {
    let mut r = Rig::new();
    r.type_keys("=zz hi");
    r.run_all();
    assert_eq!(r.text, "=zz hi");
    assert!(r.down(0x1E));
}

#[test]
fn a_selection_is_read_and_replaced() {
    let mut r = Rig::new();
    r.selected = "اثممخ".to_owned();
    r.down(CTRL);
    r.double_shift();
    r.up(CTRL);
    r.run_all();
    assert_eq!((r.text.as_str(), r.layout), ("hello", US));
}

/// Ctrl is let go for the program, so that the copy and the typing that follow
/// are not taken for shortcuts.
#[test]
fn a_selection_is_fixed_while_ctrl_is_held() {
    let mut r = Rig::new();
    r.selected = "اثممخ".to_owned();
    r.down(CTRL);
    r.double_shift();
    let job = r.jobs.front().expect("asked at the second tap");
    let Work::ReadSelection(lift) = &job.work else {
        panic!("{job:?}");
    };
    let lifted: Vec<(u16, bool)> = lift.iter().map(|k| (k.scan, k.down)).collect();
    assert_eq!(lifted, [(CTRL, false)]);
    r.run_all();
    assert_eq!((r.text.as_str(), r.layout), ("hello", US));
    r.up(CTRL);
}

#[test]
fn a_click_cancels_the_job_and_releases_the_keys() {
    let mut r = Rig::new();
    r.type_keys("lvpfh");
    r.double_shift();
    r.type_keys("a");
    let fix = r.pop();
    let replay = r.session.interrupt(r.time);
    r.jobs.extend(replay);
    r.run(fix);
    assert_eq!(r.text, "lvpfh", "the cancelled fix must not type");
    r.run_all();
    assert_eq!(r.text, "lvpfha");
    assert!(r.down(0x1E));
}

#[test]
fn a_stalled_job_releases_held_keys_before_the_limit() {
    let mut r = Rig::new();
    r.type_keys("lvpfh");
    r.double_shift();
    r.type_keys("a");
    let fix = r.pop();
    let closed_at = fix.deadline_ms - Gate::LIMIT_MS;
    assert_eq!(r.session.tick(closed_at + Session::GIVE_UP_MS), None);
    r.time = closed_at + Session::GIVE_UP_MS + 1;
    let replay = r.session.tick(r.time);
    r.jobs.extend(replay);
    r.run_all();
    assert_eq!(r.text, "lvpfha");
    r.run(fix);
    assert_eq!(r.text, "lvpfha", "too late to type");
}

/// Nothing is waiting, so a slow program gets the whole limit.
#[test]
fn a_slow_job_with_nothing_held_has_until_the_limit() {
    let mut r = Rig::new();
    r.type_keys("lvpfh");
    r.double_shift();
    let fix = r.pop();
    assert_eq!(r.session.tick(fix.deadline_ms), None);
    assert!(r.session.busy());
    r.run(fix);
    assert_eq!(r.text, "مرحبا");
}

#[test]
fn a_key_after_the_limit_keeps_its_place_in_line() {
    let mut r = Rig::new();
    r.type_keys("lvpfh");
    r.double_shift();
    r.type_keys("a");
    let fix = r.pop();
    r.time = fix.deadline_ms + 1;
    r.type_keys("s");
    r.run_all();
    assert_eq!(r.text, "lvpfhas");
}

#[test]
fn a_lookup_answered_after_the_limit_is_ignored() {
    let mut r = Rig::new();
    r.type_keys("=eml ");
    let lookup = r.pop();
    r.time = lookup.deadline_ms + 1;
    let replay = r.session.tick(r.time);
    r.jobs.extend(replay);
    r.run(lookup);
    r.run_all();
    assert_eq!(r.text, "=eml ");
}

#[test]
fn keys_from_another_program_forget_the_word() {
    let mut r = Rig::new();
    r.type_keys("lvpfh");
    let k = r.input(0x1E, true);
    r.feed(k, Origin::Other);
    let k = r.input(0x1E, false);
    r.feed(k, Origin::Other);
    r.double_shift();
    assert!(r.jobs.is_empty());
}

#[test]
fn our_own_keys_are_ignored() {
    let mut r = Rig::new();
    r.type_keys("lvpfh");
    let k = r.input(0x1E, true);
    r.feed(k, Origin::Own);
    let k = r.input(0x1E, false);
    r.feed(k, Origin::Own);
    r.double_shift();
    let fix = r.pop();
    assert!(matches!(fix.work, Work::Replace(ref x) if x.erase == 5));
}

#[test]
fn pausing_reports_and_holds_nothing() {
    let mut r = Rig::new();
    r.down(CTRL);
    r.down(scan::LSHIFT);
    r.down(F12);
    let job = r.pop();
    assert_eq!(job.work, Work::Paused(true));
    assert!(r.down(0x1E), "nothing is held");
}

/// A release that arrives while its press is still waiting must not overtake it.
#[test]
fn no_key_is_left_stuck_when_released_during_a_fix() {
    let mut r = Rig::new();
    r.type_keys("lvpfh");
    r.down(scan::LSHIFT);
    r.up(scan::LSHIFT);
    r.down(scan::LSHIFT);
    r.up(scan::LSHIFT);
    r.down(0x1E);
    let fix = r.pop();
    r.run(fix);
    r.up(0x1E);
    r.run_all();
    assert!(r.held.is_empty(), "{:?}", r.held);
}

/// A release made on the lock screen or in an administrator window is never
/// seen. Left alone, the next press of that key during a fix would be taken for
/// auto-repeat and lost.
#[test]
fn release_all_forgets_releases_we_never_saw() {
    let mut r = Rig::new();
    r.down(0x1E);
    r.held.clear();
    r.session.release_all();
    r.text.clear();
    r.type_keys("lvpfh");
    r.double_shift();
    r.type_keys("a");
    r.run_all();
    assert_eq!(r.text, "مرحباش");
}

#[test]
fn busy_only_while_a_job_runs() {
    let mut r = Rig::new();
    r.type_keys("lvpfh");
    assert!(!r.session.busy());
    r.double_shift();
    assert!(r.session.busy());
    r.run_all();
    assert!(!r.session.busy());
}

/// Reporting a skipped replacement as done would leave the engine believing
/// the screen had changed, and the next fix would erase the wrong amount.
#[test]
fn an_abandoned_job_forgets_the_word() {
    let mut r = Rig::new();
    r.type_keys("lvpfh");
    r.double_shift();
    r.type_keys("a");
    let fix = r.pop();
    let next = r.session.abandon(fix.ticket, r.time);
    r.jobs.extend(next);
    r.run_all();
    assert_eq!(r.text, "lvpfha");
    r.double_shift();
    let again = r.pop();
    assert!(
        matches!(again.work, Work::Replace(ref x) if x.erase == 1),
        "only what was typed after it: {again:?}"
    );
}

#[test]
fn abandoning_an_old_job_does_nothing() {
    let mut r = Rig::new();
    r.type_keys("lvpfh");
    r.double_shift();
    let fix = r.pop();
    r.run(fix.clone());
    assert_eq!(r.session.abandon(fix.ticket, r.time), None);
    r.double_shift();
    r.run_all();
    assert_eq!(r.text, "lvpfh", "the word is still remembered");
}

/// Shift let go while letters wait must not overtake them, or they come out
/// in lower case.
#[test]
fn a_release_never_overtakes_keys_held_before_it() {
    let mut r = Rig::new();
    r.type_keys("=zz");
    r.down(scan::LSHIFT);
    r.press(scan::SPACE);
    r.press(0x23);
    r.up(scan::LSHIFT);
    r.run_all();
    assert_eq!(r.text, "=zz H");
    assert!(r.held.is_empty(), "{:?}", r.held);
}

/// The job is given up early, so that the held keys can be sent while newer
/// ones still wait behind them.
#[test]
fn keys_typed_while_held_keys_are_being_sent_stay_behind_them() {
    let mut r = Rig::new();
    r.type_keys("lvpfh");
    r.double_shift();
    r.type_keys("a");
    let fix = r.pop();
    let closed_at = fix.deadline_ms - Gate::LIMIT_MS;
    r.time = closed_at + Session::GIVE_UP_MS + 1;
    let replay = r.session.tick(r.time);
    r.jobs.extend(replay);
    r.type_keys("s");
    assert_eq!(r.text, "lvpfh", "still held, behind the others");
    r.run_all();
    r.run(fix);
    assert_eq!(r.text, "lvpfhas");
}

#[test]
fn a_stuck_typist_still_frees_the_keyboard_at_the_limit() {
    let mut r = Rig::new();
    r.type_keys("lvpfh");
    r.double_shift();
    r.type_keys("a");
    let fix = r.pop();
    r.time = fix.deadline_ms - Gate::LIMIT_MS + Session::GIVE_UP_MS + 1;
    let _never_run = r.session.tick(r.time);
    r.time = fix.deadline_ms + 1;
    assert_eq!(r.session.tick(r.time), None);
    assert!(r.down(0x1F));
}

const F5: u16 = 0x3F;
const ALT: u16 = 0x38;

#[test]
fn a_second_paste_press_waits_for_the_first_item() {
    const V: u16 = 0x2F;
    let mut r = Rig::new();
    r.session.engine_mut().copied("one");
    r.session.engine_mut().copied("two");
    r.down(CTRL);
    r.down(ALT);
    for _ in 0..2 {
        assert!(!r.down(V));
        assert!(!r.up(V));
    }
    assert_eq!(r.text, "", "nothing is typed yet");
    r.run_all();
    assert_eq!(r.text, "one");
    assert!(r.up(ALT));
    assert!(r.up(CTRL));
}

/// Otherwise Ctrl+Shift+F12 would also open Print in Word.
#[test]
fn the_pause_hotkey_never_reaches_the_program() {
    let mut r = Rig::new();
    r.down(CTRL);
    r.down(scan::LSHIFT);
    assert!(!r.down(F12));
    assert!(!r.down(F12), "auto-repeat");
    assert!(!r.up(F12));
    assert!(r.up(scan::LSHIFT));
    assert!(r.up(CTRL));
}

/// Otherwise F5 as a trigger would also reload the page being fixed.
#[test]
fn a_single_key_trigger_never_reaches_the_program() {
    let options = Options {
        trigger: Trigger::Key(F5),
        ..Options::default()
    };
    let mut r = Rig::with(options);
    r.type_keys("lvpfh");
    assert!(!r.down(F5));
    assert!(!r.up(F5), "the release, during the fix");
    r.run_all();
    assert_eq!(r.text, "مرحبا");
}

#[test]
fn the_trigger_key_is_left_alone_when_qallap_is_not_acting() {
    let options = Options {
        trigger: Trigger::Key(F5),
        ..Options::default()
    };
    let mut r = Rig::with(options.clone());
    r.down(ALT);
    assert!(r.down(F5), "Alt with the key belongs to the program");
    assert!(r.up(F5));

    for field in [Field::Password, Field::Ignored] {
        let mut r = Rig::with(options.clone());
        r.session.engine_mut().focus(field);
        assert!(r.down(F5), "{field:?}");
        assert!(r.up(F5));
    }

    let mut r = Rig::with(options);
    r.session.engine_mut().toggle_pause();
    assert!(r.down(F5));
    assert!(r.up(F5));
}

const V: u16 = 0x2F;
const C: u16 = 0x2E;
const A_KEY: u16 = 0x1E;
const ESC: u16 = 0x01;
const ENTER: u16 = 0x1C;

/// A rig with these copied, oldest first.
fn copies(items: &[&str]) -> Rig {
    let mut r = Rig::new();
    for item in items {
        r.session.engine_mut().copied(item);
    }
    r
}

/// Ctrl and Alt go down and V is pressed once.
fn start_paste(r: &mut Rig) {
    r.down(CTRL);
    r.down(ALT);
    r.press(V);
}

/// Nothing is left down in the program once the keyboard is let go.
fn assert_nothing_stuck(r: &mut Rig) {
    r.up(ALT);
    r.up(CTRL);
    r.up(scan::LSHIFT);
    r.run_all();
    assert_eq!(r.held, Vec::<u16>::new());
}

#[test]
fn a_paste_lifts_the_modifiers_first() {
    let mut r = copies(&["one"]);
    start_paste(&mut r);
    let job = r.pop();
    let Work::Paste { lift, .. } = &job.work else {
        panic!("not a paste job: {:?}", job.work);
    };
    let lifted: Vec<(u16, bool)> = lift.iter().map(|k| (k.scan, k.down)).collect();
    assert_eq!(lifted, [(ALT, false), (CTRL, false)], "Alt first");
    r.run(job);
    assert_eq!(r.text, "one");
    assert_nothing_stuck(&mut r);
}

#[test]
fn cycling_goes_on_with_the_keys_held() {
    let mut r = copies(&["A", "B", "C"]);
    start_paste(&mut r);
    r.run_all();
    r.press(V);
    r.run_all();
    r.press(V);
    r.run_all();
    assert_eq!(r.text, "A");
    assert_nothing_stuck(&mut r);
}

/// After a paste, Ctrl still held and C pressed must copy, not type "c".
#[test]
fn another_key_gets_the_modifiers_back_first() {
    let mut r = copies(&["one"]);
    start_paste(&mut r);
    r.run_all();
    r.up(ALT);
    r.got.clear();
    assert!(!r.down(C), "held until Ctrl is down again");
    r.run_all();
    assert_eq!(r.got, [(CTRL, true), (C, true)]);
    assert_eq!(r.text, "one");
    r.up(C);
    assert_nothing_stuck(&mut r);
}

#[test]
fn keys_behind_it_stay_in_order() {
    let mut r = copies(&["one"]);
    start_paste(&mut r);
    r.press(C);
    r.press(A_KEY);
    r.up(CTRL);
    r.got.clear();
    r.run_all();
    let presses: Vec<u16> = r.got.iter().filter(|e| e.1).map(|e| e.0).collect();
    assert_eq!(
        presses,
        [CTRL, ALT, C, A_KEY],
        "Ctrl and Alt, then C, then A"
    );
    let ctrl_up = r.got.iter().rposition(|&e| e == (CTRL, false)).unwrap();
    let a_down = r.got.iter().position(|&e| e == (A_KEY, true)).unwrap();
    assert!(a_down < ctrl_up, "Ctrl is let go where the user let it go");
    assert_nothing_stuck(&mut r);
}

#[test]
fn letting_go_of_a_lifted_key_leaves_nothing_down() {
    let mut r = copies(&["one"]);
    start_paste(&mut r);
    r.run_all();
    r.up(CTRL);
    r.up(ALT);
    r.got.clear();
    assert!(r.down(C), "nothing to press again");
    assert_eq!(r.got, [(C, true)]);
}

/// The paste keys and Esc are Qallap's own, so they bring nothing back.
#[test]
fn qallap_keys_do_not_bring_the_modifiers_back() {
    let mut r = copies(&["A", "B"]);
    r.down(scan::LSHIFT);
    start_paste(&mut r);
    r.run_all();
    r.got.clear();
    r.press(ENTER);
    r.run_all();
    r.press(ESC);
    r.run_all();
    assert_eq!(r.text, "");
    assert!(r.got.iter().all(|e| !e.1), "{:?}", r.got);
    assert_nothing_stuck(&mut r);
}

fn long_item() -> String {
    "x".repeat(2_000)
}

#[test]
fn a_long_item_is_not_given_up_early() {
    let long = long_item();
    let mut r = copies(&[&long]);
    start_paste(&mut r);
    r.press(A_KEY);
    r.time += 3_000;
    assert_eq!(r.session.tick(r.time), None, "still being typed");
    r.run_all();
    assert_eq!(r.text, long);
    assert_nothing_stuck(&mut r);
}

#[test]
fn a_press_during_a_long_item_replaces_it() {
    let long = long_item();
    let mut r = copies(&["old", &long]);
    start_paste(&mut r);
    r.press(V);
    r.time += 3_000;
    assert_eq!(r.session.tick(r.time), None);
    r.run_all();
    assert_eq!(r.text, "old");
    assert_nothing_stuck(&mut r);
}

#[test]
fn a_long_item_queued_behind_another_gets_its_own_time() {
    let (older, newer) = ("y".repeat(2_000), long_item());
    let mut r = copies(&[&older, &newer]);
    start_paste(&mut r);
    r.press(V);
    let first = r.pop();
    r.time += 6_000;
    r.run(first);
    let replay = r.pop();
    r.run(replay); // the second V starts its job while keys still wait
    r.time += 6_000;
    r.run_all();
    assert_eq!(r.text, older);
    assert_nothing_stuck(&mut r);
}

/// Otherwise the second V would arrive after Ctrl and Alt and be typed.
#[test]
fn letting_go_during_a_long_item_does_not_type_a_v() {
    let long = long_item();
    let mut r = copies(&["old", &long]);
    start_paste(&mut r);
    r.press(V);
    r.up(ALT);
    r.up(CTRL);
    r.run_all();
    assert_eq!(r.text, "old");
    assert_eq!(r.held, Vec::<u16>::new());
}

/// The cancelled job never sent its releases, so the program still has Ctrl and
/// Alt down and the next paste must let go of them.
#[test]
fn keys_are_lifted_again_after_a_cancelled_paste() {
    let mut r = copies(&["one"]);
    start_paste(&mut r);
    let cancelled = r.pop();
    let job = r.session.interrupt(r.time);
    r.jobs.extend(job);
    r.run(cancelled);
    r.press(V);
    r.run_all();
    assert_eq!(r.text, "one");
    assert_nothing_stuck(&mut r);
}

#[test]
fn a_click_during_a_long_item_releases_the_keys() {
    let long = long_item();
    let mut r = copies(&[&long]);
    start_paste(&mut r);
    let paste = r.pop();
    r.press(A_KEY);
    let job = r.session.interrupt(r.time);
    r.jobs.extend(job);
    r.run(paste);
    r.run_all();
    assert_eq!(r.text, "", "too late to type");
    assert_nothing_stuck(&mut r);
    assert!(r.down(A_KEY), "not held any more");
}

/// An administrator window hides releases, so what was lifted may no longer be
/// held: pressing it again would leave it stuck.
#[test]
fn forgotten_lifted_keys_are_not_pressed_again() {
    let mut r = copies(&["one"]);
    start_paste(&mut r);
    r.run_all();
    assert!(r.session.has_lifted());
    r.session.forget_lifted();
    assert!(!r.session.has_lifted());
    r.got.clear();
    assert!(r.down(C));
    assert_eq!(r.got, [(C, true)]);
}

/// The swallowed key leaves Alt+Shift alone on the keyboard as far as Windows
/// can tell, which would switch layout.
#[test]
fn a_paste_key_with_nothing_to_type_asks_for_the_mask() {
    let mut r = Rig::new();
    r.down(CTRL);
    r.down(ALT);
    assert!(!r.down(V));
    assert_eq!(r.pop().work, Work::Mask);
    assert!(!r.down(V), "auto-repeat");
    assert!(!r.up(V));
    assert!(r.jobs.is_empty(), "once is enough");
    assert!(r.down(C), "nothing was held");
}
