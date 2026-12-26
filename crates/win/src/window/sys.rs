//! The window itself: Win32 controls on the tray's thread.

use std::cell::{Cell, RefCell};
use std::path::PathBuf;

use qallap_core::engine::{Layouts, Options};
use qallap_core::gesture::{Trigger, selection_keys};
use qallap_core::settings::parse_settings;
use qallap_core::shortcuts_doc::{Entry, Refusal, ShortcutsDoc};
use windows::Win32::Foundation::{HWND, LPARAM, LRESULT, RECT, WPARAM};
use windows::Win32::Graphics::Gdi::{
    CLEARTYPE_QUALITY, CLIP_DEFAULT_PRECIS, COLOR_BTNFACE, CreateFontW, DEFAULT_CHARSET,
    DeleteObject, FW_NORMAL, GetSysColorBrush, HFONT, OUT_DEFAULT_PRECIS,
};
use windows::Win32::System::LibraryLoader::GetModuleHandleW;
use windows::Win32::System::SystemInformation::GetTickCount64;
use windows::Win32::UI::Controls::{
    EM_REPLACESEL, HKM_GETHOTKEY, HKM_SETHOTKEY, ICC_HOTKEY_CLASS, ICC_LISTVIEW_CLASSES,
    ICC_TAB_CLASSES, INITCOMMONCONTROLSEX, InitCommonControlsEx, LVCF_TEXT, LVCF_WIDTH, LVCOLUMNW,
    LVIF_TEXT, LVITEMW, LVM_DELETEALLITEMS, LVM_GETNEXTITEM, LVM_INSERTCOLUMNW, LVM_INSERTITEMW,
    LVM_SETCOLUMNWIDTH, LVM_SETEXTENDEDLISTVIEWSTYLE, LVM_SETITEMTEXTW, LVN_ITEMCHANGED,
    LVNI_SELECTED, LVS_EX_FULLROWSELECT, LVS_NOSORTHEADER, LVS_REPORT, LVS_SHOWSELALWAYS,
    LVS_SINGLESEL, NMHDR, TCIF_TEXT, TCITEMW, TCM_DELETEALLITEMS, TCM_GETCURSEL, TCM_INSERTITEMW,
    TCM_SETCURSEL, TCN_SELCHANGE,
};
use windows::Win32::UI::HiDpi::{AdjustWindowRectExForDpi, GetDpiForWindow};
use windows::Win32::UI::Input::KeyboardAndMouse::{
    EnableWindow, GetFocus, MAPVK_VK_TO_VSC, MAPVK_VSC_TO_VK, MapVirtualKeyW, SetFocus,
};
use windows::Win32::UI::Shell::ShellExecuteW;
use windows::Win32::UI::WindowsAndMessaging::{
    AppendMenuW, CB_ADDSTRING, CB_DELETESTRING, CB_GETCURSEL, CB_INSERTSTRING, CB_SETCURSEL,
    CBN_SELCHANGE, CBS_DROPDOWNLIST, CreatePopupMenu, CreateWindowExW, DefWindowProcW, DestroyMenu,
    DestroyWindow, ES_AUTOHSCROLL, ES_AUTOVSCROLL, ES_MULTILINE, ES_WANTRETURN, GetClientRect,
    GetDlgItem, GetNextDlgTabItem, GetWindowRect, GetWindowTextLengthW, GetWindowTextW, HMENU,
    IDC_ARROW, IDCANCEL, IDNO, IDOK, IDYES, IsDialogMessageW, IsIconic, KillTimer, LoadCursorW,
    LoadIconW, MB_DEFBUTTON2, MB_ICONQUESTION, MB_RIGHT, MB_RTLREADING, MB_YESNO, MF_CHECKED,
    MF_GRAYED, MF_POPUP, MF_STRING, MSG, MessageBoxW, RegisterClassW, SPI_GETCLIENTAREAANIMATION,
    SW_HIDE, SW_SHOW, SW_SHOWNORMAL, SWP_NOACTIVATE, SWP_NOMOVE, SWP_NOZORDER,
    SYSTEM_PARAMETERS_INFO_UPDATE_FLAGS, SendMessageW, SetForegroundWindow, SetTimer, SetWindowPos,
    SetWindowTextW, ShowWindow, SystemParametersInfoW, TPM_LAYOUTRTL, TPM_NONOTIFY, TPM_RETURNCMD,
    TrackPopupMenu, WINDOW_EX_STYLE, WINDOW_STYLE, WM_CLOSE, WM_COMMAND, WM_DESTROY, WM_DPICHANGED,
    WM_NEXTDLGCTL, WM_NOTIFY, WM_SETFONT, WM_SETTINGCHANGE, WM_SIZE, WM_TIMER, WNDCLASSW,
    WS_BORDER, WS_CHILD, WS_EX_CLIENTEDGE, WS_EX_LAYOUTRTL, WS_OVERLAPPEDWINDOW, WS_TABSTOP,
    WS_VISIBLE, WS_VSCROLL,
};
use windows::core::{BOOL, HSTRING, PCWSTR, PWSTR, w};

use super::canvas::{self, Picture};
use super::keys::{self, Choice, Which};
use super::suggest;
use super::{Tab, animates, keeps_a_name, rows, scale};
use crate::help::{self, Feature, scene};
use crate::sticky::{self, Offer};
use crate::strings::{self, Lang, Text};
use crate::worker::local_time;
use crate::{paths, util};

const CLASS: PCWSTR = w!("QallapWindow");
/// `ICON_ID` in `res.rs`.
const APP_ICON: usize = 1;
const ID_TRY_LABEL: i32 = 100;
const ID_TRY_BOX: i32 = 101;
const ID_LIST: i32 = 103;
const ID_NAME_LABEL: i32 = 104;
const ID_EQUALS: i32 = 105;
const ID_NAME: i32 = 106;
const ID_OUTPUT_LABEL: i32 = 107;
const ID_OUTPUT: i32 = 108;
const ID_DATE: i32 = 109;
const ID_TIME: i32 = 110;
const ID_ADD: i32 = 111;
const ID_SAVE: i32 = 112;
const ID_DELETE: i32 = 113;
const ID_MESSAGE: i32 = 114;
const ID_TABS: i32 = 115;
const ID_LANGUAGE: i32 = 116;
const ID_SUBTABS: i32 = 117;
const ID_CANVAS: i32 = 118;
const ID_ABOUT: i32 = 122;
const ID_WORD_LABEL: i32 = 123;
const ID_WORD: i32 = 124;
const ID_WORD_OWN: i32 = 125;
const ID_WORD_USE: i32 = 126;
const ID_SEL_LABEL: i32 = 127;
const ID_SEL: i32 = 128;
const ID_SEL_OWN: i32 = 129;
const ID_SEL_USE: i32 = 130;
const ID_KEYS_NOTE: i32 = 131;
const ID_KEYS_MESSAGE: i32 = 132;
const ID_ISSUES: i32 = 133;
const ID_COPY_MAIL: i32 = 134;
const ID_SUGGEST: i32 = 135;
const ID_LINES: i32 = 119;
const ID_STICKY_NOTE: i32 = 120;
const ID_STICKY: i32 = 121;
/// Moves the picture, while it can be seen.
const PICTURE_TIMER: usize = 2;
const PICTURE_MS: u32 = 40;

