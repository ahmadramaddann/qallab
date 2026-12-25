//! The notification-area icon and its menu, on a thread of their own: a stuck
//! Explorer must never stall the keyboard hook. This thread also watches the
//! settings file and the installed layouts.

use std::cell::RefCell;
use std::path::PathBuf;
use std::sync::mpsc::Sender;
use std::sync::{Arc, Mutex};
use std::time::SystemTime;

use qallap_core::engine::LayoutId;
use qallap_core::settings::Settings;
use windows::Win32::Foundation::{HWND, LPARAM, LRESULT, POINT, RECT, WPARAM};
use windows::Win32::Globalization::GetUserDefaultUILanguage;
use windows::Win32::Graphics::Gdi::{
    ANTIALIASED_QUALITY, BI_RGB, BITMAPINFO, BITMAPINFOHEADER, CLIP_DEFAULT_PRECIS, CreateBitmap,
    CreateCompatibleDC, CreateDIBSection, CreateFontW, DEFAULT_CHARSET, DIB_RGB_COLORS, DT_CENTER,
    DT_NOCLIP, DT_SINGLELINE, DT_VCENTER, DeleteDC, DeleteObject, DrawTextW, FW_BOLD,
    OUT_DEFAULT_PRECIS, SelectObject, SetBkMode, SetTextColor, TRANSPARENT,
};
use windows::Win32::System::Registry::{
    HKEY_CURRENT_USER, REG_SZ, RRF_RT_REG_SZ, RegDeleteKeyValueW, RegGetValueW, RegSetKeyValueW,
};
use windows::Win32::System::RemoteDesktop::{
    NOTIFY_FOR_THIS_SESSION, WTSRegisterSessionNotification,
};
use windows::Win32::UI::Shell::{
    NIF_ICON, NIF_MESSAGE, NIF_SHOWTIP, NIF_TIP, NIM_ADD, NIM_DELETE, NIM_MODIFY, NIM_SETVERSION,
    NIN_SELECT, NOTIFYICON_VERSION_4, NOTIFYICONDATAW, Shell_NotifyIconW, ShellExecuteW,
};
use windows::Win32::UI::WindowsAndMessaging::{
    AppendMenuW, CreateIconIndirect, CreatePopupMenu, CreateWindowExW, DefWindowProcW, DestroyMenu,
    DispatchMessageW, GetCursorPos, GetMessageW, HICON, ICONINFO, MB_ICONINFORMATION, MB_OK,
    MB_RIGHT, MB_RTLREADING, MF_CHECKED, MF_SEPARATOR, MF_STRING, MSG, MessageBoxW, PostMessageW,
    PostQuitMessage, RegisterClassW, RegisterWindowMessageW, SW_SHOWNORMAL, SetForegroundWindow,
    SetTimer, TPM_LAYOUTRTL, TPM_NONOTIFY, TPM_RETURNCMD, TPM_RIGHTBUTTON, TrackPopupMenu,
    TranslateMessage, WINDOW_EX_STYLE, WINDOW_STYLE, WM_APP, WM_CLIPBOARDUPDATE, WM_CLOSE,
    WM_CONTEXTMENU, WM_NULL, WM_POWERBROADCAST, WM_TIMER, WM_WTSSESSION_CHANGE, WNDCLASSW,
};
use windows::core::{HSTRING, PCWSTR, w};

use crate::clipboard;
use crate::hook::{Config, HookSender, ToHook};
use crate::layouts::{badge_colour, circle_alpha};
use crate::strings::{self, ITEMS, Item, Lang};
use crate::window::{self, Tab};
use crate::{layouts, paths, util};

/// Sent by the icon.
const WM_APP_TRAY: u32 = WM_APP + 1;
/// Sent by the hook thread: paused (1) or running (0).
pub const WM_APP_PAUSED: u32 = WM_APP + 2;

