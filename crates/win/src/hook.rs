//! The thread that owns the engine and watches the keyboard and mouse.
//!
//! Windows silently removes a slow hook, so this thread only decides, in
//! memory. Everything slow is done by the other threads, which answer with a
//! [`ToHook`] message.

use std::cell::RefCell;
use std::sync::Arc;
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::mpsc::{Receiver, Sender};

use qallap_core::engine::{Engine, Field, Layouts, Options};
use qallap_core::gate::Verdict;
use qallap_core::keys::{KeyInput, scan};
use qallap_core::session::{Job, Origin, Session, Work};
use qallap_core::shortcuts::{LocalTime, Shortcut};
use windows::Win32::Foundation::{HINSTANCE, HWND, LPARAM, LRESULT, WPARAM};
use windows::Win32::System::LibraryLoader::GetModuleHandleW;
use windows::Win32::System::SystemInformation::GetTickCount;
use windows::Win32::UI::Accessibility::{HWINEVENTHOOK, SetWinEventHook, UnhookWinEvent};
use windows::Win32::UI::Input::KeyboardAndMouse::{
    GetKeyState, GetLastInputInfo, LASTINPUTINFO, VK_CANCEL, VK_CAPITAL,
};
use windows::Win32::UI::WindowsAndMessaging::{
    CallNextHookEx, DispatchMessageW, EVENT_OBJECT_FOCUS, EVENT_SYSTEM_DESKTOPSWITCH,
    EVENT_SYSTEM_FOREGROUND, GetMessageW, HC_ACTION, HHOOK, KBDLLHOOKSTRUCT, KillTimer,
    LLKHF_EXTENDED, LLKHF_INJECTED, LLKHF_UP, MSG, PostMessageW, PostThreadMessageW, SetTimer,
    SetWindowsHookExW, TranslateMessage, UnhookWindowsHookEx, WH_KEYBOARD_LL, WH_MOUSE_LL,
    WINEVENT_OUTOFCONTEXT, WINEVENT_SKIPOWNPROCESS, WM_APP, WM_LBUTTONDOWN, WM_MBUTTONDOWN,
    WM_RBUTTONDOWN, WM_TIMER, WM_XBUTTONDOWN,
};

use crate::focus::hook_is_dead;
use crate::tray::WM_APP_PAUSED;
use crate::worker::{TypistJob, WorkerJob};
use crate::{layouts, send, util};

/// How often the time limit on held keys is checked while a job runs.
const TICK_MS: u32 = 50;
/// How often the hooks are checked.
const HEALTH_MS: u32 = 5_000;

pub struct Config {
    pub options: Options,
    pub layouts: Option<Layouts>,
}

pub enum ToHook {
    Done {
        ticket: u64,
    },
    /// A replacement was not typed.
    Abandon {
        ticket: u64,
    },
    Lookup {
        ticket: u64,
        list: Vec<Shortcut>,
        now: LocalTime,
    },
    Selection {
        ticket: u64,
        text: String,
    },
    Classified {
        seq: u64,
        field: Field,
    },
    Configure(Box<Config>),
    /// Something was copied to the clipboard.
    Copied(String),
    /// Empty the paste history.
    ClearClips,
    TogglePause,
    /// Releases may have been missed: lock, sleep.
    ReleaseAll,
    Quit,
}

#[derive(Clone)]
pub struct HookSender {
    pub messages: Sender<ToHook>,
    /// The hook thread, to be woken.
    pub thread: u32,
}

impl HookSender {
    pub fn send(&self, message: ToHook) {
        if self.messages.send(message).is_ok() {
            // SAFETY: a message with no pointers to our own thread.
            let _ = unsafe { PostThreadMessageW(self.thread, WM_APP, WPARAM(0), LPARAM(0)) };
        }
    }
}

/// What the hook thread needs from the rest of the program.
pub struct Links {
    pub typist: Sender<TypistJob>,
    pub worker: Sender<WorkerJob>,
    pub tray: isize,
    pub live: Arc<AtomicU64>,
}

struct State {
    session: Session,
    links: Links,
    /// The key Windows means when it reports Break.
    break_key: u16,
    classify_seq: u64,
    keyboard: HHOOK,
    mouse: HHOOK,
    /// When either hook last heard anything (Windows tick count).
    last_seen: u32,
    tick_timer: usize,
    last_focus: (isize, i32, i32),
}