/// What only the third page shows.
const ABOUT_PAGE: [i32; 3] = [ID_ABOUT, ID_ISSUES, ID_COPY_MAIL];
const KEYS_PAGE: [i32; 10] = [
    ID_WORD_LABEL,
    ID_WORD,
    ID_WORD_OWN,
    ID_WORD_USE,
    ID_SEL_LABEL,
    ID_SEL,
    ID_SEL_OWN,
    ID_SEL_USE,
    ID_KEYS_NOTE,
    ID_KEYS_MESSAGE,
];

/// What only the second page shows, the Sticky Keys pair aside.
const HELP_PAGE: [i32; 3] = [ID_SUBTABS, ID_CANVAS, ID_LINES];

/// What only the first page shows.
const SHORTCUTS_PAGE: [i32; 13] = [
    ID_LIST,
    ID_NAME_LABEL,
    ID_EQUALS,
    ID_NAME,
    ID_OUTPUT_LABEL,
    ID_OUTPUT,
    ID_DATE,
    ID_TIME,
    ID_ADD,
    ID_SAVE,
    ID_DELETE,
    ID_SUGGEST,
    ID_MESSAGE,
];

/// Every control, in the order Tab visits them.
const CONTROLS: [i32; 35] = [
    ID_WORD_LABEL,
    ID_WORD,
    ID_WORD_OWN,
    ID_WORD_USE,
    ID_SEL_LABEL,
    ID_SEL,
    ID_SEL_OWN,
    ID_SEL_USE,
    ID_KEYS_NOTE,
    ID_KEYS_MESSAGE,
    ID_LANGUAGE,
    ID_TABS,
    ID_SUBTABS,
    ID_CANVAS,
    ID_LINES,
    ID_ABOUT,
    ID_ISSUES,
    ID_COPY_MAIL,
    ID_STICKY_NOTE,
    ID_STICKY,
    ID_LIST,
    ID_NAME_LABEL,
    ID_EQUALS,
    ID_NAME,
    ID_OUTPUT_LABEL,
    ID_OUTPUT,
    ID_DATE,
    ID_TIME,
    ID_ADD,
    ID_SAVE,
    ID_DELETE,
    ID_SUGGEST,
    ID_MESSAGE,
    ID_TRY_LABEL,
    ID_TRY_BOX,
];
/// What is switched off when the file cannot be read.
const EDITING: [i32; 8] = [
    ID_NAME, ID_OUTPUT, ID_DATE, ID_TIME, ID_ADD, ID_SAVE, ID_DELETE, ID_SUGGEST,
];

// Sizes at 96 dpi.
const WIDTH: i32 = 600;
const HEIGHT: i32 = 540;
const MARGIN: i32 = 16;
const GAP: i32 = 8;
const LINE: i32 = 24;
const BUTTON: i32 = 28;
const TRY_HEIGHT: i32 = 72;
const PICTURE_HEIGHT: i32 = 150;
const NAME_WIDTH: i32 = 150;
const FIRST_COLUMN: i32 = 170;

struct State {
    lang: Lang,
    /// The file's text as the list shows it; `None` if it cannot be read.
    loaded: Option<String>,
    entries: Vec<Entry>,
    layouts: Option<Layouts>,
    options: Option<Options>,
    tab: Tab,
    /// The chosen tab of "How to use", and when its picture started.
    feature: Feature,
    started: u64,
    /// Qallap turned the Shift shortcut off, so it offers to turn it back.
    turned_off: bool,
}

thread_local! {
    /// The one window, or 0, and its font.
    static WINDOW: Cell<isize> = const { Cell::new(0) };
    static FONT: Cell<isize> = const { Cell::new(0) };
    /// Never borrowed across a call to Windows, which may call back into us.
    static STATE: RefCell<State> = const {
        RefCell::new(State {
            lang: Lang::English,
            loaded: None,
            entries: Vec::new(),
            layouts: None,
            options: None,
            tab: Tab::Shortcuts,
            feature: Feature::FixWord,
            started: 0,
            turned_off: false,
        })
    };
}

fn current() -> Option<HWND> {
    let window = WINDOW.get();
    (window != 0).then(|| crate::util::handle(window))
}

/// Opens the window, or brings the open one forward, on `tab` if one is asked
/// for.
pub fn show(tab: Option<Tab>, lang: Lang) {
    if let Some(tab) = tab {
        STATE.with_borrow_mut(|state| state.tab = tab);
    }
    if current().is_none() && create(lang, None).is_err() {
        return;
    }
    let Some(window) = current() else { return };
    show_page(window);
    // SAFETY: the window is ours and exists.
    unsafe {
        let _ = ShowWindow(window, SW_SHOWNORMAL);
        let _ = SetForegroundWindow(window);
    }
    focus(window, ID_TRY_BOX);
}

fn focus(window: HWND, id: i32) {
    if let Some(control) = item(window, id) {
        // SAFETY: the control is ours.
        let _ = unsafe { SetFocus(Some(control)) };
    }
}

/// Shows the controls of the chosen page and hides the other's.
fn show_page(window: HWND) {
    let tab = STATE.with_borrow(|state| state.tab);
    send(
        window,
        ID_TABS,
        TCM_SETCURSEL,
        match tab {
            Tab::Shortcuts => 0,
            Tab::HowTo => 1,
            Tab::Keys => 2,
            Tab::About => 3,
        },
        0,
    );
    let pages = SHORTCUTS_PAGE
        .into_iter()
        .map(|id| (id, tab == Tab::Shortcuts))
        .chain(HELP_PAGE.map(|id| (id, tab == Tab::HowTo)))
        .chain(ABOUT_PAGE.map(|id| (id, tab == Tab::About)))
        .chain(KEYS_PAGE.map(|id| (id, tab == Tab::Keys)));
    for (id, shown) in pages {
        set_shown(window, id, shown);
    }
    show_sticky(window);
    show_own(window);
    move_picture(window);
}

fn set_shown(window: HWND, id: i32, shown: bool) {
    if let Some(control) = item(window, id) {
        // SAFETY: the control is ours.
        let _ = unsafe { ShowWindow(control, if shown { SW_SHOW } else { SW_HIDE }) };
    }
}

fn options() -> Options {
    STATE.with_borrow(|state| state.options.clone().unwrap_or_default())
}

/// Whether a gesture in use presses Shift twice.
fn double_shift() -> bool {
    let options = options();
    let selection = selection_keys(options.trigger, options.selection).0;
    [options.trigger, selection].contains(&Trigger::DoubleShift)
}

