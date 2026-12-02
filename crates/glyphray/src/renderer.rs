use glyphray_core::{GlyphRndrNgnError, Result, Rgb, SubCellResolution};
use glyphray_glyph::{
    BrailleGlyphEncoder, GlyphEncoder, HalfBlockGlyphEncoder, QuadrantGlyphEncoder,
};
use glyphray_math::CellAspectRatio;
use glyphray_raster::{CellRenderBuffer, RasterConfig, Rasterizer};
use glyphray_scene::Scene;
use glyphray_terminal::TerminalFrame;

#[derive(Debug, Clone)]
pub struct RenderConfig {
    pub cell_aspect: CellAspectRatio,
    pub encoder: EncoderKind,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum EncoderKind {
    Braille,
    HalfBlock,
    Quadrant,
}

impl Default for RenderConfig {
    fn default() -> Self {
        Self {
            cell_aspect: CellAspectRatio::default(),
            encoder: EncoderKind::Braille,
        }
    }
}

impl EncoderKind {
    pub fn sub_resolution(self) -> SubCellResolution {
        match self {
            Self::Braille => SubCellResolution::BRAILLE,
            Self::HalfBlock => SubCellResolution::HALF_BLOCK,
            Self::Quadrant => SubCellResolution::QUADRANT,
        }
    }
}

pub struct Renderer {
    raster: Rasterizer,
    buffer: CellRenderBuffer,
    width: usize,
    height: usize,
    clear: Rgb,
    encoder: EncoderKind,
    braille: BrailleGlyphEncoder,
    half: HalfBlockGlyphEncoder,
    quadrant: QuadrantGlyphEncoder,
}

impl Renderer {
    pub fn new(width: usize, height: usize, config: RenderConfig) -> Self {
        let sub_resolution = config.encoder.sub_resolution();
        let raster = Rasterizer::new(RasterConfig {
            sub_resolution,
            cell_aspect: config.cell_aspect,
        });
        let clear = Rgb::new(12, 14, 28);

        Self {
            buffer: CellRenderBuffer::new(width, height, sub_resolution, clear),
            raster,
            width,
            height,
            clear,
            encoder: config.encoder,
            braille: BrailleGlyphEncoder,
            half: HalfBlockGlyphEncoder,
            quadrant: QuadrantGlyphEncoder,
        }
    }

    pub fn set_encoder(&mut self, kind: EncoderKind) {
        if self.encoder == kind {
            return;
        }
        self.encoder = kind;
        let sub_resolution = kind.sub_resolution();
        self.raster.config.sub_resolution = sub_resolution;
        self.buffer = CellRenderBuffer::new(self.width, self.height, sub_resolution, self.clear);
    }

    pub fn set_cell_aspect(&mut self, aspect: CellAspectRatio) {
        self.raster.config.cell_aspect = aspect;
    }

    pub fn resize(&mut self, width: usize, height: usize) {
        self.width = width;
        self.height = height;
        self.buffer =
            CellRenderBuffer::new(width, height, self.encoder.sub_resolution(), self.clear);
    }

    fn encode_cell(
        &self,
        sample: &glyphray_core::CellSample,
        clear: Rgb,
    ) -> glyphray_core::TerminalCell {
        match self.encoder {
            EncoderKind::HalfBlock => self.half.encode(sample, clear),
            EncoderKind::Quadrant => self.quadrant.encode(sample, clear),
            EncoderKind::Braille => self.braille.encode(sample, clear),
        }
    }

    pub fn render(&mut self, scene: &Scene, frame: &mut TerminalFrame) -> Result<()> {
        if frame.width != self.width || frame.height != self.height {
            return Err(GlyphRndrNgnError::InvalidDimensions {
                width: frame.width,
                height: frame.height,
            });
        }

        self.raster
            .render_scene(scene, self.width, self.height, &mut self.buffer);

        for y in 0..self.height {
            for x in 0..self.width {
                let cell = if let Some(sample) = self.buffer.cell(x, y) {
                    self.encode_cell(sample, scene.clear_color)
                } else {
                    glyphray_core::TerminalCell::blank(scene.clear_color)
                };
                frame.set(x, y, cell);
            }
        }

        Ok(())
    }
}
