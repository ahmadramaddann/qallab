//! Qallab (قلّاب): fixes text typed in the wrong keyboard layout.
//!
//! Every decision is made in `qallab-core`. This program only connects those
//! decisions to Windows. It uses no network API of any kind.
#![cfg_attr(windows, windows_subsystem = "windows")]
// The parts that need no Windows calls are also built and tested elsewhere.
#![cfg_attr(not(windows), allow(dead_code))]

mod clipboard;
mod focus;
mod layouts;
mod paths;
mod selection;
mod send;
mod strings;

#[cfg(not(windows))]
fn main() {
    println!("Qallab runs on Windows only");
}