/// Whether Windows lets things move on screen.
fn effects_on() -> bool {
    let mut on = BOOL(1);
    // SAFETY: the answer is a BOOL.
    let asked = unsafe {
        SystemParametersInfoW(
            SPI_GETCLIENTAREAANIMATION,
            0,
            Some((&raw mut on).cast()),
            SYSTEM_PARAMETERS_INFO_UPDATE_FLAGS(0),
        )
    };
    asked.is_err() || on.as_bool()
}

/// Starts or stops the timer as the page, the window and Windows say, and
/// draws the picture as it is now.
fn move_picture(window: HWND) {
    let tab = STATE.with_borrow(|state| state.tab);
    // SAFETY: the window and its timer are ours.
    unsafe {
        if animates(tab, IsIconic(window).as_bool(), effects_on()) {
            SetTimer(Some(window), PICTURE_TIMER, PICTURE_MS, None);
        } else {
            let _ = KillTimer(Some(window), PICTURE_TIMER);
        }
    }
    draw_picture(window);
}

fn draw_picture(window: HWND) {
    let (tab, feature, started, lang) =
        STATE.with_borrow(|state| (state.tab, state.feature, state.started, state.lang));
    let Some(control) = item(window, ID_CANVAS) else {
        return;
    };
    if tab != Tab::HowTo {
        return;
    }
    let options = options();
    let now = local_time();
    let picture = if effects_on() {
        // SAFETY: no arguments.
        let ms = unsafe { GetTickCount64() }.saturating_sub(started);
        let ms = (ms % u64::from(scene::period_ms(feature))) as u32;
        Picture::Moving(scene::frame(feature, &options, lang, now, ms))
    } else {
        let (before, after) = scene::still(feature, &options, lang, now);
        Picture::Still(before, after)
    };
    canvas::show(control, picture, lang);
}

/// The warning and its button, on the first tab, when there is something to do.
fn show_sticky(window: HWND) {
    let (tab, feature, turned_off, lang) =
        STATE.with_borrow(|state| (state.tab, state.feature, state.turned_off, state.lang));
    let offer = sticky::read().map_or(Offer::Nothing, |(on, shortcut)| {
        sticky::offer(on, shortcut, double_shift(), turned_off)
    });
    let shown = tab == Tab::HowTo && feature == Feature::FixWord && offer != Offer::Nothing;
    let (note, button) = match offer {
        Offer::TurnBackOn => (Text::StickyIsOff, Text::StickyTurnOn),
        _ => (Text::StickyWarning, Text::StickyTurnOff),
    };
    set_text(window, ID_STICKY_NOTE, strings::say(note, lang));
    set_text(window, ID_STICKY, strings::say(button, lang));
    set_shown(window, ID_STICKY_NOTE, shown);
    set_shown(window, ID_STICKY, shown);
}

/// The button: turns the shortcut off, or back on if we turned it off.
fn press_sticky(window: HWND) {
    let turned_off = STATE.with_borrow(|state| state.turned_off);
    let Some((on, shortcut)) = sticky::read() else {
        return;
    };
    let (on_after, turned_off_after) = match sticky::offer(on, shortcut, double_shift(), turned_off)
    {
        Offer::TurnOff => (false, true),
        Offer::TurnBackOn => (true, false),
        Offer::Nothing => return show_sticky(window),
    };
    // Noted first: Windows tells every window of the change before it returns,
    // and ours must not hide the button, and lose the focus, in between.
    STATE.with_borrow_mut(|state| state.turned_off = turned_off_after);
    if !sticky::set_shortcut(on_after) {
        STATE.with_borrow_mut(|state| state.turned_off = turned_off);
    } else if let Some(dir) = paths::data_dir() {
        sticky::remember(&dir, turned_off_after);
    }
    show_sticky(window);
}

/// Shows another feature, from the start of its picture.
fn choose(window: HWND, feature: Feature) {
    STATE.with_borrow_mut(|state| {
        state.feature = feature;
        // SAFETY: no arguments.
        state.started = unsafe { GetTickCount64() };
    });
    // Not the tabs, which are telling us about this choice.
    show_feature(window);
}

/// The keys in use, for the "How to use" page.
pub fn set_options(options: Options) {
    STATE.with_borrow_mut(|state| state.options = Some(options));
    if let Some(window) = current() {
        fill_how_to(window);
        fill_keys(window);
    }
}

/// The two lists of the Keys page and their boxes.
fn lists() -> [(Which, i32, i32, i32); 2] {
    [
        (Which::Word, ID_WORD, ID_WORD_OWN, ID_WORD_USE),
        (Which::Selection, ID_SEL, ID_SEL_OWN, ID_SEL_USE),
    ]
}

/// Shows the keys in force in the lists and boxes.
fn fill_keys(window: HWND) {
    let options = options();
    let lang = STATE.with_borrow(|state| state.lang);
    for (which, list, own, _) in lists() {
        let (at, key) = keys::current(which, &options);
        if which == Which::Selection {
            // Its first line follows the word's keys.
            let name = util::wide(&keys::auto_label(options.trigger, lang));
            send(window, list, CB_DELETESTRING, 0, 0);
            send(window, list, CB_INSERTSTRING, 0, name.as_ptr() as isize);
        }
        send(window, list, CB_SETCURSEL, at, 0);
        let held = key.map_or(0, |key| {
            // SAFETY: no pointers.
            let vk = unsafe { MapVirtualKeyW(u32::from(key.scan), MAPVK_VSC_TO_VK) };
            let flags = u32::from(key.shift) | u32::from(key.ctrl) << 1 | u32::from(key.alt) << 2;
            (vk & 0xFF) | flags << 8
        });
        send(window, own, HKM_SETHOTKEY, held as usize, 0);
    }
    let lines = keys::warnings(&options, lang).join("\r\n");
    set_text(window, ID_KEYS_NOTE, &lines);
    show_own(window);
}

/// Each box and its button show only while its list is at "my own".
fn show_own(window: HWND) {
    let tab = STATE.with_borrow(|state| state.tab);
    for (which, list, own, button) in lists() {
        let at = send(window, list, CB_GETCURSEL, 0, 0);
        let chosen = usize::try_from(at)
            .ok()
            .and_then(|at| keys::choices(which).get(at).copied());
        let shown = tab == Tab::Keys && chosen == Some(Choice::Own);
        set_shown(window, own, shown);
        set_shown(window, button, shown);
    }
}

/// What the combination box holds.
fn own_keys(window: HWND, id: i32) -> Option<Trigger> {
    let held = send(window, id, HKM_GETHOTKEY, 0, 0) as u32;
    // SAFETY: no pointers.
    let scan = unsafe { MapVirtualKeyW(held & 0xFF, MAPVK_VK_TO_VSC) } as u16;
    keys::typed((held >> 8) as u8, scan)
}

