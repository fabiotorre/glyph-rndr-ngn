use glyphray_core::{GlyphRndrNgnError, MaterialId, Result, Rgb, SubCellResolution, TerminalCell};
use glyphray_glyph::{BrailleGlyphEncoder, HalfBlockGlyphEncoder, QuadrantGlyphEncoder};
use glyphray_math::CellAspectRatio;
use glyphray_raster::{CellRenderBuffer, RasterConfig, Rasterizer};
use glyphray_scene::Scene;
use glyphray_terminal::TerminalFrame;

use crate::shader::{CellShader, SimpleCellShader};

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

    /// Built-in shader that delegates to this kind's glyph encoder.
    ///
    /// Custom shaders can wrap it to adjust the result, then be installed with
    /// [`Renderer::set_cell_shader`] on a renderer using the same kind: the shader expects samples
    /// in this kind's [`sub_resolution`](Self::sub_resolution). `clear` is the background for
    /// samples without any coverage, which [`Renderer`] never passes to a shader.
    pub fn cell_shader(self, clear: Rgb) -> Box<dyn CellShader> {
        match self {
            Self::Braille => Box::new(SimpleCellShader {
                encoder: BrailleGlyphEncoder,
                clear,
            }),
            Self::HalfBlock => Box::new(SimpleCellShader {
                encoder: HalfBlockGlyphEncoder,
                clear,
            }),
            Self::Quadrant => Box::new(SimpleCellShader {
                encoder: QuadrantGlyphEncoder,
                clear,
            }),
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
    shader: Box<dyn CellShader>,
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
            shader: config.encoder.cell_shader(clear),
        }
    }

    /// Switch to a built-in encoder, replacing any shader set via [`Self::set_cell_shader`].
    pub fn set_encoder(&mut self, kind: EncoderKind) {
        // Rebuilt even when `kind` is unchanged, so a custom shader is always replaced.
        self.shader = kind.cell_shader(self.clear);
        if self.encoder == kind {
            return;
        }
        self.encoder = kind;
        let sub_resolution = kind.sub_resolution();
        self.raster.config.sub_resolution = sub_resolution;
        self.buffer = CellRenderBuffer::new(self.width, self.height, sub_resolution, self.clear);
    }

    /// Install a custom shader for lit cells.
    ///
    /// The sub-cell layout of the samples it receives is still that of the current
    /// [`EncoderKind`]; call [`Self::set_encoder`] first if the shader needs a different one.
    pub fn set_cell_shader(&mut self, shader: Box<dyn CellShader>) {
        self.shader = shader;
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
                // Only cells covered by geometry are shaded; the rest take the scene clear color.
                let cell = match self.buffer.cell(x, y) {
                    Some(sample) if sample.sub_hit.contains(&true) => {
                        self.shader.shade_cell(sample, MaterialId::default())
                    }
                    _ => TerminalCell::blank(scene.clear_color),
                };
                frame.set(x, y, cell);
            }
        }

        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use glyphray_core::{CellAttributes, CellSample};
    use glyphray_scene::{cube_face_quad, Camera, Material, SceneObject, Transform};

    const WIDTH: usize = 40;
    const HEIGHT: usize = 20;
    const CLEAR: Rgb = Rgb { r: 1, g: 2, b: 3 };

    struct FixedShader;

    impl FixedShader {
        fn cell() -> TerminalCell {
            TerminalCell {
                glyph: '@',
                foreground: Rgb::new(255, 0, 255),
                background: Rgb::new(0, 255, 0),
                attributes: CellAttributes::default(),
            }
        }
    }

    impl CellShader for FixedShader {
        fn shade_cell(&self, _sample: &CellSample, _material: MaterialId) -> TerminalCell {
            Self::cell()
        }
    }

    /// A single quad in the middle of the view, leaving the frame corners empty.
    fn quad_scene() -> Scene {
        let mut scene = Scene::new();
        scene.clear_color = CLEAR;
        scene.camera = Camera {
            position: glam::Vec3::new(0.0, 0.0, 2.6),
            target: glam::Vec3::ZERO,
            ..Default::default()
        };
        scene.push_object(SceneObject {
            mesh: cube_face_quad(glam::Vec3::Z),
            // Tilted, so that its edges cross cells and encoders give different results.
            transform: Transform {
                rotation: glam::Quat::from_rotation_z(0.5),
                ..Default::default()
            },
            material: Material::default(),
        });
        scene
    }

    fn render(renderer: &mut Renderer) -> TerminalFrame {
        let mut frame = TerminalFrame::new(WIDTH, HEIGHT, Rgb::BLACK);
        renderer.render(&quad_scene(), &mut frame).unwrap();
        frame
    }

    #[test]
    fn custom_shader_shades_exactly_the_lit_cells() {
        let mut renderer = Renderer::new(WIDTH, HEIGHT, RenderConfig::default());
        let builtin = render(&mut renderer);
        renderer.set_cell_shader(Box::new(FixedShader));
        let custom = render(&mut renderer);

        let blank = TerminalCell::blank(CLEAR);
        let lit = builtin.cells().iter().filter(|c| **c != blank).count();
        assert!(lit > 0 && lit < WIDTH * HEIGHT);

        for (before, after) in builtin.cells().iter().zip(custom.cells()) {
            if *before == blank {
                assert_eq!(*after, blank);
            } else {
                assert_eq!(*after, FixedShader::cell());
            }
        }
    }

    #[test]
    fn custom_shader_can_wrap_any_builtin() {
        const TINT: Rgb = Rgb { r: 255, g: 0, b: 0 };

        struct Tint(Box<dyn CellShader>);

        impl CellShader for Tint {
            fn shade_cell(&self, sample: &CellSample, material: MaterialId) -> TerminalCell {
                TerminalCell {
                    foreground: TINT,
                    ..self.0.shade_cell(sample, material)
                }
            }
        }

        for kind in [
            EncoderKind::Braille,
            EncoderKind::HalfBlock,
            EncoderKind::Quadrant,
        ] {
            let config = RenderConfig {
                encoder: kind,
                ..Default::default()
            };
            let mut renderer = Renderer::new(WIDTH, HEIGHT, config);
            let mut expected = render(&mut renderer);
            for cell in expected.cells_mut() {
                if *cell != TerminalCell::blank(CLEAR) {
                    cell.foreground = TINT;
                }
            }

            renderer.set_cell_shader(Box::new(Tint(kind.cell_shader(CLEAR))));
            assert_eq!(render(&mut renderer).cells(), expected.cells(), "{kind:?}");
        }
    }

    #[test]
    fn custom_shader_survives_resize() {
        let mut renderer = Renderer::new(1, 1, RenderConfig::default());
        renderer.set_cell_shader(Box::new(FixedShader));
        renderer.resize(WIDTH, HEIGHT);
        assert!(render(&mut renderer).cells().contains(&FixedShader::cell()));
    }

    #[test]
    fn cell_aspect_can_change_later() {
        let config = RenderConfig {
            cell_aspect: CellAspectRatio::new(1.0, 1.0),
            ..Default::default()
        };
        let mut renderer = Renderer::new(WIDTH, HEIGHT, config.clone());
        let square = render(&mut renderer);
        renderer.set_cell_aspect(CellAspectRatio::default());
        let tall = render(&mut renderer);
        assert_ne!(tall.cells(), square.cells());

        renderer.set_cell_aspect(config.cell_aspect);
        assert_eq!(render(&mut renderer).cells(), square.cells());
    }

    #[test]
    fn frame_must_match_in_both_dimensions() {
        let mut renderer = Renderer::new(WIDTH, HEIGHT, RenderConfig::default());
        for (width, height) in [(WIDTH + 1, HEIGHT), (WIDTH, HEIGHT + 1), (HEIGHT, WIDTH)] {
            let mut frame = TerminalFrame::new(width, height, Rgb::BLACK);
            let result = renderer.render(&quad_scene(), &mut frame);
            assert!(matches!(
                result,
                Err(GlyphRndrNgnError::InvalidDimensions { width: w, height: h })
                    if (w, h) == (width, height)
            ));
        }
    }

    #[test]
    fn renders_at_any_size_after_resize() {
        let mut renderer = Renderer::new(WIDTH, HEIGHT, RenderConfig::default());
        for (width, height) in [(0, 0), (0, 5), (5, 0), (1, 1), (200, 3), (3, 200)] {
            renderer.resize(width, height);
            let mut frame = TerminalFrame::new(width, height, Rgb::BLACK);
            renderer.render(&quad_scene(), &mut frame).unwrap();
        }
    }

    #[test]
    fn unusual_cameras_and_transforms_do_not_panic() {
        let values = [0.0, -1.0, 1e-30, 1e30, f32::INFINITY, f32::NAN];
        let mut renderer = Renderer::new(WIDTH, HEIGHT, RenderConfig::default());
        let mut frame = TerminalFrame::new(WIDTH, HEIGHT, Rgb::BLACK);
        for value in values {
            let mut scenes = vec![quad_scene(); 8];
            scenes[0].camera.position = glam::Vec3::splat(value);
            scenes[1].camera.target = glam::Vec3::splat(value);
            scenes[2].camera.up = glam::Vec3::splat(value);
            scenes[3].camera.fov_y_deg = value;
            scenes[4].camera.near = value;
            scenes[5].camera.far = value;
            scenes[6].objects[0].transform.scale = glam::Vec3::splat(value);
            scenes[7].light.direction = glam::Vec3::splat(value);
            for scene in &scenes {
                renderer.render(scene, &mut frame).unwrap();
            }
        }
    }

    #[test]
    fn set_encoder_replaces_custom_shader() {
        // Braille is the starting encoder, so this covers both the same and a different kind.
        for kind in [
            EncoderKind::Braille,
            EncoderKind::HalfBlock,
            EncoderKind::Quadrant,
        ] {
            let config = RenderConfig {
                encoder: kind,
                ..Default::default()
            };
            let expected = render(&mut Renderer::new(WIDTH, HEIGHT, config));

            let mut renderer = Renderer::new(WIDTH, HEIGHT, RenderConfig::default());
            renderer.set_cell_shader(Box::new(FixedShader));
            renderer.set_encoder(kind);
            assert_eq!(render(&mut renderer).cells(), expected.cells());
        }
    }
}
