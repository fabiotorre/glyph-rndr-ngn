use glyphray_core::CellSample;
use glyphray_core::{MaterialId, TerminalCell};
use glyphray_glyph::GlyphEncoder;

/// Programmable cell shading hook: turns a rasterized cell into a glyph and colors.
///
/// [`Renderer`](crate::Renderer) calls this once per frame for each cell covered by geometry.
/// Empty cells are filled with the scene clear color and never reach the shader.
///
/// `material` is currently always [`MaterialId::default()`]; the rasterizer does not track
/// per-cell materials yet.
pub trait CellShader: Send + Sync {
    fn shade_cell(&self, sample: &CellSample, material: MaterialId) -> TerminalCell;
}

/// Delegates to a [`GlyphEncoder`]; used for the built-in encoders.
pub struct SimpleCellShader<E: GlyphEncoder> {
    pub encoder: E,
    pub clear: glyphray_core::Rgb,
}

impl<E: GlyphEncoder> CellShader for SimpleCellShader<E> {
    fn shade_cell(&self, sample: &CellSample, _material: MaterialId) -> TerminalCell {
        self.encoder.encode(sample, self.clear)
    }
}