/// Saves what a list, or its box, now says. The tray reads the file and hands
/// the keys to the keyboard hook.
fn set_keys(window: HWND, which: Which, list: i32, own: i32) {
    let at = send(window, list, CB_GETCURSEL, 0, 0);
    let Some(choice) = usize::try_from(at)
        .ok()
        .and_then(|at| keys::choices(which).get(at).copied())
    else {
        return;
    };
    let lang = STATE.with_borrow(|state| state.lang);
    let Some(path) = paths::data_dir().map(|dir| dir.join(paths::SETTINGS_FILE)) else {
        return;
    };
    let result = match paths::load_text(&path) {
        None => Err(Text::NotSaved),
        Some(text) => keys::choose(&text, which, choice, own_keys(window, own)).and_then(|new| {
            paths::save_shortcuts(&path, &text, &new)
                .map(|()| new)
                .map_err(|_| Text::NotSaved)
        }),
    };
    match result {
        Ok(new) => {
            set_options(parse_settings(&new).0.options);
            set_text(window, ID_KEYS_MESSAGE, strings::say(Text::Saved, lang));
        }
        Err(why) => {
            set_text(window, ID_KEYS_MESSAGE, strings::say(why, lang));
            // The list is left where it is, or the arrow keys could not get
            // past a refused line. Coming back to the page puts it right.
            show_own(window);
        }
    }
}

fn fill_how_to(window: HWND) {
    let options = options();
    let (chosen, lang) = STATE.with_borrow(|state| (state.feature, state.lang));
    let chosen = help::keep(chosen, &options);
    STATE.with_borrow_mut(|state| state.feature = chosen);
    send(window, ID_SUBTABS, TCM_DELETEALLITEMS, 0, 0);
    for (index, feature) in help::features(&options).into_iter().enumerate() {
        add_tab(
            window,
            ID_SUBTABS,
            index,
            strings::feature_title(feature, lang),
        );
        if feature == chosen {
            send(window, ID_SUBTABS, TCM_SETCURSEL, index, 0);
        }
    }
    set_text(window, ID_TRY_LABEL, &strings::try_label(&options, lang));
    show_feature(window);
}

/// The chosen feature's lines, warning and picture.
fn show_feature(window: HWND) {
    let (feature, lang) = STATE.with_borrow(|state| (state.feature, state.lang));
    let lines = strings::help_lines(feature, &options(), lang).join("\r\n");
    set_text(window, ID_LINES, &lines);
    show_sticky(window);
    draw_picture(window);
}

fn add_tab(window: HWND, id: i32, index: usize, title: &str) {
    let mut title = util::wide(title);
    let tab = TCITEMW {
        mask: TCIF_TEXT,
        pszText: PWSTR(title.as_mut_ptr()),
        ..Default::default()
    };
    send(
        window,
        id,
        TCM_INSERTITEMW,
        index,
        (&raw const tab) as isize,
    );
}

/// Saves the other language and builds the window again, mirrored as it needs.
fn switch_language(window: HWND) {
    let lang = match STATE.with_borrow(|state| state.lang) {
        Lang::Arabic => Lang::English,
        Lang::English => Lang::Arabic,
    };
    if let Some(dir) = paths::data_dir() {
        let path = dir.join(paths::SETTINGS_FILE);
        // A settings file we cannot read or write only means the choice is not
        // remembered.
        if let Some(text) = paths::load_text(&path) {
            let _ = paths::save_shortcuts(&path, &text, &paths::set_language(&text, lang));
        }
    }
    let mut at = RECT::default();
    // SAFETY: the window is ours; it is gone before the new one is made.
    let placed = unsafe {
        let placed = GetWindowRect(window, &mut at).is_ok();
        let _ = DestroyWindow(window);
        placed
    };
    if create(lang, placed.then_some(at)).is_ok()
        && let Some(window) = current()
    {
        // SAFETY: the window is ours.
        let _ = unsafe { ShowWindow(window, SW_SHOWNORMAL) };
        focus(window, ID_LANGUAGE);
    }
}

/// The layouts in use, for refusing names typed with the same keys.
pub fn set_layouts(layouts: Option<Layouts>) {
    STATE.with_borrow_mut(|state| state.layouts = layouts);
}

/// Shows changes made to the file outside the window.
pub fn tick() {
    let Some(window) = current() else { return };
    let on_disk = shortcuts_path().and_then(|path| paths::load_text(&path));
    if STATE.with_borrow(|state| state.loaded != on_disk) {
        reload(window);
    }
}

fn shortcuts_path() -> Option<PathBuf> {
    Some(paths::data_dir()?.join(paths::SHORTCUTS_FILE))
}

/// Whether the message was for the window's keyboard use, and is done with.
pub fn handle_message(message: &MSG) -> bool {
    // SAFETY: the window is ours; the message is valid.
    current().is_some_and(|window| unsafe { IsDialogMessageW(window, message) }.as_bool())
}

/// Makes the window, at `at` if it is replacing one.
fn create(lang: Lang, at: Option<RECT>) -> windows::core::Result<()> {
    let mirrored = if lang == Lang::Arabic {
        WS_EX_LAYOUTRTL
    } else {
        WINDOW_EX_STYLE(0)
    };
    STATE.with_borrow_mut(|state| state.lang = lang);
    // SAFETY: constant class and styles; every string outlives its call.
    unsafe {
        let _ = InitCommonControlsEx(&INITCOMMONCONTROLSEX {
            dwSize: size_of::<INITCOMMONCONTROLSEX>() as u32,
            dwICC: ICC_LISTVIEW_CLASSES | ICC_TAB_CLASSES | ICC_HOTKEY_CLASS,
        });
        let class = WNDCLASSW {
            lpfnWndProc: Some(window_proc),
            lpszClassName: CLASS,
            hCursor: LoadCursorW(None, IDC_ARROW)?,
            // The program's own icon; none in a test build.
            hIcon: LoadIconW(
                Some(GetModuleHandleW(None)?.into()),
                PCWSTR(APP_ICON as *const u16),
            )
            .unwrap_or_default(),
            hbrBackground: GetSysColorBrush(COLOR_BTNFACE),
            ..Default::default()
        };
        // Fails harmlessly the second time.
        RegisterClassW(&class);
        canvas::register()?;
        let turned_off = paths::data_dir().is_some_and(|dir| sticky::remembered(&dir));
        STATE.with_borrow_mut(|state| {
            state.started = GetTickCount64();
            state.turned_off |= turned_off;
        });
        let window = CreateWindowExW(
            mirrored,
            CLASS,
            &HSTRING::from(strings::window_title(lang)),
            WS_OVERLAPPEDWINDOW,
            100,
            60,
            WIDTH,
            HEIGHT,
            None,
            None,
            None,
            None,
        )?;
        WINDOW.set(window.0 as isize);
        add_controls(window, lang)?;
        let dpi = GetDpiForWindow(window);
        let mut area = RECT {
            left: 0,
            top: 0,
            right: scale(WIDTH, dpi),
            bottom: scale(HEIGHT, dpi),
        };
        let _ = AdjustWindowRectExForDpi(&mut area, WS_OVERLAPPEDWINDOW, false, mirrored, dpi);
        let _ = SetWindowPos(
            window,
            None,
            0,
            0,
            area.right - area.left,
            area.bottom - area.top,
            SWP_NOMOVE | SWP_NOZORDER | SWP_NOACTIVATE,
        );
        if let Some(at) = at {
            let _ = SetWindowPos(
                window,
                None,
                at.left,
                at.top,
                at.right - at.left,
                at.bottom - at.top,
                SWP_NOZORDER | SWP_NOACTIVATE,
            );
        }
        set_font(window, dpi);
        arrange(window);
        fill_how_to(window);
        fill_keys(window);
        reload(window);
        show_page(window);
    }
    Ok(())
}

