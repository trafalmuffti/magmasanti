//! Brutalist palette — ONLY these colours. No gradients, no shadows.
pub const BLACK: u32 = 0x0A0A0A;
pub const DARK: u32 = 0x1E1E1E;
pub const DARK2: u32 = 0x2B2B2B;
pub const MID: u32 = 0x7A7A7A;
pub const LIGHT: u32 = 0xC8C8C8;
pub const WHITE: u32 = 0xF2F2F2;
pub const DESKTOP: u32 = 0x6E6E6E;
pub const DESKTOP2: u32 = 0x8A8A8A;
pub const YELLOW: u32 = 0xFFD400;
pub const PAPER: u32 = 0xC8C8C8;

/// Optional window button: the maximize/restore button sits between
/// minimize and close. Set to false to drop it — minimize and close
/// slide back to their two-button positions.
pub const SHOW_MAXIMIZE_BUTTON: bool = true;

pub const BORDER: i32 = 2;
pub const TOPBAR_H: i32 = 38;
pub const TASKBAR_H: i32 = 46;
pub const TITLEBAR_H: i32 = 34;
pub fn rgb(c: u32) -> u32 { c } // already 0x00RRGGBB