thread_local! {
    static STATE: RefCell<Option<State>> = const { RefCell::new(None) };
}

/// Runs `f` on the state, unless we are already inside it.
fn with<R>(f: impl FnOnce(&mut State) -> R) -> Option<R> {
    STATE.with(|state| state.try_borrow_mut().ok()?.as_mut().map(f))
}

fn install(keyboard_hook: bool) -> windows::core::Result<HHOOK> {
    // SAFETY: the procedures have the required signatures and live as long as
    // the program.
    unsafe {
        let module = HINSTANCE(GetModuleHandleW(None)?.0);
        if keyboard_hook {
            SetWindowsHookExW(WH_KEYBOARD_LL, Some(keyboard_proc), Some(module), 0)
        } else {
            SetWindowsHookExW(WH_MOUSE_LL, Some(mouse_proc), Some(module), 0)
        }
    }
}

unsafe extern "system" fn keyboard_proc(code: i32, wparam: WPARAM, lparam: LPARAM) -> LRESULT {
    if code == HC_ACTION as i32 {
        // SAFETY: for HC_ACTION, lparam points to this structure.
        let event = unsafe { *(lparam.0 as *const KBDLLHOOKSTRUCT) };
        if with(|state| state.key(event)) == Some(Verdict::Hold) {
            return LRESULT(1);
        }
    }
    // SAFETY: passing on what we were given.
    unsafe { CallNextHookEx(None, code, wparam, lparam) }
}

unsafe extern "system" fn mouse_proc(code: i32, wparam: WPARAM, lparam: LPARAM) -> LRESULT {
    if code == HC_ACTION as i32 {
        with(|state| state.mouse_event(wparam.0 as u32));
    }
    // SAFETY: passing on what we were given.
    unsafe { CallNextHookEx(None, code, wparam, lparam) }
}

unsafe extern "system" fn event_proc(
    _hook: HWINEVENTHOOK,
    event: u32,
    window: HWND,
    object: i32,
    child: i32,
    _thread: u32,
    _time: u32,
) {
    with(|state| state.focus_event(event, window.0 as isize, object, child));
}

impl State {
    fn key(&mut self, event: KBDLLHOOKSTRUCT) -> Verdict {
        // SAFETY: no arguments.
        self.last_seen = unsafe { GetTickCount() };
        let injected = event.flags.0 & LLKHF_INJECTED.0 != 0;
        let origin = match event.dwExtraInfo {
            _ if !injected => Origin::Keyboard,
            send::TAG_OWN => Origin::Own,
            send::TAG_REPLAY => Origin::Replay,
            _ => Origin::Other,
        };
        let mut code = event.scanCode as u16;
        let mut extended = event.flags.0 & LLKHF_EXTENDED.0 != 0;
        // Ctrl with Pause or Scroll Lock arrives as Break.
        if event.vkCode == u32::from(VK_CANCEL.0) {
            code = self.break_key;
            extended = false;
        }
        // Some special buttons have no scan code and cannot be replayed.
        if code == 0 && origin == Origin::Keyboard {
            return Verdict::Pass;
        }
        let down = event.flags.0 & LLKHF_UP.0 == 0;
        let typed = matches!(origin, Origin::Keyboard | Origin::Replay);
        let key = KeyInput {
            scan: code,
            extended,
            down,
            caps: caps_lock(),
            time_ms: util::now_ms(),
        };
        let layout = (down && typed).then(layouts::current).flatten();
        let (verdict, job) = self.session.key(key, origin, layout);
        self.dispatch(job);
        if verdict == Verdict::Pass && down && typed && !extended {
            // These usually move to another field.
            if code == scan::TAB || code == scan::ENTER {
                self.reclassify(50);
            }
        }
        verdict
    }

    fn mouse_event(&mut self, message: u32) {
        // SAFETY: no arguments.
        self.last_seen = unsafe { GetTickCount() };
        if matches!(
            message,
            WM_LBUTTONDOWN | WM_RBUTTONDOWN | WM_MBUTTONDOWN | WM_XBUTTONDOWN
        ) {
            // A copy still waiting to be looked at came from before this click.
            self.session.engine_mut().drop_waiting_copy();
            let job = self.session.interrupt(util::now_ms());
            self.dispatch(job);
            self.reclassify(50);
        }
    }

