//! The small picture on a feature's tab, drawn with GDI. What it shows is
//! decided in `help::scene`.

use std::cell::RefCell;

use windows::Win32::Foundation::{COLORREF, HWND, LPARAM, LRESULT, RECT, WPARAM};
use windows::Win32::Graphics::Gdi::{
    BeginPaint, BitBlt, CLEARTYPE_QUALITY, CLIP_DEFAULT_PRECIS, COLOR_BTNFACE,
    CreateCompatibleBitmap, CreateCompatibleDC, CreateFontW, CreatePen, CreateSolidBrush,
    DC_LAYOUT, DEFAULT_CHARSET, DT_CENTER, DT_NOPREFIX, DT_RTLREADING, DT_SINGLELINE, DT_VCENTER,
    DeleteDC, DeleteObject, DrawTextW, EndPaint, FW_NORMAL, FillRect, GetSysColorBrush, HDC,
    InvalidateRect, OUT_DEFAULT_PRECIS, PAINTSTRUCT, PS_SOLID, RoundRect, SRCCOPY, SelectObject,
    SetBkMode, SetLayout, SetPixelV, SetTextColor, TRANSPARENT,
};
use windows::Win32::UI::HiDpi::GetDpiForWindow;
use windows::Win32::UI::WindowsAndMessaging::{
    CS_HREDRAW, CS_VREDRAW, DefWindowProcW, GetClientRect, IDC_ARROW, LoadCursorW, RegisterClassW,
    WM_ERASEBKGND, WM_PAINT, WNDCLASSW,
};
use windows::core::{PCWSTR, w};

use super::scale;
use crate::help::scene::Frame;
use crate::layouts::{badge_colour, circle_alpha};
use crate::strings::Lang;

pub const CLASS: PCWSTR = w!("QallapCanvas");

// 0x00BBGGRR.
const WHITE: COLORREF = COLORREF(0x00FF_FFFF);
const INK: COLORREF = COLORREF(0x0022_2222);
const EDGE: COLORREF = COLORREF(0x00B0_B0B0);
const TEAL: COLORREF = COLORREF(0x006E_760F);
const MARKED: COLORREF = COLORREF(0x00D7_7800);

/// One moving picture, or before and after side by side.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Picture {
    Moving(Frame),
    Still(Frame, Frame),
}

thread_local! {
    static PICTURE: RefCell<Option<(Picture, Lang)>> = const { RefCell::new(None) };
}

/// Draws this from now on; nothing is redrawn when nothing changed.
pub fn show(canvas: HWND, picture: Picture, lang: Lang) {
    let next = Some((picture, lang));
    let changed = PICTURE.with_borrow_mut(|current| {
        let changed = *current != next;
        if changed {
            *current = next;
        }
        changed
    });
    if changed {
        // SAFETY: the control is ours.
        let _ = unsafe { InvalidateRect(Some(canvas), None, false) };
    }
}

pub fn register() -> windows::core::Result<()> {
    // SAFETY: a constant class; registering twice fails harmlessly.
    unsafe {
        let class = WNDCLASSW {
            // Everything moves with the width, so all of it is drawn again.
            style: CS_HREDRAW | CS_VREDRAW,
            lpfnWndProc: Some(canvas_proc),
            lpszClassName: CLASS,
            hCursor: LoadCursorW(None, IDC_ARROW)?,
            ..Default::default()
        };
        RegisterClassW(&class);
    }
    Ok(())
}

unsafe extern "system" fn canvas_proc(
    window: HWND,
    message: u32,
    wparam: WPARAM,
    lparam: LPARAM,
) -> LRESULT {
    match message {
        WM_ERASEBKGND => LRESULT(1),
        WM_PAINT => {
            paint(window);
            LRESULT(0)
        }
        // SAFETY: passing on what we were given.
        _ => unsafe { DefWindowProcW(window, message, wparam, lparam) },
    }
}

/// Draws off screen and copies, so that nothing flickers.
fn paint(window: HWND) {
    // SAFETY: our window; every object made here is selected out and deleted.
    unsafe {
        let mut ps = PAINTSTRUCT::default();
        let screen = BeginPaint(window, &mut ps);
        let mut area = RECT::default();
        let _ = GetClientRect(window, &mut area);
        // An Arabic window mirrors what is drawn, letters and all. Placing
        // things right to left is done below instead.
        SetLayout(screen, DC_LAYOUT(0));
        let memory = CreateCompatibleDC(Some(screen));
        let bitmap = CreateCompatibleBitmap(screen, area.right.max(1), area.bottom.max(1));
        let old = SelectObject(memory, bitmap.into());
        FillRect(memory, &area, GetSysColorBrush(COLOR_BTNFACE));
        if let Some((picture, lang)) = PICTURE.with_borrow(Clone::clone) {
            let pen = Pencil {
                dc: memory,
                dpi: GetDpiForWindow(window),
                width: area.right,
                rtl: lang == Lang::Arabic,
            };
            pen.picture(&picture);
        }
        let _ = BitBlt(
            screen,
            0,
            0,
            area.right,
            area.bottom,
            Some(memory),
            0,
            0,
            SRCCOPY,
        );
        SelectObject(memory, old);
        let _ = DeleteObject(bitmap.into());
        let _ = DeleteDC(memory);
        let _ = EndPaint(window, &ps);
    }
}

struct Pencil {
    dc: HDC,
    dpi: u32,
    width: i32,
    rtl: bool,
}

impl Pencil {
    fn px(&self, size: i32) -> i32 {
        scale(size, self.dpi)
    }