/// `NIN_SELECT` with the keyboard flag.
const NIN_KEYSELECT: u32 = NIN_SELECT | 1;
/// How often the settings file and the layouts are looked at.
const RELOAD_MS: u32 = 2_000;
const RELOAD_TIMER: usize = 1;
/// How often the typing language is looked at. Windows sends no notice of it.
const LANGUAGE_MS: u32 = 400;
const LANGUAGE_TIMER: usize = 2;

const RUN_KEY: PCWSTR = w!(r"Software\Microsoft\Windows\CurrentVersion\Run");
const RUN_VALUE: PCWSTR = w!("Qallap");
/// The value 0.1.0 wrote.
const OLD_RUN_VALUE: PCWSTR = w!("Qallab");

struct Tray {
    hook: HookSender,
    ignore: Arc<Mutex<Vec<String>>>,
    window: HWND,
    /// [running, paused] for ق, then for Q.
    icons: [[HICON; 2]; 2],
    /// The letter shown: the language last typed in.
    letter: char,
    lang: Lang,
    paused: bool,
    conversion_on: bool,
    /// Whether copies are kept for pasting.
    history: bool,
    bad_lines: Vec<usize>,
    /// The settings file is there but cannot be read.
    unreadable: bool,
    /// The settings in force, once any have been read.
    settings: Option<Settings>,
    stamp: Option<SystemTime>,
    installed: Vec<LayoutId>,
    taskbar_created: u32,
}

thread_local! {
    static TRAY: RefCell<Option<Tray>> = const { RefCell::new(None) };
}

fn with<R>(f: impl FnOnce(&mut Tray) -> R) -> Option<R> {
    TRAY.with(|tray| tray.try_borrow_mut().ok()?.as_mut().map(f))
}

fn settings_path() -> Option<PathBuf> {
    Some(paths::data_dir()?.join(paths::SETTINGS_FILE))
}

impl Tray {
    /// Applies the settings and layouts if either changed.
    fn reload(&mut self, force: bool) {
        let path = settings_path();
        let stamp = path
            .as_ref()
            .and_then(|path| std::fs::metadata(path).ok()?.modified().ok());
        let installed = layouts::installed();
        if !force && stamp == self.stamp && installed == self.installed {
            return;
        }
        let text = match &path {
            Some(path) => paths::load_text(path),
            None => Some(String::new()),
        };
        let (settings, bad_lines) = paths::settings_from(text.as_deref(), self.settings.as_ref());
        let unreadable = bad_lines.is_none();
        // An unreadable file is looked at every time, so say and do nothing
        // again unless something changed.
        if unreadable && !force && self.settings.is_some() && installed == self.installed {
            if !self.unreadable {
                self.unreadable = true;
                self.notify(NIM_MODIFY);
            }
            return;
        }
        let pair = layouts::pick_pair(&installed, settings.layouts.as_ref());
        self.conversion_on = pair.as_ref().is_some_and(|pair| pair.a.0 != pair.b.0);
        self.history = settings.options.clips_max > 0;
        // Not remembered when unreadable, so that the file is tried again.
        self.stamp = stamp.filter(|_| !unreadable);
        self.installed = installed;
        self.bad_lines = bad_lines.unwrap_or_default();
        self.unreadable = unreadable;
        self.settings = Some(settings.clone());
        // SAFETY: no arguments.
        self.lang = strings::lang(settings.language, unsafe { GetUserDefaultUILanguage() });
        if let Ok(mut ignore) = self.ignore.lock() {
            *ignore = settings.ignore;
        }
        window::set_layouts(pair.clone());
        window::set_options(settings.options.clone());
        self.hook.send(ToHook::Configure(Box::new(Config {
            options: settings.options,
            layouts: pair,
        })));
        self.notify(NIM_MODIFY);
    }