fn add_controls(window: HWND, lang: Lang) -> windows::core::Result<()> {
    let plain = WINDOW_STYLE(0);
    let flat = WINDOW_EX_STYLE(0);
    let line = WS_TABSTOP | WS_BORDER | WINDOW_STYLE(ES_AUTOHSCROLL as u32);
    let list = WS_TABSTOP
        | WS_BORDER
        | WINDOW_STYLE(LVS_REPORT | LVS_SINGLESEL | LVS_SHOWSELALWAYS | LVS_NOSORTHEADER);
    child(window, w!("BUTTON"), ID_LANGUAGE, WS_TABSTOP, flat)?;
    child(window, w!("SysTabControl32"), ID_TABS, WS_TABSTOP, flat)?;
    child(window, w!("SysTabControl32"), ID_SUBTABS, WS_TABSTOP, flat)?;
    child(window, canvas::CLASS, ID_CANVAS, plain, flat)?;
    child(window, w!("STATIC"), ID_LINES, plain, flat)?;
    child(window, w!("STATIC"), ID_ABOUT, plain, flat)?;
    for id in [ID_ISSUES, ID_COPY_MAIL] {
        child(window, w!("BUTTON"), id, WS_TABSTOP, flat)?;
    }
    child(window, w!("STATIC"), ID_STICKY_NOTE, plain, flat)?;
    child(window, w!("BUTTON"), ID_STICKY, WS_TABSTOP, flat)?;
    child(window, w!("SysListView32"), ID_LIST, list, flat)?;
    child(window, w!("STATIC"), ID_NAME_LABEL, plain, flat)?;
    child(window, w!("STATIC"), ID_EQUALS, plain, flat)?;
    child(window, w!("EDIT"), ID_NAME, line, flat)?;
    child(window, w!("STATIC"), ID_OUTPUT_LABEL, plain, flat)?;
    child(window, w!("EDIT"), ID_OUTPUT, line, flat)?;
    for id in [ID_DATE, ID_TIME, ID_ADD, ID_SAVE, ID_DELETE, ID_SUGGEST] {
        child(window, w!("BUTTON"), id, WS_TABSTOP, flat)?;
    }
    child(window, w!("STATIC"), ID_MESSAGE, plain, flat)?;
    let drop = WS_TABSTOP | WS_VSCROLL | WINDOW_STYLE(CBS_DROPDOWNLIST as u32);
    for (label, list, own, button) in [
        (ID_WORD_LABEL, ID_WORD, ID_WORD_OWN, ID_WORD_USE),
        (ID_SEL_LABEL, ID_SEL, ID_SEL_OWN, ID_SEL_USE),
    ] {
        child(window, w!("STATIC"), label, plain, flat)?;
        child(window, w!("COMBOBOX"), list, drop, flat)?;
        child(
            window,
            w!("msctls_hotkey32"),
            own,
            WS_TABSTOP | WS_BORDER,
            flat,
        )?;
        child(window, w!("BUTTON"), button, WS_TABSTOP, flat)?;
    }
    child(window, w!("STATIC"), ID_KEYS_NOTE, plain, flat)?;
    child(window, w!("STATIC"), ID_KEYS_MESSAGE, plain, flat)?;
    for (which, list, _, _) in lists() {
        for choice in keys::choices(which) {
            let name = util::wide(&keys::label(choice, lang));
            send(window, list, CB_ADDSTRING, 0, name.as_ptr() as isize);
        }
    }
    child(window, w!("STATIC"), ID_TRY_LABEL, plain, flat)?;
    child(
        window,
        w!("EDIT"),
        ID_TRY_BOX,
        WS_TABSTOP
            | WS_VSCROLL
            | WINDOW_STYLE((ES_MULTILINE | ES_AUTOVSCROLL | ES_WANTRETURN) as u32),
        WS_EX_CLIENTEDGE,
    )?;
    for (id, text) in [
        (ID_LANGUAGE, strings::say(Text::OtherLanguage, lang)),
        (ID_NAME_LABEL, strings::say(Text::Name, lang)),
        (ID_EQUALS, "="),
        (ID_OUTPUT_LABEL, strings::say(Text::Output, lang)),
        (ID_DATE, strings::say(Text::InsertDate, lang)),
        (ID_TIME, strings::say(Text::InsertTime, lang)),
        (ID_ADD, strings::say(Text::Add, lang)),
        (ID_SAVE, strings::say(Text::SaveChange, lang)),
        (ID_DELETE, strings::say(Text::Delete, lang)),
        (ID_SUGGEST, strings::say(Text::Suggestions, lang)),
        (ID_ISSUES, strings::say(Text::OpenIssues, lang)),
        (ID_COPY_MAIL, strings::say(Text::CopyMail, lang)),
        (ID_WORD_LABEL, strings::say(Text::KeysWord, lang)),
        (ID_WORD_USE, strings::say(Text::KeysUse, lang)),
        (ID_SEL_LABEL, strings::say(Text::KeysSelection, lang)),
        (ID_SEL_USE, strings::say(Text::KeysUse, lang)),
    ] {
        set_text(window, id, text);
    }
    set_text(
        window,
        ID_ABOUT,
        &strings::about(lang).replace('\n', "\r\n"),
    );
    let tabs = [
        Text::ShortcutsTab,
        Text::HowToTab,
        Text::KeysTab,
        Text::AboutTab,
    ];
    for (index, text) in tabs.into_iter().enumerate() {
        add_tab(window, ID_TABS, index, strings::say(text, lang));
    }
    send(
        window,
        ID_LIST,
        LVM_SETEXTENDEDLISTVIEWSTYLE,
        0,
        LVS_EX_FULLROWSELECT as isize,
    );
    for (index, text) in [Text::YouType, Text::YouGet].into_iter().enumerate() {
        let mut title = util::wide(strings::say(text, lang));
        let column = LVCOLUMNW {
            mask: LVCF_TEXT | LVCF_WIDTH,
            cx: FIRST_COLUMN,
            pszText: PWSTR(title.as_mut_ptr()),
            ..Default::default()
        };
        send(
            window,
            ID_LIST,
            LVM_INSERTCOLUMNW,
            index,
            (&raw const column) as isize,
        );
    }
    Ok(())
}

fn item(window: HWND, id: i32) -> Option<HWND> {
    // SAFETY: the window is ours.
    unsafe { GetDlgItem(Some(window), id) }.ok()
}

