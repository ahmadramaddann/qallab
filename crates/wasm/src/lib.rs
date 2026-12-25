//! `core`'s [`Session`](qallap_core::session::Session) behind plain functions
//! that take and return numbers, for the GNOME extension to call.
//!
//! Every function that can lead to a job empties the buffer first and leaves at
//! most one job in it; `door.rs` describes its form. Times are in milliseconds.

use std::cell::RefCell;

use door::Door;
use qallap_core::shortcuts::LocalTime;

mod door;
mod keymap;
mod tables;

thread_local! {
    static DOOR: RefCell<Option<Door>> = const { RefCell::new(None) };
}

/// Runs `f` on the door. Without one this panics, which JavaScript sees as an
/// error and stops.
fn with<T>(f: impl FnOnce(&mut Door) -> T) -> T {
    DOOR.with_borrow_mut(|door| f(door.as_mut().expect("qallap_new was not called")))
}

/// Starts again with this pair of layouts. Returns 0 if they cannot be used.
#[unsafe(no_mangle)]
pub extern "C" fn qallap_new(a: u32, b: u32) -> u32 {
    let door = Door::new(a, b);
    let made = door.is_some();
    DOOR.set(door);
    made.into()
}

/// Returns 0 to pass the key on, 1 to hold it, 2 to type the job's text instead.
#[unsafe(no_mangle)]
pub extern "C" fn qallap_key(
    code: u32,
    down: u32,
    caps: u32,
    ms: f64,
    origin: u32,
    layout: u32,
) -> u32 {
    with(|door| door.key(code, down != 0, caps != 0, ms, origin, layout))
}

#[unsafe(no_mangle)]
pub extern "C" fn qallap_field(kind: u32) {
    with(|door| door.field(kind));
}

#[unsafe(no_mangle)]
pub extern "C" fn qallap_interrupt(ms: f64) {
    with(|door| door.interrupt(ms));
}

#[unsafe(no_mangle)]
pub extern "C" fn qallap_tick(ms: f64) {
    with(|door| door.tick(ms));
}

#[unsafe(no_mangle)]
pub extern "C" fn qallap_done(ticket: u32, ms: f64) {
    with(|door| door.done(ticket, ms));
}

#[unsafe(no_mangle)]
pub extern "C" fn qallap_abandon(ticket: u32, ms: f64) {
    with(|door| door.abandon(ticket, ms));
}

thread_local! {
    static TEXT: RefCell<Vec<u8>> = const { RefCell::new(Vec::new()) };
}

/// Makes room for `length` bytes of UTF-8 to be handed to the next call that
/// reads text, and returns where to write them.
#[unsafe(no_mangle)]
pub extern "C" fn qallap_text(length: usize) -> *mut u8 {
    TEXT.with_borrow_mut(|text| {
        text.clear();
        text.resize(length, 0);
        text.as_mut_ptr()
    })
}

/// Answers job `ticket` with the selected text written at [`qallap_text`].
#[unsafe(no_mangle)]
pub extern "C" fn qallap_selection(ticket: u32, ms: f64) {
    let bytes = TEXT.take();
    let text = String::from_utf8_lossy(&bytes);
    with(|door| door.selection(ticket, &text, ms));
}

/// Answers job `ticket` with the shortcuts file written at [`qallap_text`], or,
/// with `found` 0, says there is none.
#[unsafe(no_mangle)]
pub extern "C" fn qallap_lookup(
    ticket: u32,
    found: u32,
    year: u32,
    month: u32,
    day: u32,
    hour: u32,
    minute: u32,
    ms: f64,
) {
    let bytes = TEXT.take();
    let file = (found != 0).then(|| String::from_utf8_lossy(&bytes));
    let time = LocalTime {
        year: year as u16,
        month: month as u8,
        day: day as u8,
        hour: hour as u8,
        minute: minute as u8,
    };
    with(|door| door.lookup(ticket, file.as_deref(), time, ms));
}

#[unsafe(no_mangle)]
pub extern "C" fn qallap_release_all() {
    with(Door::release_all);
}

/// Returns 1 if now paused.
#[unsafe(no_mangle)]
pub extern "C" fn qallap_toggle_pause(ms: f64) -> u32 {
    with(|door| door.toggle_pause(ms)).into()
}

/// The ticket of the only job still allowed to type.
#[unsafe(no_mangle)]
pub extern "C" fn qallap_live() -> u32 {
    with(|door| door.live())
}

#[unsafe(no_mangle)]
pub extern "C" fn qallap_busy() -> u32 {
    with(|door| door.busy()).into()
}

#[unsafe(no_mangle)]
pub extern "C" fn qallap_out() -> *const u8 {
    with(|door| door.out().as_ptr())
}

#[unsafe(no_mangle)]
pub extern "C" fn qallap_out_len() -> usize {
    with(|door| door.out().len())
}