    fn icon_data(&self) -> NOTIFYICONDATAW {
        let mut data = NOTIFYICONDATAW {
            cbSize: size_of::<NOTIFYICONDATAW>() as u32,
            hWnd: self.window,
            uID: 1,
            uFlags: NIF_MESSAGE | NIF_ICON | NIF_TIP | NIF_SHOWTIP,
            uCallbackMessage: WM_APP_TRAY,
            hIcon: self.icons[usize::from(self.letter == 'Q')][usize::from(self.paused)],
            ..Default::default()
        };
        let tip = strings::tooltip(
            self.lang,
            self.conversion_on,
            self.paused,
            &self.bad_lines,
            self.unreadable,
        );
        // The last unit stays zero.
        for (slot, unit) in data.szTip[..127].iter_mut().zip(tip.encode_utf16()) {
            *slot = unit;
        }
        data
    }

    fn notify(&self, message: windows::Win32::UI::Shell::NOTIFY_ICON_MESSAGE) {
        // SAFETY: the data is complete and its size is set.
        let _ = unsafe { Shell_NotifyIconW(message, &self.icon_data()) };
    }

    fn add_icon(&self) {
        self.notify(NIM_ADD);
        let mut data = self.icon_data();
        data.Anonymous.uVersion = NOTIFYICON_VERSION_4;
        // SAFETY: as above.
        let _ = unsafe { Shell_NotifyIconW(NIM_SETVERSION, &data) };
    }
}

/// A circle with a letter in it, drawn so that no image files are needed.
fn draw_icon(glyph: char, paused: bool) -> windows::core::Result<HICON> {
    const SIZE: i32 = 32;
    // SAFETY: every object made here is released here, except the icon.
    unsafe {
        let dc = CreateCompatibleDC(None);
        let info = BITMAPINFO {
            bmiHeader: BITMAPINFOHEADER {
                biSize: size_of::<BITMAPINFOHEADER>() as u32,
                biWidth: SIZE,
                biHeight: -SIZE,
                biPlanes: 1,
                biBitCount: 32,
                biCompression: BI_RGB.0,
                ..Default::default()
            },
            ..Default::default()
        };
        let mut bits = std::ptr::null_mut();
        let colour = CreateDIBSection(Some(dc), &info, DIB_RGB_COLORS, &mut bits, None, 0)?;
        let previous_bitmap = SelectObject(dc, colour.into());
        let mut area = RECT {
            left: 0,
            top: 0,
            right: SIZE,
            bottom: SIZE,
        };
        // The background goes straight into the bitmap; the letter is drawn over it.
        let pixels = std::slice::from_raw_parts_mut(bits.cast::<u32>(), (SIZE * SIZE) as usize);
        for (index, pixel) in pixels.iter_mut().enumerate() {
            let (x, y) = (index as i32 % SIZE, index as i32 / SIZE);
            *pixel = badge_colour(x, y, SIZE, paused);
        }
        let font = CreateFontW(
            26,
            0,
            0,
            0,
            FW_BOLD.0 as i32,
            0,
            0,
            0,
            DEFAULT_CHARSET,
            OUT_DEFAULT_PRECIS,
            CLIP_DEFAULT_PRECIS,
            ANTIALIASED_QUALITY,
            0,
            w!("Segoe UI"),
        );
        let previous_font = SelectObject(dc, font.into());
        SetBkMode(dc, TRANSPARENT);
        SetTextColor(dc, windows::Win32::Foundation::COLORREF(0x00FF_FFFF));
        let mut letter = [u16::try_from(glyph).unwrap_or_default()];
        // The tail of ق hangs low; Q sits nearly centred.
        area.top = if glyph == 'ق' { -5 } else { -1 };
        DrawTextW(
            dc,
            &mut letter,
            &mut area,
            DT_CENTER | DT_VCENTER | DT_SINGLELINE | DT_NOCLIP,
        );
        // GDI leaves the alpha channel empty: opaque inside the circle, clear
        // outside it, with a soft edge.
        let pixels = std::slice::from_raw_parts_mut(bits.cast::<u32>(), (SIZE * SIZE) as usize);
        for (index, pixel) in pixels.iter_mut().enumerate() {
            let alpha = circle_alpha(index as i32 % SIZE, index as i32 / SIZE, SIZE);
            // Windows expects the colours already multiplied by the alpha.
            let fade = |shift: u32| (((*pixel >> shift) & 0xFF) * alpha / 255) << shift;
            *pixel = (alpha << 24) | fade(16) | fade(8) | fade(0);
        }
        let mask_bits = [0u8; (SIZE * SIZE / 8) as usize];
        let mask = CreateBitmap(SIZE, SIZE, 1, 1, Some(mask_bits.as_ptr().cast()));
        let icon = CreateIconIndirect(&ICONINFO {
            fIcon: true.into(),
            xHotspot: 0,
            yHotspot: 0,
            hbmMask: mask,
            hbmColor: colour,
        });
        SelectObject(dc, previous_font);
        SelectObject(dc, previous_bitmap);
        let _ = DeleteObject(font.into());
        let _ = DeleteObject(mask.into());
        let _ = DeleteObject(colour.into());
        let _ = DeleteDC(dc);
        icon
    }
}

