//! Qallap (قلّاب): fixes text typed in the wrong keyboard layout.
//!
//! Every decision is made in `qallap-core`. This program only connects those
//! decisions to Windows. It uses no network API of any kind.
#![cfg_attr(windows, windows_subsystem = "windows")]
// The parts that need no Windows calls are also built and tested elsewhere.
#![cfg_attr(not(windows), allow(dead_code))]

mod clipboard;
mod focus;
#[cfg(windows)]
mod harden;
mod help;
#[cfg(windows)]
mod hook;
mod layouts;
mod paths;
#[cfg(test)]
#[path = "../res.rs"]
mod res;
mod selection;
mod send;
mod sticky;
mod strings;
#[cfg(windows)]
mod tray;
#[cfg(windows)]
mod util;
mod window;
#[cfg(windows)]
mod worker;

/// The key tables the core tests use, checked here against Windows itself.
#[cfg(all(test, windows))]
#[path = "../../core/tests/common/mod.rs"]
mod fixtures;

#[cfg(not(windows))]
fn main() {
    println!("Qallap runs on Windows only");
}

#[cfg(windows)]
fn main() -> windows::core::Result<()> {
    use std::sync::atomic::AtomicU64;
    use std::sync::mpsc::channel;
    use std::sync::{Arc, Mutex};
    use std::thread;

    use windows::Win32::Foundation::{ERROR_ALREADY_EXISTS, GetLastError};
    use windows::Win32::System::Threading::{CreateMutexW, GetCurrentThreadId};
    use windows::Win32::UI::WindowsAndMessaging::{MSG, PM_NOREMOVE, PeekMessageW};
    use windows::core::w;

    harden::apply();

    // Run by the installer, as the person installing, and nothing more.
    if paths::asks_to_start_with_windows(std::env::args()) {
        tray::set_start_with_windows(true);
        return Ok(());
    }

    if old_program_running() {
        return Ok(());
    }

    // One copy per signed-in user; the handle lives as long as the process.
    // SAFETY: a constant name.
    let _single = unsafe { CreateMutexW(None, false, w!(r"Local\Qallap")) }?;
    // SAFETY: read straight after the call that set it.
    if unsafe { GetLastError() } == ERROR_ALREADY_EXISTS {
        return Ok(());
    }

    if let (Some(old), Some(new)) = (paths::old_data_dir(), paths::data_dir()) {
        // If this fails the new folder starts with the examples; the old
        // files are still where they were.
        let _ = paths::migrate_data(&old, &new);
    }

    // Create this thread's message queue before anyone posts to it.
    let mut message = MSG::default();
    // SAFETY: `message` is valid; nothing is removed.
    let _ = unsafe { PeekMessageW(&mut message, None, 0, 0, PM_NOREMOVE) };

    let (to_hook, from_others) = channel();
    let sender = hook::HookSender {
        messages: to_hook,
        // SAFETY: no arguments.
        thread: unsafe { GetCurrentThreadId() },
    };
    let (typist, typist_jobs) = channel();
    let (worker, worker_jobs) = channel();
    let (ready, tray_window) = channel();
    let live = Arc::new(AtomicU64::new(0));
    let ignore = Arc::new(Mutex::new(Vec::new()));

    thread::spawn({
        let (sender, live) = (sender.clone(), live.clone());
        move || worker::typist(typist_jobs, sender, live)
    });
    thread::spawn({
        let (sender, ignore, live) = (sender.clone(), ignore.clone(), live.clone());
        move || worker::worker(worker_jobs, sender, ignore, live)
    });
    let tray = thread::spawn(move || tray::run(sender, ignore, ready));

    // Without an icon there is no way to see or stop the program.
    let Ok(tray_window) = tray_window.recv() else {
        return Err(windows::core::Error::from_thread());
    };
    hook::run(
        from_others,
        hook::Links {
            typist,
            worker,
            tray: tray_window,
            live,
        },
    )?;
    let _ = tray.join();
    Ok(())
}

/// Two programs would both act on every gesture, so say so and stop.
#[cfg(windows)]
fn old_program_running() -> bool {
    use windows::Win32::Foundation::CloseHandle;
    use windows::Win32::System::Threading::{OpenMutexW, SYNCHRONIZATION_SYNCHRONIZE};
    use windows::Win32::UI::WindowsAndMessaging::{MB_ICONWARNING, MB_OK, MessageBoxW};
    use windows::core::{HSTRING, w};

    // SAFETY: a constant name; the handle is closed straight away.
    let Ok(old) = (unsafe { OpenMutexW(SYNCHRONIZATION_SYNCHRONIZE, false, w!(r"Local\Qallab")) })
    else {
        return false;
    };
    // SAFETY: the handle just opened; the strings outlive the calls.
    unsafe {
        let _ = CloseHandle(old);
        MessageBoxW(
            None,
            &HSTRING::from(strings::CLOSE_THE_OLD_ONE),
            w!("Qallap"),
            MB_OK | MB_ICONWARNING,
        );
    }
    true
}