    fn focus_event(&mut self, event: u32, window: isize, object: i32, child: i32) {
        if event == EVENT_SYSTEM_DESKTOPSWITCH {
            self.handle(ToHook::ReleaseAll);
            return;
        }
        if event == EVENT_OBJECT_FOCUS && self.last_focus == (window, object, child) {
            return;
        }
        self.last_focus = (window, object, child);
        let job = self.session.interrupt(util::now_ms());
        if event == EVENT_SYSTEM_FOREGROUND {
            self.session.engine_mut().drop_waiting_copy();
            // Releases made in an administrator window are never seen.
            if util::is_elevated(window) {
                self.session.forget_lifted();
            }
            // Keys lifted for a paste read as up although they are held.
            if !self.session.has_lifted() && util::no_modifier_down() {
                self.session.release_all();
            }
        }
        self.dispatch(job);
        self.reclassify(0);
    }

    /// Asks what now has the keyboard. Until answered, nothing is replaced.
    fn reclassify(&mut self, delay_ms: u64) {
        self.session.engine_mut().focus(Field::Pending);
        self.classify_seq += 1;
        let _ = self.links.worker.send(WorkerJob::Classify {
            seq: self.classify_seq,
            window: util::foreground(),
            delay_ms,
        });
    }

    fn handle(&mut self, message: ToHook) {
        let now = util::now_ms();
        let job = match message {
            ToHook::Done { ticket } => self.session.done(ticket, now),
            ToHook::Abandon { ticket } => self.session.abandon(ticket, now),
            ToHook::Lookup {
                ticket,
                list,
                now: local,
            } => self.session.lookup_answer(ticket, &list, local, now),
            ToHook::Selection { ticket, text } => self.session.selection_answer(ticket, &text, now),
            ToHook::Classified { seq, field } => {
                if seq == self.classify_seq {
                    self.session.engine_mut().focus(field);
                }
                None
            }
            ToHook::Configure(config) => {
                self.break_key = break_key(&config.options);
                let engine = self.session.engine_mut();
                engine.set_options(config.options);
                engine.set_layouts(config.layouts);
                None
            }
            ToHook::Copied(text) => {
                self.session.engine_mut().copied(&text);
                None
            }
            ToHook::ClearClips => {
                self.session.engine_mut().clear_clips();
                None
            }
            ToHook::TogglePause => {
                let paused = self.session.engine_mut().toggle_pause();
                self.show_paused(paused);
                None
            }
            ToHook::ReleaseAll => {
                let job = self.session.interrupt(now);
                self.session.release_all();
                job
            }
            ToHook::Quit => None,
        };
        self.dispatch(job);
    }

    fn show_paused(&self, paused: bool) {
        // SAFETY: a message with no pointers.
        let _ = unsafe {
            PostMessageW(
                Some(util::handle(self.links.tray)),
                WM_APP_PAUSED,
                WPARAM(usize::from(paused)),
                LPARAM(0),
            )
        };
    }

    fn dispatch(&mut self, job: Option<Job>) {
        // Published before the job is queued, so it is not seen as stale.
        self.links.live.store(self.session.live(), Ordering::SeqCst);
        if let Some(job) = job {
            match job.work {
                Work::Paused(paused) => self.show_paused(paused),
                Work::Replace(_) | Work::Paste { .. } | Work::Replay(_) | Work::Mask => {
                    let window = util::foreground();
                    let _ = self.links.typist.send(TypistJob { job, window });
                }
                Work::Lookup => {
                    let ticket = job.ticket;
                    let _ = self.links.worker.send(WorkerJob::Lookup { ticket });
                }
                Work::ReadSelection(lift) => {
                    let ticket = job.ticket;
                    let window = util::foreground();
                    let job = WorkerJob::ReadSelection {
                        ticket,
                        window,
                        lift,
                    };
                    let _ = self.links.worker.send(job);
                }
            }
        }
        self.set_tick_timer();
    }

    fn set_tick_timer(&mut self) {
        let wanted = self.session.busy();
        // SAFETY: a thread timer with no callback.
        unsafe {
            if wanted && self.tick_timer == 0 {
                self.tick_timer = SetTimer(None, 0, TICK_MS, None);
            } else if !wanted && self.tick_timer != 0 {
                let _ = KillTimer(None, self.tick_timer);
                self.tick_timer = 0;
            }
        }
    }

