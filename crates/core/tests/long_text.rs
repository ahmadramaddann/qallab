//! WIN-2: a long text needs longer than a word to be typed.
mod common;

use common::{US, layouts, now};
use qallap_core::engine::{Engine, Options};
use qallap_core::gate::{Gate, Verdict};
use qallap_core::keys::{KeyInput, scan};
use qallap_core::session::{Job, Origin, Session, Work};
use qallap_core::shortcuts::{Shortcut, parse_shortcuts};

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
}

fn long_shortcut() -> Vec<Shortcut> {
    parse_shortcuts(&format!("a = {}", "x".repeat(990)))
}

#[test]
fn keys_wait_for_all_of_a_long_shortcut() {
    let mut run = Run::new();
    for scan in [scan::EQUALS, 0x1E, scan::SPACE] {
        run.tap(scan);
    }
    let lookup = run.jobs.remove(0);
    let typing = run
        .session
        .lookup_answer(lookup.ticket, &long_shortcut(), now(), run.ms)
        .unwrap();
    let started = run.ms;
    run.got.clear();
    run.tap(0x23);
    for ms in [400, 600] {
        run.ms = started + ms;
        let job = run.session.tick(run.ms);
        run.jobs.extend(job);
    }
    run.tap(0x17);
    assert_eq!(run.got, [], "typed into the middle of the text");
    assert_eq!(run.session.live(), typing.ticket);
}

/// The key waiting since the lookup must not cut the time short.
#[test]
fn a_long_shortcut_has_its_time_even_if_a_key_already_waits() {
    let mut run = Run::new();
    for scan in [scan::EQUALS, 0x1E, scan::SPACE, 0x23] {
        run.tap(scan);
    }
    let lookup = run.jobs.remove(0);
    let typing = run
        .session
        .lookup_answer(lookup.ticket, &long_shortcut(), now(), run.ms)
        .unwrap();
    assert!(typing.deadline_ms - run.ms > 2 * Gate::LIMIT_MS);
}

#[test]
fn a_long_selection_has_time_to_be_typed() {
    let mut run = Run::new();
    run.event(scan::CTRL, true, Origin::Keyboard);
    run.tap(scan::LSHIFT);
    run.tap(scan::LSHIFT);
    run.event(scan::CTRL, false, Origin::Keyboard);
    let ask = run.jobs.remove(0);
    assert!(matches!(ask.work, Work::ReadSelection(_)));
    let typing = run
        .session
        .selection_answer(ask.ticket, &"hello ".repeat(800), run.ms)
        .unwrap();
    assert!(typing.deadline_ms - run.ms > 2 * Gate::LIMIT_MS);
}
