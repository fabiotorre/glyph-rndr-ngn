use glyphray_core::CellSample;
use glyphray_core::{MaterialId, TerminalCell};
use glyphray_glyph::GlyphEncoder;

/// Future programmable cell shading hook.
pub trait CellShader: Send + Sync {
    fn shade_cell(&self, sample: &CellSample, material: MaterialId) -> TerminalCell;
}

/// Delegates to a [`GlyphEncoder`] for the first milestone.
pub struct SimpleCellShader<E: GlyphEncoder> {
    pub encoder: E,
    pub clear: glyphray_core::Rgb,
}

impl<E: GlyphEncoder> CellShader for SimpleCellShader<E> {
    fn shade_cell(&self, sample: &CellSample, _material: MaterialId) -> TerminalCell {
        self.encoder.encode(sample, self.clear)
    }
}