    fn tick(&mut self) {
        let job = self.session.tick(util::now_ms());
        self.dispatch(job);
    }

    fn check_hooks(&mut self) {
        let mut info = LASTINPUTINFO {
            cbSize: size_of::<LASTINPUTINFO>() as u32,
            dwTime: 0,
        };
        // SAFETY: `info` is valid and its size is set.
        if !unsafe { GetLastInputInfo(&mut info) }.as_bool()
            || !hook_is_dead(info.dwTime, self.last_seen)
        {
            return;
        }
        // SAFETY: the handles came from `install`.
        unsafe {
            let _ = UnhookWindowsHookEx(self.keyboard);
            let _ = UnhookWindowsHookEx(self.mouse);
        }
        if let (Ok(keyboard), Ok(mouse)) = (install(true), install(false)) {
            self.keyboard = keyboard;
            self.mouse = mouse;
        }
        self.last_seen = info.dwTime;
        self.handle(ToHook::ReleaseAll);
    }
}

/// Pause if a gesture uses it, else Scroll Lock.
fn break_key(options: &Options) -> u16 {
    [Some(options.trigger), options.selection]
        .into_iter()
        .filter_map(|trigger| trigger?.scan())
        .find(|&scan| scan == 0x45)
        .unwrap_or(0x46)
}

fn caps_lock() -> bool {
    // The first call brings this thread's view of the keyboard up to date.
    // SAFETY: no pointers.
    unsafe {
        let _ = GetKeyState(0);
        GetKeyState(i32::from(VK_CAPITAL.0)) & 1 != 0
    }
}

/// Watches the keyboard until told to quit. The message queue of this thread
/// must already exist.
pub fn run(messages: Receiver<ToHook>, links: Links) -> windows::core::Result<()> {
    let mut state = State {
        session: Session::new(Engine::new(Options::default(), None)),
        links,
        break_key: break_key(&Options::default()),
        classify_seq: 0,
        keyboard: install(true)?,
        mouse: install(false)?,
        // SAFETY: no arguments.
        last_seen: unsafe { GetTickCount() },
        tick_timer: 0,
        last_focus: (0, 0, 0),
    };
    state.reclassify(0);
    STATE.with(|cell| *cell.borrow_mut() = Some(state));

    // SAFETY: out-of-context hooks are delivered through this message loop.
    let events = unsafe {
        let flags = WINEVENT_OUTOFCONTEXT | WINEVENT_SKIPOWNPROCESS;
        [
            EVENT_SYSTEM_FOREGROUND,
            EVENT_OBJECT_FOCUS,
            EVENT_SYSTEM_DESKTOPSWITCH,
        ]
        .map(|event| SetWinEventHook(event, event, None, Some(event_proc), 0, 0, flags))
    };
    // SAFETY: a thread timer with no callback.
    let health = unsafe { SetTimer(None, 0, HEALTH_MS, None) };

    let mut message = MSG::default();
    'running: loop {
        // Also picks up anything sent before this loop started.
        for incoming in messages.try_iter() {
            if matches!(incoming, ToHook::Quit) {
                break 'running;
            }
            with(|state| state.handle(incoming));
        }
        // SAFETY: `message` is valid for the call.
        if unsafe { GetMessageW(&mut message, None, 0, 0) }.0 <= 0 {
            break;
        }
        if message.message == WM_TIMER && message.hwnd.is_invalid() {
            with(|state| {
                if message.wParam.0 == health {
                    state.check_hooks();
                } else if message.wParam.0 == state.tick_timer {
                    state.tick();
                }
            });
        } else if message.message != WM_APP {
            // SAFETY: a message just received.
            unsafe {
                let _ = TranslateMessage(&message);
                DispatchMessageW(&message);
            }
        }
    }

    // SAFETY: handles from the calls above.
    unsafe {
        for event in events {
            let _ = UnhookWinEvent(event);
        }
        with(|state| {
            let _ = UnhookWindowsHookEx(state.keyboard);
            let _ = UnhookWindowsHookEx(state.mouse);
        });
    }
    Ok(())
}