    /// A box `from` the reading side's edge.
    fn rect(&self, from: i32, top: i32, width: i32, height: i32) -> RECT {
        let left = if self.rtl {
            self.width - from - width
        } else {
            from
        };
        RECT {
            left,
            top,
            right: left + width,
            bottom: top + height,
        }
    }

    fn picture(&self, picture: &Picture) {
        let px = |size| self.px(size);
        let badge = px(36);
        let top = px(16);
        let height = px(48);
        match picture {
            Picture::Moving(frame) => {
                let field = (self.width - badge - px(48)).max(px(100));
                self.field(frame, self.rect(px(8), top, field, height));
                self.badge(frame, self.rect(px(24) + field, top + px(6), badge, badge));
                self.caps(frame);
            }
            Picture::Still(before, after) => {
                let arrow = px(32);
                let field = ((self.width - 2 * badge - arrow - px(56)) / 2).max(px(80));
                let mut from = px(4);
                for (index, frame) in [before, after].into_iter().enumerate() {
                    self.field(frame, self.rect(from, top, field, height));
                    from += field + px(6);
                    self.badge(frame, self.rect(from, top + px(6), badge, badge));
                    from += badge + px(6);
                    if index == 0 {
                        let sign = if self.rtl { "←" } else { "→" };
                        self.text(sign, self.rect(from, top, arrow, height), INK, 22);
                        from += arrow + px(6);
                    }
                }
                self.caps(before);
            }
        }
    }

    fn field(&self, frame: &Frame, at: RECT) {
        self.rounded(at, WHITE, EDGE);
        if frame.selected {
            let inner = RECT {
                left: at.left + self.px(8),
                top: at.top + self.px(8),
                right: at.right - self.px(8),
                bottom: at.bottom - self.px(8),
            };
            self.rounded(inner, MARKED, MARKED);
        }
        let ink = if frame.selected { WHITE } else { INK };
        self.text(&frame.text, at, ink, 22);
    }

    /// The tray icon, as large as the picture needs it.
    fn badge(&self, frame: &Frame, at: RECT) {
        let size = at.right - at.left;
        for y in 0..size {
            for x in 0..size {
                if circle_alpha(x, y, size) < 128 {
                    continue;
                }
                let [_, red, green, blue] = badge_colour(x, y, size, frame.paused).to_be_bytes();
                let colour = COLORREF(u32::from_le_bytes([red, green, blue, 0]));
                // SAFETY: the device context is ours.
                let _ = unsafe { SetPixelV(self.dc, at.left + x, at.top + y, colour) };
            }
        }
        self.text(&frame.letter.to_string(), at, WHITE, 20);
    }

    /// The keys, centred under the text, in the order they are written in both
    /// languages.
    fn caps(&self, frame: &Frame) {
        let px = |size| self.px(size);
        let widths: Vec<i32> = frame
            .caps
            .iter()
            .map(|cap| px(32 + 10 * cap.label.chars().count() as i32))
            .collect();
        let gap = px(10);
        let total: i32 = widths.iter().sum::<i32>() + gap * (widths.len() as i32 - 1).max(0);
        let mut left = (self.width - total) / 2;
        for (cap, width) in frame.caps.iter().zip(widths) {
            let sunk = if cap.down { px(3) } else { 0 };
            let at = RECT {
                left,
                top: px(90) + sunk,
                right: left + width,
                bottom: px(90) + px(40) + sunk,
            };
            let (fill, edge, ink) = if cap.down {
                (TEAL, TEAL, WHITE)
            } else {
                (WHITE, EDGE, INK)
            };
            self.rounded(at, fill, edge);
            self.text(&cap.label, at, ink, 16);
            left += width + gap;
        }
    }

    fn rounded(&self, at: RECT, fill: COLORREF, edge: COLORREF) {
        let corner = self.px(10);
        self.with(fill, edge, |dc| {
            // SAFETY: the device context is ours.
            let _ = unsafe { RoundRect(dc, at.left, at.top, at.right, at.bottom, corner, corner) };
        });
    }

    fn with(&self, fill: COLORREF, edge: COLORREF, draw: impl FnOnce(HDC)) {
        // SAFETY: both objects are selected out before they are deleted.
        unsafe {
            let brush = CreateSolidBrush(fill);
            let pen = CreatePen(PS_SOLID, self.px(1), edge);
            let old_brush = SelectObject(self.dc, brush.into());
            let old_pen = SelectObject(self.dc, pen.into());
            draw(self.dc);
            SelectObject(self.dc, old_brush);
            SelectObject(self.dc, old_pen);
            let _ = DeleteObject(brush.into());
            let _ = DeleteObject(pen.into());
        }
    }

    fn text(&self, text: &str, at: RECT, ink: COLORREF, size: i32) {
        if text.is_empty() {
            return;
        }
        let mut wide: Vec<u16> = text.encode_utf16().collect();
        let mut at = at;
        let mut format = DT_CENTER | DT_VCENTER | DT_SINGLELINE | DT_NOPREFIX;
        if text.chars().any(|c| ('\u{600}'..='\u{6FF}').contains(&c)) {
            format |= DT_RTLREADING;
        }
        // SAFETY: the font is selected out before it is deleted.
        unsafe {
            let font = CreateFontW(
                -self.px(size),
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
            let old = SelectObject(self.dc, font.into());
            SetBkMode(self.dc, TRANSPARENT);
            SetTextColor(self.dc, ink);
            DrawTextW(self.dc, &mut wide, &mut at, format);
            SelectObject(self.dc, old);
            let _ = DeleteObject(font.into());
        }
    }
}