fn send(window: HWND, id: i32, message: u32, wparam: usize, lparam: isize) -> isize {
    let Some(control) = item(window, id) else {
        return 0;
    };
    // SAFETY: callers pass pointers that live for the call, which is synchronous.
    unsafe { SendMessageW(control, message, Some(WPARAM(wparam)), Some(LPARAM(lparam))) }.0
}

fn set_text(window: HWND, id: i32, text: &str) {
    if let Some(control) = item(window, id) {
        // SAFETY: the string outlives the call.
        let _ = unsafe { SetWindowTextW(control, &HSTRING::from(text)) };
    }
}

fn get_text(window: HWND, id: i32) -> String {
    let Some(control) = item(window, id) else {
        return String::new();
    };
    // SAFETY: the buffer length is passed with the buffer.
    unsafe {
        let mut text = vec![0u16; GetWindowTextLengthW(control).max(0) as usize + 1];
        let length = GetWindowTextW(control, &mut text).max(0) as usize;
        String::from_utf16_lossy(&text[..length])
    }
}

/// Reads the file again and fills the list.
fn reload(window: HWND) {
    let loaded = shortcuts_path().and_then(|path| paths::load_text(&path));
    let entries = loaded
        .as_deref()
        .map(|text| ShortcutsDoc::parse(text).entries())
        .unwrap_or_default();
    let readable = loaded.is_some();
    let lang = STATE.with_borrow_mut(|state| {
        state.loaded = loaded;
        state.entries.clone_from(&entries);
        state.lang
    });
    send(window, ID_LIST, LVM_DELETEALLITEMS, 0, 0);
    for (index, (typed, got)) in rows(&entries, local_time()).into_iter().enumerate() {
        // A left-to-right mark keeps "=d" from showing as "d=" in Arabic.
        let mark = if typed.chars().nth(1).is_some_and(|c| c.is_ascii()) {
            "\u{200E}"
        } else {
            ""
        };
        let mut typed = util::wide(&format!("{mark}{typed}"));
        let mut got = util::wide(&got);
        let mut row = LVITEMW {
            mask: LVIF_TEXT,
            iItem: index as i32,
            pszText: PWSTR(typed.as_mut_ptr()),
            ..Default::default()
        };
        send(
            window,
            ID_LIST,
            LVM_INSERTITEMW,
            0,
            (&raw const row) as isize,
        );
        row.iSubItem = 1;
        row.pszText = PWSTR(got.as_mut_ptr());
        send(
            window,
            ID_LIST,
            LVM_SETITEMTEXTW,
            index,
            (&raw const row) as isize,
        );
    }
    for id in EDITING {
        if let Some(control) = item(window, id) {
            // SAFETY: the control is ours.
            let _ = unsafe { EnableWindow(control, readable) };
        }
    }
    if !readable {
        set_text(window, ID_MESSAGE, strings::say(Text::Unreadable, lang));
    }
}

/// The chosen row's place in the list, which is its place in the entries.
fn selected(window: HWND) -> Option<Entry> {
    let row = send(
        window,
        ID_LIST,
        LVM_GETNEXTITEM,
        usize::MAX,
        LVNI_SELECTED as isize,
    );
    let row = usize::try_from(row).ok()?;
    STATE.with_borrow(|state| state.entries.get(row).cloned())
}

enum Change {
    Add,
    Save,
    Delete,
}

/// Makes one change to the file, or says why not. What was typed stays.
fn change(window: HWND, what: Change) {
    let entry = selected(window);
    let (loaded, layouts, lang) =
        STATE.with_borrow(|state| (state.loaded.clone(), state.layouts.clone(), state.lang));
    // Both are taken now: the question below lets the file be reloaded, and the
    // save then refuses, since the file is no longer what was read.
    let Some(loaded) = loaded else { return };
    let say = |text| set_text(window, ID_MESSAGE, strings::say(text, lang));
    let names = get_text(window, ID_NAME);
    let output = get_text(window, ID_OUTPUT);
    let mut doc = ShortcutsDoc::parse(&loaded);
    let done: Result<(), Refusal> = match (&what, entry) {
        (Change::Add, _) => doc.add(&names, &output, layouts.as_ref()),
        (_, None) => return say(Text::ChooseRow),
        (Change::Save, Some(entry)) => doc.change(entry.line, &names, &output, layouts.as_ref()),
        (Change::Delete, Some(entry)) => {
            if !confirmed(window, &entry, lang) {
                return;
            }
            doc.remove(entry.line)
        }
    };
    if let Err(why) = done {
        return set_text(window, ID_MESSAGE, &strings::refusal(&why, lang));
    }
    let Some(path) = shortcuts_path() else {
        return say(Text::NotSaved);
    };
    match paths::save_shortcuts(&path, &loaded, &doc.to_text()) {
        Ok(()) => {
            reload(window);
            set_text(window, ID_NAME, "");
            set_text(window, ID_OUTPUT, "");
            say(Text::Saved);
        }
        Err(paths::SaveError::Changed) => {
            reload(window);
            say(Text::Changed);
        }
        Err(paths::SaveError::Unreadable) => say(Text::Unreadable),
        Err(paths::SaveError::Io) => say(Text::NotSaved),
    }
}

fn confirmed(window: HWND, entry: &Entry, lang: Lang) -> bool {
    let question = format!(
        "{}\n\n={}",
        strings::say(Text::ConfirmDelete, lang),
        entry.names.join(", ")
    );
    let mut style = MB_YESNO | MB_ICONQUESTION | MB_DEFBUTTON2;
    if lang == Lang::Arabic {
        style |= MB_RTLREADING | MB_RIGHT;
    }
    // SAFETY: the strings outlive the call.
    let answer =
        unsafe { MessageBoxW(Some(window), &HSTRING::from(question), w!("Qallap"), style) };
    debug_assert!(answer == IDYES || answer == IDNO);
    answer == IDYES
}

fn insert(window: HWND, what: &str) {
    let mut what = util::wide(what);
    send(
        window,
        ID_OUTPUT,
        EM_REPLACESEL,
        1,
        what.as_mut_ptr() as isize,
    );
    if let Some(control) = item(window, ID_OUTPUT) {
        // SAFETY: the control is ours.
        let _ = unsafe { SetFocus(Some(control)) };
    }
}

fn open_issues(window: HWND) {
    let page = HSTRING::from(concat!(env!("CARGO_PKG_REPOSITORY"), "/issues"));
    // SAFETY: the strings outlive the call. The browser does the rest.
    unsafe {
        ShellExecuteW(
            Some(window),
            w!("open"),
            &page,
            PCWSTR::null(),
            PCWSTR::null(),
            SW_SHOWNORMAL,
        );
    }
}