/// `"C:\...\qallap.exe"`, the value that starts us with Windows.
fn run_command() -> Option<String> {
    let exe = std::env::current_exe().ok()?;
    Some(format!("\"{}\"", exe.display()))
}

fn starts_with_windows() -> bool {
    has_run_value(RUN_VALUE)
}

fn has_run_value(name: PCWSTR) -> bool {
    // SAFETY: only asks whether the value exists.
    unsafe {
        RegGetValueW(
            HKEY_CURRENT_USER,
            RUN_KEY,
            name,
            RRF_RT_REG_SZ,
            None,
            None,
            None,
        )
    }
    .is_ok()
}

fn set_start_with_windows(on: bool) {
    // SAFETY: the data pointer and its size in bytes describe `value`.
    unsafe {
        if !on {
            let _ = RegDeleteKeyValueW(HKEY_CURRENT_USER, RUN_KEY, RUN_VALUE);
        } else if let Some(command) = run_command() {
            let value = util::wide(&command);
            let _ = RegSetKeyValueW(
                HKEY_CURRENT_USER,
                RUN_KEY,
                RUN_VALUE,
                REG_SZ.0,
                Some(value.as_ptr().cast()),
                (value.len() * 2) as u32,
            );
        }
    }
}

fn edit(file: &str) {
    let (Some(dir), Some(root)) = (paths::data_dir(), std::env::var_os("SystemRoot")) else {
        return;
    };
    let _ = paths::ensure_files_in(&dir);
    // Notepad by its full path, so nothing else of that name is run.
    let notepad = PathBuf::from(root).join(r"System32\notepad.exe");
    let argument = format!("\"{}\"", dir.join(file).display());
    // SAFETY: the strings outlive the call.
    unsafe {
        ShellExecuteW(
            None,
            w!("open"),
            &HSTRING::from(notepad.as_os_str()),
            &HSTRING::from(argument),
            PCWSTR::null(),
            SW_SHOWNORMAL,
        );
    }
}

/// Keeps "Start with Windows" on across the rename.
fn move_old_run_value() {
    if has_run_value(OLD_RUN_VALUE) {
        set_start_with_windows(true);
        // SAFETY: constant strings.
        let _ = unsafe { RegDeleteKeyValueW(HKEY_CURRENT_USER, RUN_KEY, OLD_RUN_VALUE) };
    }
}

