use glyphray_core::CellSample;
use glyphray_core::{Rgb, SubCellResolution, TerminalCell};

use crate::braille::{braille_bits_for_grid, braille_char};
use crate::half_block::half_block_char;
use crate::quadrant::{quadrant_bits, quadrant_char};

/// Encodes sub-cell raster data into a terminal cell.
pub trait GlyphEncoder: Send + Sync {
    fn resolution(&self) -> SubCellResolution;

    fn encode(&self, sample: &CellSample, clear: Rgb) -> TerminalCell;
}

#[derive(Debug, Clone, Copy, Default)]
pub struct BrailleGlyphEncoder;

impl GlyphEncoder for BrailleGlyphEncoder {
    fn resolution(&self) -> SubCellResolution {
        SubCellResolution::BRAILLE
    }

    fn encode(&self, sample: &CellSample, clear: Rgb) -> TerminalCell {
        if !sample.sub_hit.iter().any(|h| *h) {
            return TerminalCell::blank(clear);
        }

        let bits = braille_bits_for_grid(&sample.sub_hit);
        let glyph = if bits == 0 { ' ' } else { braille_char(bits) };

        let mut fg = sample.color;
        let mut max_lum = 0.0f32;
        for (i, hit) in sample.sub_hit.iter().enumerate() {
            if *hit {
                let lum = sample.sub_colors[i].luminance();
                if lum > max_lum {
                    max_lum = lum;
                    fg = sample.sub_colors[i];
                }
            }
        }

        TerminalCell {
            glyph,
            foreground: fg,
            background: sample.background,
            attributes: Default::default(),
        }
    }
}

#[derive(Debug, Clone, Copy, Default)]
pub struct HalfBlockGlyphEncoder;

#[derive(Debug, Clone, Copy, Default)]
pub struct QuadrantGlyphEncoder;

impl GlyphEncoder for QuadrantGlyphEncoder {
    fn resolution(&self) -> SubCellResolution {
        SubCellResolution::QUADRANT
    }

    fn encode(&self, sample: &CellSample, clear: Rgb) -> TerminalCell {
        if !sample.sub_hit.iter().any(|h| *h) {
            return TerminalCell::blank(clear);
        }
        let bits = quadrant_bits(&sample.sub_hit);
        let glyph = quadrant_char(bits);
        let mut fg = sample.color;
        let mut max_lum = 0.0f32;
        for (i, hit) in sample.sub_hit.iter().enumerate() {
            if *hit {
                let lum = sample.sub_colors[i].luminance();
                if lum > max_lum {
                    max_lum = lum;
                    fg = sample.sub_colors[i];
                }
            }
        }
        TerminalCell {
            glyph,
            foreground: fg,
            background: sample.background,
            attributes: Default::default(),
        }
    }
}

impl GlyphEncoder for HalfBlockGlyphEncoder {
    fn resolution(&self) -> SubCellResolution {
        SubCellResolution::HALF_BLOCK
    }

    fn encode(&self, sample: &CellSample, clear: Rgb) -> TerminalCell {
        if sample.sub_hit.len() < 2 {
            return TerminalCell::blank(clear);
        }
        let top = sample.sub_hit[0];
        let bottom = sample.sub_hit[1];
        if !top && !bottom {
            return TerminalCell::blank(clear);
        }
        let fg = if top {
            sample.sub_colors[0]
        } else {
            sample.sub_colors[1]
        };
        TerminalCell {
            glyph: half_block_char(top, bottom),
            foreground: fg,
            background: sample.background,
            attributes: Default::default(),
        }
    }
}