/// The ready shortcuts, a submenu each group, under their button. One chosen is
/// added as if typed into the boxes; one whose name is in use is ticked.
fn suggest_menu(window: HWND) {
    let (loaded, lang) = STATE.with_borrow(|state| (state.loaded.clone(), state.lang));
    let (Some(loaded), Some(button)) = (loaded, item(window, ID_SUGGEST)) else {
        return;
    };
    let mut items = Vec::new();
    // SAFETY: the menus are ours, the strings outlive each call, and destroying
    // the menu destroys its submenus.
    let chosen = unsafe {
        let Ok(menu) = CreatePopupMenu() else { return };
        for group in &suggest::GROUPS {
            let Ok(sub) = CreatePopupMenu() else { continue };
            for &(name, text) in group.items {
                items.push((name, text));
                let flags = if suggest::free(&loaded, name, text) {
                    MF_STRING
                } else {
                    MF_STRING | MF_CHECKED | MF_GRAYED
                };
                // The mark keeps "=@g" the right way round in Arabic.
                let mark = if name.is_ascii() { "\u{200E}" } else { "" };
                let line = HSTRING::from(format!("{text}\t{mark}={name}"));
                let _ = AppendMenuW(sub, flags, items.len(), &line);
            }
            let title = HSTRING::from(group.title(lang));
            let _ = AppendMenuW(menu, MF_POPUP, sub.0 as usize, &title);
        }
        let mut at = RECT::default();
        let _ = GetWindowRect(button, &mut at);
        let mut flags = TPM_RETURNCMD | TPM_NONOTIFY;
        if lang == Lang::Arabic {
            flags |= TPM_LAYOUTRTL;
        }
        let chosen = TrackPopupMenu(menu, flags, at.left, at.bottom, None, window, None);
        let _ = DestroyMenu(menu);
        chosen.0
    };
    let Some(&(name, text)) = usize::try_from(chosen)
        .ok()
        .and_then(|id| items.get(id.checked_sub(1)?))
    else {
        return;
    };
    // What was half typed in the boxes comes back afterwards.
    let typed = (get_text(window, ID_NAME), get_text(window, ID_OUTPUT));
    set_text(window, ID_NAME, name);
    set_text(window, ID_OUTPUT, text);
    change(window, Change::Add);
    set_text(window, ID_NAME, &typed.0);
    set_text(window, ID_OUTPUT, &typed.1);
}

fn command(window: HWND, id: i32) {
    match id {
        ID_DATE => insert(window, "{date}"),
        ID_TIME => insert(window, "{time}"),
        ID_ADD => change(window, Change::Add),
        ID_SAVE => change(window, Change::Save),
        ID_DELETE => change(window, Change::Delete),
        ID_SUGGEST => suggest_menu(window),
        ID_ISSUES => open_issues(window),
        ID_COPY_MAIL => {
            crate::clipboard::set_text(strings::MAIL);
            let lang = STATE.with_borrow(|state| state.lang);
            set_text(window, ID_COPY_MAIL, strings::say(Text::Copied, lang));
        }
        ID_LANGUAGE => switch_language(window),
        ID_STICKY => press_sticky(window),
        ID_WORD_USE => set_keys(window, Which::Word, ID_WORD, ID_WORD_OWN),
        ID_SEL_USE => set_keys(window, Which::Selection, ID_SEL, ID_SEL_OWN),
        // Enter in the name or text box.
        id if id == IDOK.0 => {
            // SAFETY: no arguments.
            let focus = unsafe { GetFocus() };
            for (which, list, own, _) in lists() {
                if item(window, own) == Some(focus) {
                    set_keys(window, which, list, own);
                }
            }
            if [ID_NAME, ID_OUTPUT]
                .into_iter()
                .any(|id| item(window, id) == Some(focus))
            {
                let typed = get_text(window, ID_NAME);
                let what = match selected(window) {
                    Some(entry) if keeps_a_name(&entry.names, &typed) => Change::Save,
                    _ => Change::Add,
                };
                change(window, what);
            }
        }
        // Esc. Closing drops what was typed in the box; the program keeps
        // running.
        id if id == IDCANCEL.0 => {
            // SAFETY: the window is ours.
            let _ = unsafe { DestroyWindow(window) };
        }
        _ => {}
    }
}

fn child(
    parent: HWND,
    class: PCWSTR,
    id: i32,
    style: WINDOW_STYLE,
    extended: WINDOW_EX_STYLE,
) -> windows::core::Result<HWND> {
    // SAFETY: a system control class; for a child the menu is its id.
    unsafe {
        CreateWindowExW(
            extended,
            class,
            PCWSTR::null(),
            WS_CHILD | WS_VISIBLE | style,
            0,
            0,
            0,
            0,
            Some(parent),
            Some(HMENU(id as usize as *mut core::ffi::c_void)),
            None,
            None,
        )
    }
}

fn set_font(window: HWND, dpi: u32) {
    // SAFETY: the old font is deleted only after the controls have the new one.
    unsafe {
        let font: HFONT = CreateFontW(
            -scale(15, dpi),
            0,
            0,
            0,
            FW_NORMAL.0 as i32,
            0,
            0,
            0,
            DEFAULT_CHARSET,
            OUT_DEFAULT_PRECIS,
            CLIP_DEFAULT_PRECIS,
            CLEARTYPE_QUALITY,
            0,
            w!("Segoe UI"),
        );
        for id in CONTROLS {
            if let Ok(control) = GetDlgItem(Some(window), id) {
                SendMessageW(
                    control,
                    WM_SETFONT,
                    Some(WPARAM(font.0 as usize)),
                    Some(LPARAM(1)),
                );
            }
        }
        let old = FONT.replace(font.0 as isize);
        if old != 0 {
            let _ = DeleteObject(HFONT(old as *mut core::ffi::c_void).into());
        }
    }
}

