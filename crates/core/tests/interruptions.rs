//! WIN-1: a click and the focus change it causes are two interruptions, and
//! both can come while the typist is still busy with the fix.
mod common;

use common::{US, layouts};
use qallap_core::engine::{Engine, Options};
use qallap_core::gate::Verdict;
use qallap_core::keys::{KeyInput, scan};
use qallap_core::session::{Job, Origin, Session, Work};

const CTRL: u16 = scan::CTRL;
const A: u16 = 0x1E;
const B: u16 = 0x30;

struct Run {
    session: Session,
    ms: u64,
    jobs: Vec<Job>,
    /// What the program received: scan code, and whether it went down.
    got: Vec<(u16, bool)>,
}

impl Run {
    fn new() -> Self {
        let mut engine = Engine::new(Options::default(), Some(layouts()));
        engine.set_layout(US);
        Self {
            session: Session::new(engine),
            ms: 1000,
            jobs: Vec::new(),
            got: Vec::new(),
        }
    }

    fn event(&mut self, scan: u16, down: bool, origin: Origin) {
        self.ms += 5;
        let key = KeyInput {
            scan,
            down,
            time_ms: self.ms,
            ..KeyInput::default()
        };
        let (verdict, job) = self.session.key(key, origin, None);
        self.jobs.extend(job);
        if verdict == Verdict::Pass {
            self.got.push((scan, down));
        }
    }

    fn tap(&mut self, scan: u16) {
        self.event(scan, true, Origin::Keyboard);
        self.event(scan, false, Origin::Keyboard);
    }

    /// Types a word and asks for it to be fixed. The typist does not answer yet.
    fn fix(&mut self) {
        for scan in [0x26, 0x2F, 0x19, scan::LSHIFT, scan::LSHIFT] {
            self.tap(scan);
        }
        self.got.clear();
    }

    fn interrupt(&mut self) {
        let job = self.session.interrupt(self.ms);
        self.jobs.extend(job);
    }

    /// The typist gets to the held keys.
    fn send_on(&mut self) {
        while !self.jobs.is_empty() {
            let job = self.jobs.remove(0);
            if let Work::Replay(keys) = job.work {
                for key in keys {
                    self.event(key.scan, key.down, Origin::Replay);
                }
                let next = self.session.done(job.ticket, self.ms);
                self.jobs.extend(next);
            }
        }
    }

    fn still_down(&self) -> Vec<u16> {
        let mut down = Vec::new();
        for &(scan, pressed) in &self.got {
            down.retain(|&other| other != scan);
            if pressed {
                down.push(scan);
            }
        }
        down
    }
}

#[test]
fn ctrl_click_right_after_a_fix_leaves_no_key_stuck() {
    let mut run = Run::new();
    run.fix();
    run.event(CTRL, true, Origin::Keyboard);
    run.interrupt(); // the click
    run.interrupt(); // the focus change
    run.event(CTRL, false, Origin::Keyboard);
    run.send_on();
    assert_eq!(run.still_down(), [], "{:?}", run.got);
}

#[test]
fn letters_keep_their_order_after_two_interruptions() {
    let mut run = Run::new();
    run.fix();
    run.tap(A);
    run.interrupt();
    run.interrupt();
    run.tap(B);
    run.send_on();
    let pressed: Vec<u16> = run.got.iter().filter(|e| e.1).map(|e| e.0).collect();
    assert_eq!(pressed, [A, B]);
}

#[test]
fn a_release_waits_when_something_is_held_again() {
    let mut run = Run::new();
    run.fix();
    run.event(CTRL, true, Origin::Keyboard);
    run.interrupt();
    run.event(A, true, Origin::Keyboard);
    run.interrupt();
    run.event(CTRL, false, Origin::Keyboard);
    run.event(A, false, Origin::Keyboard);
    run.send_on();
    assert_eq!(run.still_down(), [], "{:?}", run.got);
}
