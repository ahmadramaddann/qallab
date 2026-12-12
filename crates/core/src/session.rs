//! Joins the engine to the key gate: what the keyboard hook does with each key,
//! and what the other threads are asked to do.
//!
//! Every job carries a ticket. A click, a change of window or the time limit
//! moves the ticket on, so a job that finishes late can no longer type.

use crate::engine::{Action, Engine, LayoutId, Query, Replacement};
use crate::gate::{Gate, Verdict};
use crate::keys::KeyInput;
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
    /// Send these keys on, then report [`Session::done`].
    Replay(Vec<KeyInput>),
    /// Read the shortcuts, then call [`Session::lookup_answer`].
    Lookup,
    /// Read the selection, then call [`Session::selection_answer`].
    ReadSelection,
    /// Show that Qallab was paused or resumed.
    Paused(bool),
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
    query: Option<Query>,
}

impl Session {
    pub fn new(engine: Engine) -> Self {
        Self {
            engine,
            gate: Gate::new(),
            ticket: 0,
            busy: false,
            query: None,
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
        if let Some(id) = layout {
            self.engine.set_layout(id);
        }
        let job = self
            .engine
            .key(k)
            .map(|action| self.start(action, k.time_ms));
        (Verdict::Pass, job)
    }

    /// A click, a change of window or anything else that makes the remembered
    /// text unreliable. Cancels a job and sends on whatever was held.
    pub fn interrupt(&mut self, now_ms: u64) -> Option<Job> {
        self.engine.reset();
        self.query = None;
        if !self.busy {
            return None;
        }
        self.ticket += 1;
        self.finish(now_ms)
    }

    /// The job with this ticket is finished.
    pub fn done(&mut self, ticket: u64, now_ms: u64) -> Option<Job> {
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

    /// Call often while a job is running: releases the keyboard once the time
    /// limit has passed.
    pub fn tick(&mut self, now_ms: u64) -> Option<Job> {
        if !self.busy || !self.gate.expired(now_ms) {
            return None;
        }
        let held = self.give_up();
        (!held.is_empty()).then(|| self.job(now_ms, Work::Replay(held)))
    }

    fn current(&self, ticket: u64) -> bool {
        self.busy && ticket == self.ticket
    }

    fn start(&mut self, action: Action, now_ms: u64) -> Job {
        let work = match action {
            // Nothing is replaced, so nothing needs holding.
            Action::Paused(paused) => return self.job(now_ms, Work::Paused(paused)),
            Action::Replace(replacement) => Work::Replace(replacement),
            Action::Lookup(query) => {
                self.query = Some(query);
                Work::Lookup
            }
            Action::ReadSelection => Work::ReadSelection,
        };
        self.ticket += 1;
        self.busy = true;
        self.gate.close(now_ms);
        self.job(now_ms, work)
    }

    /// Sends on the held keys, or opens the gate if there are none.
    fn finish(&mut self, now_ms: u64) -> Option<Job> {
        let held = self.gate.drain();
        if held.is_empty() {
            self.gate.open();
            self.busy = false;
            return None;
        }
        Some(self.job(now_ms, Work::Replay(held)))
    }

    /// Stops waiting for the job and opens the gate. Returns the held keys.
    fn give_up(&mut self) -> Vec<KeyInput> {
        let held = self.gate.drain();
        self.gate.open();
        self.busy = false;
        self.query = None;
        self.ticket += 1;
        self.engine.reset();
        held
    }

    fn job(&self, now_ms: u64, work: Work) -> Job {
        Job {
            ticket: self.ticket,
            deadline_ms: now_ms + Gate::LIMIT_MS,
            work,
        }
    }
}
