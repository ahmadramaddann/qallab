//! The engine, key holding and jobs together, against a simulated program and
//! the thread that types for us. These cover interrupted replacements.

mod common;

use std::collections::VecDeque;

use common::{AR, US, layouts, now, type_into};
use qallab_core::engine::{Engine, Field, LayoutId, Options};
use qallab_core::gate::{Gate, Verdict};
use qallab_core::gesture::Trigger;
use qallab_core::keys::{KeyInput, scan};
use qallab_core::session::{Job, Origin, Session, Work};
use qallab_core::shortcuts::{Shortcut, parse_shortcuts};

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
        if k.down {
            self.held.push(code);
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
            Work::ReadSelection => self
                .session
                .selection_answer(ticket, &self.selected, self.time),
            Work::Paused(_) => None,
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
fn the_trigger_key_is_left_alone_when_qallab_is_not_acting() {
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
