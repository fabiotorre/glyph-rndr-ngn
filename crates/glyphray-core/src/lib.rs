//! Fundamental types shared across glyph-rndr-ngn crates.
//!
//! glyph-rndr-ngn treats each terminal cell as a render target, not a downsampled pixel.

mod cell_sample;
mod color;
mod coverage;
mod error;
mod fragment;
mod resolution;
mod terminal_cell;

pub use cell_sample::CellSample;
pub use color::Rgb;
pub use coverage::{SubCellCoverage, SubCellMask};
pub use error::{GlyphRndrNgnError, Result};
pub use fragment::{CellAttributes, CellFragment, LightingSample, MaterialId};
pub use resolution::SubCellResolution;
pub use terminal_cell::TerminalCell;

/// Logical index of a terminal cell in a frame buffer.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct CellIndex {
    pub x: usize,
    pub y: usize,
}

impl CellIndex {
    pub fn to_linear(self, width: usize) -> usize {
        self.y * width + self.x
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn cell_index_is_row_major() {
        assert_eq!(CellIndex { x: 3, y: 2 }.to_linear(10), 23);
    }
}
