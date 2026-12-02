use std::fmt::Write as _;

use glyphray_core::{Rgb, TerminalCell};

pub fn truecolor_fg(color: Rgb) -> String {
    format!("\x1b[38;2;{};{};{}m", color.r, color.g, color.b)
}

pub fn truecolor_bg(color: Rgb) -> String {
    format!("\x1b[48;2;{};{};{}m", color.r, color.g, color.b)
}

pub const RESET: &str = "\x1b[0m";

pub fn cell_sequence(cell: &TerminalCell) -> String {
    let mut out = String::with_capacity(32);
    let _ = write!(
        &mut out,
        "{}{}{}{}{}",
        truecolor_fg(cell.foreground),
        truecolor_bg(cell.background),
        cell.glyph,
        RESET,
        truecolor_bg(cell.background)
    );
    out
}
