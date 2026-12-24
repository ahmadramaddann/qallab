//! Joins the engine to the key gate: what the keyboard hook does with each key,
//! and what the other threads are asked to do.
//!
//! Every job carries a ticket. A click, a change of window or a time limit
//! moves the ticket on, so a job that finishes late can no longer type.

use crate::engine::{Action, Engine, LayoutId, Query, Replacement};
use crate::gate::{Gate, Verdict};
use crate::keys::{KeyInput, scan};
use crate::shortcuts::{LocalTime, Shortcut};

/// Where a key event came from.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Origin {
    Keyboard,
    /// A held key that we are sending on.
    Replay,
    /// A key we typed ourselves.
    Own,
    /// A key another program sent.
    Other,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Work {
    /// Type this, but only while [`Session::live`] is still the job's ticket.
    Replace(Replacement),
    /// First send `lift`, the releases of keys still held, then type this in
    /// pieces, only while [`Session::live`] is still the job's ticket.
    Paste {
        replacement: Replacement,
        lift: Vec<KeyInput>,
    },
    /// Send these keys on, then report [`Session::done`].
    Replay(Vec<KeyInput>),
    /// Read the shortcuts, then call [`Session::lookup_answer`].
    Lookup,
    /// Read the selection, then call [`Session::selection_answer`].
    /// Send these releases, then read the selected text.
    ReadSelection(Vec<KeyInput>),
    /// Show that Qallap was paused or resumed.
    Paused(bool),
    /// Send a key that does nothing: a paste key was swallowed, and without it
    /// Windows would see Alt or Alt+Shift pressed alone.
    Mask,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Job {
    pub ticket: u64,
    /// After this time the keyboard has been released and it is too late.
    pub deadline_ms: u64,
    pub work: Work,
}

#[derive(Debug)]
pub struct Session {
    engine: Engine,
    gate: Gate,
    ticket: u64,
    busy: bool,
    /// The job was given up and the held keys are being sent on.
    releasing: bool,
    query: Option<Query>,
    /// The ticket of held keys that are on their way back. The gate stays
    /// closed until they are in, or newer keys would pass them.
    replaying: Option<u64>,
    /// A replacement, lookup or selection has not answered yet.
    working: bool,
}

impl Session {
    /// A job that keeps keys waiting this long is given up while there is
    /// still time to send them on ahead of newer ones.
    pub const GIVE_UP_MS: u64 = 350;

    /// The extra time a paste, or a long replacement, gets for each character
    /// erased or typed.
    const MS_PER_CHAR: u64 = 3;

    /// A replacement of more characters than this gets that extra time.
    const SHORT_CHARS: usize = 100;

    pub fn new(engine: Engine) -> Self {
        Self {
            engine,
            gate: Gate::new(),
            ticket: 0,
            busy: false,
            releasing: false,
            query: None,
            replaying: None,
            working: false,
        }
    }

    pub fn engine_mut(&mut self) -> &mut Engine {
        &mut self.engine
    }

    /// Whether a job is running and keys may be held.
    pub fn busy(&self) -> bool {
        self.busy
    }

    /// Forgets which keys are down, for when releases may have been missed.
    pub fn release_all(&mut self) {
        self.engine.release_all();
        self.gate.forget_down();
    }

    /// Whether keys lifted for a paste are still held on the keyboard.
    pub fn has_lifted(&self) -> bool {
        self.gate.has_lifted()
    }

    /// For when releases may have been made where we cannot see them, in an
    /// administrator window: the lifted keys are not pressed again.
    pub fn forget_lifted(&mut self) {
        self.gate.forget_lifted();
    }

    /// The ticket of the only job still allowed to type.
    pub fn live(&self) -> u64 {
        self.ticket
    }

    /// One key event from the hook. [`Verdict::Hold`] means swallow it.
    pub fn key(
        &mut self,
        k: KeyInput,
        origin: Origin,
        layout: Option<LayoutId>,
    ) -> (Verdict, Option<Job>) {
        match origin {
            Origin::Own => return (Verdict::Pass, None),
            Origin::Other => {
                let job = self.interrupt(k.time_ms);
                return (Verdict::Pass, job);
            }
            Origin::Replay => {
                if self.gate.replayed(&k) == Verdict::Hold {
                    return (Verdict::Hold, None);
                }
            }
            Origin::Keyboard => {
                if self.busy && self.gate.expired(k.time_ms) {
                    let mut held = self.give_up();
                    if !held.is_empty() {
                        // Passing this key now would put it ahead of the others.
                        held.push(k);
                        let job = self.job(k.time_ms, Work::Replay(held));
                        return (Verdict::Hold, Some(job));
                    }
                }
                if self.gate.observe(&k) == Verdict::Hold {
                    return (Verdict::Hold, None);
                }
            }
        }
        if self.owes_press(k, origin) {
            self.gate.press_again(k);
            // A replay on its way takes them when it is done; otherwise now.
            let job = (!self.busy)
                .then(|| {
                    self.busy = true;
                    self.releasing = false;
                    self.ticket += 1;
                    self.finish(k.time_ms)
                })
                .flatten();
            return (Verdict::Hold, job);
        }
        if let Some(id) = layout {
            self.engine.set_layout(id);
        }
        let mut job = self
            .engine
            .key(k)
            .map(|action| self.start(action, k.time_ms));
        if self.engine.silent_paste() {
            job = Some(self.job(k.time_ms, Work::Mask));
        }
        let verdict = if self.engine.consumed() {
            Verdict::Hold
        } else {
            Verdict::Pass
        };
        (verdict, job)
    }

    /// A click, a change of window or anything else that makes the remembered
    /// text unreliable. Cancels a job and sends on whatever was held.
    pub fn interrupt(&mut self, now_ms: u64) -> Option<Job> {
        self.cancel();
        if !self.busy {
            return None;
        }
        self.finish(now_ms)
    }

    /// The job with this ticket is finished.
    pub fn done(&mut self, ticket: u64, now_ms: u64) -> Option<Job> {
        // Its own ticket counts even after an interruption: the keys were sent.
        if self.replaying == Some(ticket) {
            self.replaying = None;
            self.gate.all_returned();
            // A job that one of those keys started sends the rest when done.
            return (!self.working).then(|| self.finish(now_ms)).flatten();
        }
        if !self.current(ticket) {
            return None;
        }
        self.finish(now_ms)
    }

    /// The job with this ticket could not be carried out, so what the engine
    /// remembers no longer matches what is on screen.
    pub fn abandon(&mut self, ticket: u64, now_ms: u64) -> Option<Job> {
        if !self.current(ticket) {
            return None;
        }
        self.interrupt(now_ms)
    }

    pub fn lookup_answer(
        &mut self,
        ticket: u64,
        list: &[Shortcut],
        now: LocalTime,
        now_ms: u64,
    ) -> Option<Job> {
        if !self.current(ticket) {
            return None;
        }
        let action = self
            .query
            .take()
            .and_then(|query| self.engine.expand(query, list, now));
        match action {
            Some(action) => Some(self.start(action, now_ms)),
            None => self.finish(now_ms),
        }
    }

    pub fn selection_answer(&mut self, ticket: u64, text: &str, now_ms: u64) -> Option<Job> {
        if !self.current(ticket) {
            return None;
        }
        match self.engine.selection(text) {
            Some(action) => Some(self.start(action, now_ms)),
            None => self.finish(now_ms),
        }
    }

    /// Call often while a job is running: releases the keyboard when a time
    /// limit has passed.
    pub fn tick(&mut self, now_ms: u64) -> Option<Job> {
        if !self.busy {
            return None;
        }
        if self.gate.expired(now_ms) {
            let held = self.give_up();
            return (!held.is_empty()).then(|| self.job(now_ms, Work::Replay(held)));
        }
        // As much sooner than the job's own limit as `GIVE_UP_MS` is.
        let margin = Gate::LIMIT_MS - Self::GIVE_UP_MS;
        let give_up_ms = self.gate.limit_ms().saturating_sub(margin);
        if !self.releasing && self.gate.kept_waiting(give_up_ms, now_ms) {
            // The gate stays closed, so newer keys queue behind these.
            self.releasing = true;
            self.cancel();
            return self.finish(now_ms);
        }
        None
    }

    /// Whether a key other than Qallap's own is about to reach the program
    /// while it still believes the lifted keys are up.
    fn owes_press(&self, k: KeyInput, origin: Origin) -> bool {
        k.down
            && k.modifier().is_none()
            && k.scan != scan::ALTGR_CTRL
            && self.gate.has_lifted()
            // A replayed key with nothing to flush the queue passes as it is.
            && (origin == Origin::Keyboard || self.busy)
            && !self.engine.would_take(k)
    }

    fn current(&self, ticket: u64) -> bool {
        self.busy && ticket == self.ticket
    }

    fn start(&mut self, action: Action, now_ms: u64) -> Job {
        let mut limit_ms = None;
        let work = match action {
            // Nothing is replaced, so nothing needs holding.
            Action::Paused(paused) => return self.job(now_ms, Work::Paused(paused)),
            Action::Replace(replacement) => {
                if characters(&replacement) > Self::SHORT_CHARS {
                    limit_ms = Some(Self::long_limit_ms(&replacement));
                }
                Work::Replace(replacement)
            }
            Action::Paste(replacement) => {
                limit_ms = Some(Self::long_limit_ms(&replacement));
                Work::Paste {
                    replacement,
                    lift: self.gate.lift(),
                }
            }
            Action::Lookup(query) => {
                self.query = Some(query);
                Work::Lookup
            }
            Action::ReadSelection => Work::ReadSelection(self.gate.lift()),
        };
        self.ticket += 1;
        self.busy = true;
        self.working = true;
        self.releasing = false;
        match limit_ms {
            // Keys pressed meanwhile wait for the whole item.
            Some(limit_ms) => self.gate.extend_for(now_ms, limit_ms),
            None => self.gate.close(now_ms),
        }
        self.job(now_ms, work)
    }

    fn long_limit_ms(replacement: &Replacement) -> u64 {
        Gate::LIMIT_MS + Self::MS_PER_CHAR * characters(replacement) as u64
    }

    /// Sends on the held keys, or opens the gate if there are none.
    fn finish(&mut self, now_ms: u64) -> Option<Job> {
        self.working = false;
        if self.replaying.is_some() {
            return None; // [`done`](Self::done) comes back here.
        }
        let held = self.gate.drain();
        if held.is_empty() {
            self.gate.open();
            self.busy = false;
            return None;
        }
        self.replaying = Some(self.ticket);
        Some(self.job(now_ms, Work::Replay(held)))
    }

    /// Stops waiting for the job and opens the gate. Returns the held keys.
    fn give_up(&mut self) -> Vec<KeyInput> {
        let held = self.gate.drain();
        self.gate.open();
        self.busy = false;
        self.working = false;
        self.replaying = None;
        self.cancel();
        held
    }

    /// Makes any job still running too late to type.
    fn cancel(&mut self) {
        self.engine.reset();
        self.query = None;
        self.ticket += 1;
    }

    fn job(&self, now_ms: u64, work: Work) -> Job {
        Job {
            ticket: self.ticket,
            deadline_ms: self.gate.deadline().unwrap_or(now_ms + Gate::LIMIT_MS),
            work,
        }
    }
}

/// How many keys it takes to erase the old text and type the new.
fn characters(replacement: &Replacement) -> usize {
    replacement.erase + replacement.text.chars().count()
}
