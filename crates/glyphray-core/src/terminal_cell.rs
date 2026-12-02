use crate::{CellAttributes, Rgb};

/// One terminal character cell — the native framebuffer element of glyph-rndr-ngn.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TerminalCell {
    pub glyph: char,
    pub foreground: Rgb,
    pub background: Rgb,
    pub attributes: CellAttributes,
}

impl TerminalCell {
    pub fn blank(background: Rgb) -> Self {
        Self {
            glyph: ' ',
            foreground: background,
            background,
            attributes: CellAttributes::default(),
        }
    }
}