/// The menu and the About box run their own message loops, so nothing here may
/// be borrowed while they are open.
fn show_menu(window: HWND) {
    let Some((lang, paused, history)) = with(|tray| (tray.lang, tray.paused, tray.history)) else {
        return;
    };
    // SAFETY: the menu is destroyed below; strings are copied by AppendMenuW.
    let chosen = unsafe {
        let Ok(menu) = CreatePopupMenu() else { return };
        for (index, item) in ITEMS.into_iter().enumerate() {
            if !strings::shown(item, history) {
                continue;
            }
            let checked = match item {
                Item::Pause => paused,
                Item::StartWithWindows => starts_with_windows(),
                _ => false,
            };
            if matches!(item, Item::About) {
                let _ = AppendMenuW(menu, MF_SEPARATOR, 0, PCWSTR::null());
            }
            let flags = if checked {
                MF_STRING | MF_CHECKED
            } else {
                MF_STRING
            };
            let label = HSTRING::from(strings::label(item, lang));
            let _ = AppendMenuW(menu, flags, index + 1, &label);
        }
        let mut at = POINT::default();
        let _ = GetCursorPos(&mut at);
        let mut flags = TPM_RETURNCMD | TPM_NONOTIFY | TPM_RIGHTBUTTON;
        if lang == Lang::Arabic {
            flags |= TPM_LAYOUTRTL;
        }
        // Without this the menu does not close when clicking elsewhere.
        let _ = SetForegroundWindow(window);
        let chosen = TrackPopupMenu(menu, flags, at.x, at.y, None, window, None).0;
        let _ = PostMessageW(Some(window), WM_NULL, WPARAM(0), LPARAM(0));
        let _ = DestroyMenu(menu);
        chosen
    };
    let Some(&item) = usize::try_from(chosen - 1)
        .ok()
        .and_then(|index| ITEMS.get(index))
    else {
        return;
    };
    match item {
        Item::Pause => {
            with(|tray| tray.hook.send(ToHook::TogglePause));
        }
        Item::ClearHistory => {
            with(|tray| tray.hook.send(ToHook::ClearClips));
        }
        Item::Shortcuts => window::show(Some(Tab::Shortcuts), lang),
        Item::HowTo => window::show(Some(Tab::HowTo), lang),
        Item::EditSettings => edit(paths::SETTINGS_FILE),
        Item::StartWithWindows => set_start_with_windows(!starts_with_windows()),
        Item::About => {
            let mut style = MB_OK | MB_ICONINFORMATION;
            if lang == Lang::Arabic {
                style |= MB_RTLREADING | MB_RIGHT;
            }
            // SAFETY: the strings outlive the call.
            unsafe {
                MessageBoxW(
                    Some(window),
                    &HSTRING::from(strings::about(lang)),
                    w!("Qallap"),
                    style,
                );
            }
        }
        Item::Exit => quit(),
    }
}

fn quit() {
    with(|tray| {
        tray.notify(NIM_DELETE);
        tray.hook.send(ToHook::Quit);
    });
    // SAFETY: no pointers.
    unsafe { PostQuitMessage(0) };
}

unsafe extern "system" fn window_proc(
    window: HWND,
    message: u32,
    wparam: WPARAM,
    lparam: LPARAM,
) -> LRESULT {
    match message {
        WM_APP_TRAY => {
            let event = (lparam.0 as u32) & 0xFFFF;
            if event == WM_CONTEXTMENU {
                show_menu(window);
            } else if (event == NIN_SELECT || event == NIN_KEYSELECT)
                && let Some(lang) = with(|tray| tray.lang)
            {
                // Outside `with`: making a window calls back into this thread.
                window::show(None, lang);
            }
        }
        WM_CLIPBOARDUPDATE => {
            // Not even read while nothing is kept. Reading is done with nothing
            // borrowed: the program that copied may call back into us.
            if with(|tray| tray.history && !tray.paused) == Some(true)
                && let Some(text) = clipboard::read_copied()
            {
                with(|tray| tray.hook.send(ToHook::Copied(text)));
            }
        }
        WM_APP_PAUSED => {
            with(|tray| {
                tray.paused = wparam.0 != 0;
                tray.notify(NIM_MODIFY);
            });
        }
        WM_TIMER if wparam.0 == LANGUAGE_TIMER => {
            // The taskbar and our menu are no place to type: keep the letter.
            let foreground = util::foreground();
            let layout = (foreground != window.0 as isize
                && !util::class_of(foreground).starts_with("Shell_"))
            .then(layouts::current)
            .flatten();
            with(|tray| {
                let letter = layouts::glyph(layout, tray.letter);
                if letter != tray.letter {
                    tray.letter = letter;
                    tray.notify(NIM_MODIFY);
                }
            });
        }
        WM_TIMER => {
            with(|tray| tray.reload(false));
            // The shortcuts file may have been edited by hand.
            window::tick();
        }
        // Lock (7) and unlock (8).
        WM_WTSSESSION_CHANGE if matches!(wparam.0, 7 | 8) => {
            with(|tray| tray.hook.send(ToHook::ReleaseAll));
        }
        // Suspend (4) and resume (18).
        WM_POWERBROADCAST if matches!(wparam.0, 4 | 18) => {
            with(|tray| tray.hook.send(ToHook::ReleaseAll));
        }
        WM_CLOSE => quit(),
        _ => {
            // Explorer restarted and lost every icon.
            if with(|tray| message == tray.taskbar_created) == Some(true) {
                with(|tray| tray.add_icon());
            }
            // SAFETY: passing on what we were given.
            return unsafe { DefWindowProcW(window, message, wparam, lparam) };
        }
    }
    LRESULT(0)
}

