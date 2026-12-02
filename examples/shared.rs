use clap::ValueEnum;
use glyphray::{EncoderKind, RenderConfig};
use glyphray_math::CellAspectRatio;

#[derive(Clone, Copy, Debug, ValueEnum)]
pub enum EncoderArg {
    Braille,
    HalfBlock,
    Quadrant,
}

impl From<EncoderArg> for EncoderKind {
    fn from(value: EncoderArg) -> Self {
        match value {
            EncoderArg::Braille => EncoderKind::Braille,
            EncoderArg::HalfBlock => EncoderKind::HalfBlock,
            EncoderArg::Quadrant => EncoderKind::Quadrant,
        }
    }
}

pub fn render_config(encoder: EncoderArg, cell_aspect: f32) -> RenderConfig {
    RenderConfig {
        encoder: encoder.into(),
        cell_aspect: CellAspectRatio::new(cell_aspect, 2.0),
    }
}
