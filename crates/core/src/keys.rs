//! Keys as the engine sees them.

/// One press of a typing key: which key, and what was modifying it.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Hash)]
pub struct Stroke {
    /// PC set-1 scan code.
    pub scan: u16,
    pub shift: bool,
    pub caps: bool,
    pub altgr: bool,
}

/// One keyboard event.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct KeyInput {
    /// PC set-1 scan code.
    pub scan: u16,
    /// Windows' "extended key" flag (right Ctrl, arrows, keypad Enter and so on).
    pub extended: bool,
    pub down: bool,
    /// Whether Caps Lock was on.
    pub caps: bool,
    pub time_ms: u64,
}

/// Scan codes of the keys that can produce text.
pub const TYPING_SCANS: &[u16] = &[
    0x02, 0x03, 0x04, 0x05, 0x06, 0x07, 0x08, 0x09, 0x0A, 0x0B, 0x0C, 0x0D, // digit row
    0x10, 0x11, 0x12, 0x13, 0x14, 0x15, 0x16, 0x17, 0x18, 0x19, 0x1A, 0x1B, // top row
    0x1E, 0x1F, 0x20, 0x21, 0x22, 0x23, 0x24, 0x25, 0x26, 0x27, 0x28, 0x29, // home row
    0x2B, 0x2C, 0x2D, 0x2E, 0x2F, 0x30, 0x31, 0x32, 0x33, 0x34, 0x35, // bottom row
    0x39, 0x56, // space and the extra ISO key
];

/// Named scan codes.
pub mod scan {
    pub const ESC: u16 = 0x01;
    pub const EQUALS: u16 = 0x0D;
    pub const BACKSPACE: u16 = 0x0E;
    pub const TAB: u16 = 0x0F;
    pub const ENTER: u16 = 0x1C;
    pub const CTRL: u16 = 0x1D;
    pub const LSHIFT: u16 = 0x2A;
    pub const RSHIFT: u16 = 0x36;
    pub const ALT: u16 = 0x38;
    pub const SPACE: u16 = 0x39;
    pub const CAPS_LOCK: u16 = 0x3A;
    pub const LWIN: u16 = 0x5B;
    pub const RWIN: u16 = 0x5C;
    /// The Ctrl press Windows invents in front of AltGr.
    pub const ALTGR_CTRL: u16 = 0x21D;
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Modifier {
    Shift,
    Ctrl,
    Alt,
    Win,
}

impl KeyInput {
    /// Which modifier this key is, if it is one. AltGr's invented Ctrl is not.
    pub fn modifier(&self) -> Option<Modifier> {
        match self.scan {
            scan::LSHIFT | scan::RSHIFT => Some(Modifier::Shift),
            scan::CTRL => Some(Modifier::Ctrl),
            scan::ALT => Some(Modifier::Alt),
            scan::LWIN | scan::RWIN if self.extended => Some(Modifier::Win),
            _ => None,
        }
    }

    /// Tells physical keys apart. Windows is inconsistent about the extended
    /// flag on the Shift keys, so it is ignored for them.
    pub fn id(&self) -> (u16, bool) {
        let shift = self.modifier() == Some(Modifier::Shift);
        (self.scan, self.extended && !shift)
    }
}
