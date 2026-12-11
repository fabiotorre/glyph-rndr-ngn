use clap::ValueEnum;
use glyphray::{
    terminal::{TerminalFrame, TerminalSession},
    EncoderKind, RenderConfig, Renderer,
};
use glyphray_core::Rgb;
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
        cell_aspect: CellAspectRatio::new(cell_aspect, 1.0),
    }
}

/// Parse `--cell-aspect`: cell width divided by cell height.
pub fn parse_cell_aspect(value: &str) -> Result<f32, String> {
    match value.parse::<f32>() {
        Ok(aspect) if aspect.is_finite() && aspect > 0.0 => Ok(aspect),
        _ => Err("must be a number above 0".to_owned()),
    }
}

/// Match the renderer and frame to the terminal, which may have been resized.
pub fn fit_to_terminal(
    session: &TerminalSession,
    renderer: &mut Renderer,
    frame: &mut TerminalFrame,
) {
    let (width, height) = session.cell_size();
    if (frame.width, frame.height) != (width, height) {
        renderer.resize(width, height);
        *frame = TerminalFrame::new(width, height, Rgb::BLACK);
    }
}
