//! The two threads that do whatever is too slow for the keyboard hook.
//!
//! Typing has a thread of its own, so that a program slow to answer about its
//! selection or password field never delays held keys.

use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::mpsc::Receiver;
use std::sync::{Arc, Mutex};
use std::thread::sleep;
use std::time::Duration;

use qallap_core::session::{Job, Work};
use qallap_core::shortcuts::{LocalTime, parse_shortcuts};
use windows::Win32::System::Com::{COINIT_MULTITHREADED, CoInitializeEx};
use windows::Win32::System::SystemInformation::GetLocalTime;

use crate::hook::{HookSender, ToHook};
use crate::{focus, layouts, paths, selection, send, util};

pub struct TypistJob {
    pub job: Job,
    /// The window that had the keyboard when the job was made.
    pub window: isize,
}

pub enum WorkerJob {
    Classify {
        seq: u64,
        window: isize,
        /// Time for a click or Tab to move the focus first.
        delay_ms: u64,
    },
    Lookup {
        ticket: u64,
    },
    ReadSelection {
        ticket: u64,
    },
}

pub fn typist(jobs: Receiver<TypistJob>, hook: HookSender, live: Arc<AtomicU64>) {
    for TypistJob { job, window } in jobs {
        let ticket = job.ticket;
        match job.work {
            Work::Replace(replacement) => {
                // A click, a change of window or the time limit moves `live`
                // on: typing now would erase the wrong text.
                let in_time = live.load(Ordering::SeqCst) == ticket
                    && util::now_ms() <= job.deadline_ms
                    && util::foreground() == window;
                if !in_time {
                    hook.send(ToHook::Abandon { ticket });
                    continue;
                }
                send::replace(&replacement);
                if let Some(layout) = replacement.layout {
                    layouts::switch_to(layout);
                    // Held keys must arrive after the switch.
                    for _ in 0..20 {
                        if layouts::current() == Some(layout) {
                            break;
                        }
                        sleep(Duration::from_millis(10));
                    }
                }
                hook.send(ToHook::Done { ticket });
            }
            Work::Paste { replacement, lift } => {
                // Asked before each piece, so that a click or a change of
                // window stops a long item part-way.
                let still_wanted = || {
                    live.load(Ordering::SeqCst) == ticket
                        && util::now_ms() <= job.deadline_ms
                        && util::foreground() == window
                };
                let typed = send::plan_paste(&lift, &replacement).iter().all(|piece| {
                    let wanted = still_wanted();
                    if wanted {
                        send::send(piece, send::TAG_OWN);
                    }
                    wanted
                });
                hook.send(if typed {
                    ToHook::Done { ticket }
                } else {
                    ToHook::Abandon { ticket }
                });
            }
            // Held keys are sent even when out of date: they must not be lost.
            Work::Replay(keys) => {
                send::replay(&keys);
                hook.send(ToHook::Done { ticket });
            }
            Work::Mask => send::send(&send::plan_mask(), send::TAG_OWN),
            Work::Lookup | Work::ReadSelection | Work::Paused(_) => {}
        }
    }
}

pub fn worker(jobs: Receiver<WorkerJob>, hook: HookSender, ignore: Arc<Mutex<Vec<String>>>) {
    // SAFETY: called once on this thread. If it fails, accessibility calls
    // fail later and are treated as "unknown".
    let _ = unsafe { CoInitializeEx(None, COINIT_MULTITHREADED) };
    let mut next = None;
    while let Some(mut job) = next.take().or_else(|| jobs.recv().ok()) {
        // Only the newest question about the focus is worth answering.
        if matches!(job, WorkerJob::Classify { .. }) {
            while let Ok(later) = jobs.try_recv() {
                if matches!(later, WorkerJob::Classify { .. }) {
                    job = later;
                } else {
                    next = Some(later);
                    break;
                }
            }
        }
        match job {
            WorkerJob::Classify {
                seq,
                window,
                delay_ms,
            } => {
                sleep(Duration::from_millis(delay_ms));
                let ignore = ignore.lock().map(|list| list.clone()).unwrap_or_default();
                let field = focus::classify(window, &ignore);
                hook.send(ToHook::Classified { seq, field });
            }
            WorkerJob::Lookup { ticket } => {
                // A missing or broken file gives no shortcuts, nothing more.
                let list = paths::data_dir()
                    .and_then(|dir| paths::read_limited(&dir.join(paths::SHORTCUTS_FILE)))
                    .map(|text| parse_shortcuts(&text))
                    .unwrap_or_default();
                hook.send(ToHook::Lookup {
                    ticket,
                    list,
                    now: local_time(),
                });
            }
            WorkerJob::ReadSelection { ticket } => {
                let text = selection::read_selection().unwrap_or_default();
                hook.send(ToHook::Selection { ticket, text });
            }
        }
    }
}

pub fn local_time() -> LocalTime {
    // SAFETY: no arguments.
    let now = unsafe { GetLocalTime() };
    LocalTime {
        year: now.wYear,
        month: now.wMonth as u8,
        day: now.wDay as u8,
        hour: now.wHour as u8,
        minute: now.wMinute as u8,
    }
}