/// Puts the controls where the window's size says. The list takes what height
/// is left.
fn arrange(window: HWND) {
    // SAFETY: the window is ours.
    let (dpi, area) = unsafe {
        let mut area = RECT::default();
        if GetClientRect(window, &mut area).is_err() {
            return;
        }
        (GetDpiForWindow(window), area)
    };
    let px = |size| scale(size, dpi);
    let (margin, gap, line, button) = (px(MARGIN), px(GAP), px(LINE), px(BUTTON));
    let width = (area.right - 2 * margin).max(0);
    let place = |id: i32, x: i32, y: i32, w: i32, h: i32| {
        if let Some(control) = item(window, id) {
            // SAFETY: the control is ours.
            let _ =
                unsafe { SetWindowPos(control, None, x, y, w, h, SWP_NOZORDER | SWP_NOACTIVATE) };
        }
    };
    // From the bottom up.
    let try_box = area.bottom - margin - px(TRY_HEIGHT);
    let try_label = try_box - line;
    let message = try_label - line - gap;
    let buttons = message - button - gap;
    let fields = buttons - line - gap;
    let labels = fields - line;
    let equals = px(14);
    let name = px(NAME_WIDTH);
    let output_x = margin + equals + name + gap;
    let language = px(90);
    place(ID_TABS, margin, margin, width - language - gap, button);
    place(
        ID_LANGUAGE,
        margin + width - language,
        margin,
        language,
        button,
    );
    let top = margin + button + gap;
    place(ID_LIST, margin, top, width, (labels - gap - top).max(0));
    place(ID_SUBTABS, margin, top, width, button);
    place(ID_ABOUT, margin, top + gap, width, 10 * line);
    let contact = top + gap + 10 * line;
    place(ID_ISSUES, margin, contact, px(200), button);
    place(
        ID_COPY_MAIL,
        margin + px(200) + gap,
        contact,
        px(160),
        button,
    );
    let picture = top + button + gap;
    place(ID_CANVAS, margin, picture, width, px(PICTURE_HEIGHT));
    let lines = picture + px(PICTURE_HEIGHT) + gap;
    place(ID_LINES, margin, lines, width, 4 * line);
    let note = lines + 4 * line + gap;
    place(ID_STICKY_NOTE, margin, note, width, line);
    place(ID_STICKY, margin, note + line + gap / 2, px(280), button);
    let mut y = top + gap;
    for (_, list, own, apply) in lists() {
        let label = if list == ID_WORD {
            ID_WORD_LABEL
        } else {
            ID_SEL_LABEL
        };
        place(label, margin, y, width, line);
        y += line;
        // A list's height is that of its open drop-down.
        place(list, margin, y, px(270), px(300));
        place(own, margin + px(270) + gap, y, px(140), button);
        place(apply, margin + px(410) + 2 * gap, y, px(100), button);
        y += button + 3 * gap;
    }
    place(ID_KEYS_NOTE, margin, y, width, 4 * line);
    place(ID_KEYS_MESSAGE, margin, y + 4 * line, width, line);
    place(ID_NAME_LABEL, margin + equals, labels, name, line);
    place(ID_EQUALS, margin, fields, equals, line);
    place(ID_NAME, margin + equals, fields, name, line);
    place(
        ID_OUTPUT_LABEL,
        output_x,
        labels,
        width + margin - output_x,
        line,
    );
    place(ID_OUTPUT, output_x, fields, width + margin - output_x, line);
    let each = (width - 5 * gap) / 6;
    for (index, id) in [ID_DATE, ID_TIME, ID_ADD, ID_SAVE, ID_DELETE, ID_SUGGEST]
        .into_iter()
        .enumerate()
    {
        let x = margin + index as i32 * (each + gap);
        place(id, x, buttons, each, button);
    }
    place(ID_MESSAGE, margin, message, width, line);
    place(ID_TRY_LABEL, margin, try_label, width, line);
    place(ID_TRY_BOX, margin, try_box, width, px(TRY_HEIGHT));
    let first = px(FIRST_COLUMN);
    send(window, ID_LIST, LVM_SETCOLUMNWIDTH, 0, first as isize);
    let rest = (width - first - px(24)).max(px(100));
    send(window, ID_LIST, LVM_SETCOLUMNWIDTH, 1, rest as isize);
}

unsafe extern "system" fn window_proc(
    window: HWND,
    message: u32,
    wparam: WPARAM,
    lparam: LPARAM,
) -> LRESULT {
    match message {
        WM_SIZE => {
            arrange(window);
            move_picture(window);
        }
        WM_TIMER if wparam.0 == PICTURE_TIMER => draw_picture(window),
        // Animation effects or Sticky Keys may have been changed in Windows.
        WM_SETTINGCHANGE => {
            show_sticky(window);
            move_picture(window);
        }
        // The many-line box keeps Tab to itself and asks its parent to move
        // on; only a real dialog would do that for us.
        WM_NEXTDLGCTL => {
            // SAFETY: the window and its controls are ours.
            unsafe {
                if let Ok(next) = GetNextDlgTabItem(window, Some(GetFocus()), wparam.0 != 0) {
                    let _ = SetFocus(Some(next));
                }
            }
        }
        // Moved to a screen with another scale: Windows says where to go.
        WM_DPICHANGED => {
            // SAFETY: for this message lparam points to a RECT.
            let to = unsafe { *(lparam.0 as *const RECT) };
            set_font(window, (wparam.0 as u32) & 0xFFFF);
            // SAFETY: the window is ours.
            let _ = unsafe {
                SetWindowPos(
                    window,
                    None,
                    to.left,
                    to.top,
                    to.right - to.left,
                    to.bottom - to.top,
                    SWP_NOZORDER | SWP_NOACTIVATE,
                )
            };
        }
        // A line was chosen in one of the lists of the Keys page.
        WM_COMMAND if (wparam.0 >> 16) as u32 == CBN_SELCHANGE => {
            let id = (wparam.0 & 0xFFFF) as i32;
            if let Some((which, list, own, _)) = lists().into_iter().find(|l| l.1 == id) {
                let at = send(window, list, CB_GETCURSEL, 0, 0);
                if usize::try_from(at)
                    .ok()
                    .and_then(|at| keys::choices(which).get(at).copied())
                    == Some(Choice::Own)
                {
                    // Nothing changes until a combination is typed and used.
                    set_text(window, ID_KEYS_MESSAGE, "");
                    show_own(window);
                } else {
                    set_keys(window, which, list, own);
                }
            }
        }
        // Buttons clicked, and the Enter and Esc keys. The boxes' own
        // notices have a non-zero high word.
        WM_COMMAND if (wparam.0 >> 16) == 0 => command(window, (wparam.0 & 0xFFFF) as i32),
        WM_NOTIFY => {
            // SAFETY: for this message lparam points to a header.
            let header = unsafe { *(lparam.0 as *const NMHDR) };
            if header.idFrom == ID_TABS as usize && header.code == TCN_SELCHANGE {
                let tab = match send(window, ID_TABS, TCM_GETCURSEL, 0, 0) {
                    1 => Tab::HowTo,
                    2 => Tab::Keys,
                    3 => Tab::About,
                    _ => Tab::Shortcuts,
                };
                STATE.with_borrow_mut(|state| state.tab = tab);
                if tab == Tab::Keys {
                    set_text(window, ID_KEYS_MESSAGE, "");
                    fill_keys(window);
                }
                show_page(window);
            } else if header.idFrom == ID_SUBTABS as usize && header.code == TCN_SELCHANGE {
                let index = send(window, ID_SUBTABS, TCM_GETCURSEL, 0, 0);
                let feature = usize::try_from(index)
                    .ok()
                    .and_then(|index| help::features(&options()).get(index).copied());
                if let Some(feature) = feature {
                    choose(window, feature);
                }
            } else if header.idFrom == ID_LIST as usize
                && header.code == LVN_ITEMCHANGED
                && let Some(entry) = selected(window)
            {
                set_text(window, ID_NAME, &entry.names.join(", "));
                set_text(window, ID_OUTPUT, &entry.text);
                set_text(window, ID_MESSAGE, "");
            }
        }
        WM_CLOSE => {
            // SAFETY: as above.
            let _ = unsafe { DestroyWindow(window) };
        }
        WM_DESTROY => WINDOW.set(0),
        // SAFETY: passing on what we were given.
        _ => return unsafe { DefWindowProcW(window, message, wparam, lparam) },
    }
    LRESULT(0)
}