/// Creates the icon and serves it until Exit. Reports its window through
/// `ready`.
pub fn run(
    hook: HookSender,
    ignore: Arc<Mutex<Vec<String>>>,
    ready: Sender<isize>,
) -> windows::core::Result<()> {
    // SAFETY: a hidden top-level window of our own class. It must not be
    // message-only, or it would miss sleep and Explorer restarts.
    let window = unsafe {
        let class = WNDCLASSW {
            lpfnWndProc: Some(window_proc),
            lpszClassName: w!("QallapTray"),
            ..Default::default()
        };
        RegisterClassW(&class);
        CreateWindowExW(
            WINDOW_EX_STYLE(0),
            class.lpszClassName,
            w!("Qallap"),
            WINDOW_STYLE(0),
            0,
            0,
            0,
            0,
            None,
            None,
            None,
            None,
        )?
    };
    if let Some(dir) = paths::data_dir() {
        // A read-only profile only means there is nothing to edit.
        let _ = paths::ensure_files_in(&dir);
    }
    // Blue to teal when running, grey when paused.
    let pair = |glyph| -> windows::core::Result<[HICON; 2]> {
        Ok([draw_icon(glyph, false)?, draw_icon(glyph, true)?])
    };
    let icons = [pair('ق')?, pair('Q')?];
    let mut tray = Tray {
        hook,
        ignore,
        window,
        icons,
        letter: 'ق',
        lang: Lang::English,
        paused: false,
        conversion_on: false,
        history: false,
        bad_lines: Vec::new(),
        unreadable: false,
        settings: None,
        stamp: None,
        installed: Vec::new(),
        // SAFETY: a constant string.
        taskbar_created: unsafe { RegisterWindowMessageW(w!("TaskbarCreated")) },
    };
    move_old_run_value();
    tray.reload(true);
    tray.add_icon();
    let lang = tray.lang;
    TRAY.with(|cell| *cell.borrow_mut() = Some(tray));
    let _ = ready.send(window.0 as isize);
    clipboard::listen(window.0 as isize);
    if let Some(dir) = paths::data_dir()
        && paths::welcome_due(&dir, env!("CARGO_PKG_VERSION"))
    {
        window::show(Some(Tab::HowTo), lang);
    }

    // SAFETY: the window is ours; the message is valid for each call.
    unsafe {
        let _ = WTSRegisterSessionNotification(window, NOTIFY_FOR_THIS_SESSION);
        SetTimer(Some(window), RELOAD_TIMER, RELOAD_MS, None);
        SetTimer(Some(window), LANGUAGE_TIMER, LANGUAGE_MS, None);
        let mut message = MSG::default();
        while GetMessageW(&mut message, None, 0, 0).0 > 0 {
            // Tab and Esc in our window.
            if window::handle_message(&message) {
                continue;
            }
            let _ = TranslateMessage(&message);
            DispatchMessageW(&message);
        }
    }
    Ok(())
}
