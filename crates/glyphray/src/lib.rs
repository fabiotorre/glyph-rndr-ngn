//! glyph-rndr-ngn public API — orchestrates scene → sub-cell raster → glyph → terminal.

mod renderer;
mod shader;

pub use glyphray_asset as asset;
pub use glyphray_core as core;
pub use glyphray_glyph as glyph;
pub use glyphray_math as math;
pub use glyphray_raster as raster;
pub use glyphray_scene as scene;
pub use glyphray_terminal as terminal;

pub use renderer::{EncoderKind, RenderConfig, Renderer};
pub use shader::{CellShader, SimpleCellShader};
