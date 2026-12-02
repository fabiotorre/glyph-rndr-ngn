use glam::{Mat4, Vec4};
use glyphray_core::SubCellResolution;
use glyphray_math::{ndc_to_screen, CellAspectRatio};
use glyphray_scene::{Scene, SceneObject, Vertex};

use crate::buffer::CellRenderBuffer;
use crate::triangle::{barycentric, interpolate_depth, interpolate_vec3};

/// Rasterizer configuration (sub-cell layout and cell aspect).
#[derive(Debug, Clone, Copy)]
pub struct RasterConfig {
    pub sub_resolution: SubCellResolution,
    pub cell_aspect: CellAspectRatio,
}

impl Default for RasterConfig {
    fn default() -> Self {
        Self {
            sub_resolution: SubCellResolution::BRAILLE,
            cell_aspect: CellAspectRatio::default(),
        }
    }
}

#[derive(Default)]
pub struct Rasterizer {
    pub config: RasterConfig,
}

struct ClipVertex {
    screen: glam::Vec2,
    depth: f32,
    normal: glam::Vec3,
}

impl Rasterizer {
    pub fn new(config: RasterConfig) -> Self {
        Self { config }
    }

    pub fn render_scene(
        &self,
        scene: &Scene,
        width: usize,
        height: usize,
        buffer: &mut CellRenderBuffer,
    ) {
        buffer.clear();
        let view = scene.camera.view_matrix();
        let proj = scene
            .camera
            .projection(width, height, self.config.cell_aspect);
        let vp = proj * view;

        for object in &scene.objects {
            let model = object.transform.matrix();
            let mvp = vp * model;
            self.raster_object(object, mvp, model, scene, width, height, buffer);
        }
    }

    #[allow(clippy::too_many_arguments)]
    fn raster_object(
        &self,
        object: &SceneObject,
        mvp: Mat4,
        model: Mat4,
        scene: &Scene,
        width: usize,
        height: usize,
        buffer: &mut CellRenderBuffer,
    ) {
        let mesh = &object.mesh;
        let sub_w = self.config.sub_resolution.columns;
        let sub_h = self.config.sub_resolution.rows;
        let lighting = glyphray_scene::LightingModel;

        for tri in mesh.indices.chunks_exact(3) {
            let verts: [Vertex; 3] = [
                mesh.vertices[tri[0] as usize].clone(),
                mesh.vertices[tri[1] as usize].clone(),
                mesh.vertices[tri[2] as usize].clone(),
            ];

            let clip: [ClipVertex; 3] = verts.map(|v| {
                let clip4 = mvp * Vec4::new(v.position.x, v.position.y, v.position.z, 1.0);
                if clip4.w <= 0.0 {
                    return ClipVertex {
                        screen: glam::Vec2::splat(f32::NAN),
                        depth: f32::INFINITY,
                        normal: glam::Vec3::ZERO,
                    };
                }
                let inv_w = 1.0 / clip4.w;
                let ndc = glam::Vec2::new(clip4.x * inv_w, clip4.y * inv_w);
                let (sx, sy) = ndc_to_screen(ndc.x, ndc.y, width, height, self.config.cell_aspect);
                let depth = clip4.z * inv_w;
                let normal = model.transform_vector3(v.normal).normalize_or_zero();
                ClipVertex {
                    screen: glam::Vec2::new(sx, sy),
                    depth,
                    normal,
                }
            });

            if clip.iter().any(|v| v.screen.x.is_nan()) {
                continue;
            }

            let min_x = clip
                .iter()
                .map(|v| v.screen.x.floor() as i32)
                .min()
                .unwrap_or(0)
                .max(0);
            let max_x = clip
                .iter()
                .map(|v| v.screen.x.ceil() as i32)
                .max()
                .unwrap_or(0)
                .min(width as i32 - 1);
            let min_y = clip
                .iter()
                .map(|v| v.screen.y.floor() as i32)
                .min()
                .unwrap_or(0)
                .max(0);
            let max_y = clip
                .iter()
                .map(|v| v.screen.y.ceil() as i32)
                .max()
                .unwrap_or(0)
                .min(height as i32 - 1);

            if min_x > max_x || min_y > max_y {
                continue;
            }

            for cell_y in min_y..=max_y {
                for cell_x in min_x..=max_x {
                    for sub_y in 0..sub_h {
                        for sub_x in 0..sub_w {
                            let px = cell_x as f32 + (sub_x as f32 + 0.5) / sub_w as f32;
                            let py = cell_y as f32 + (sub_y as f32 + 0.5) / sub_h as f32;
                            let p = glam::Vec2::new(px, py);

                            let Some(w) =
                                barycentric(clip[0].screen, clip[1].screen, clip[2].screen, p)
                            else {
                                continue;
                            };

                            let depth =
                                interpolate_depth(w, clip[0].depth, clip[1].depth, clip[2].depth);
                            let normal =
                                interpolate_vec3(w, clip[0].normal, clip[1].normal, clip[2].normal)
                                    .normalize_or_zero();

                            let (color, _) = lighting.shade(&object.material, normal, &scene.light);

                            let sub_idx = sub_y * sub_w + sub_x;
                            let Some(cell) = buffer.cell_mut(cell_x as usize, cell_y as usize)
                            else {
                                continue;
                            };

                            let _ = cell.try_set_subcell(sub_idx, depth, color);
                        }
                    }

                    if let Some(cell) = buffer.cell_mut(cell_x as usize, cell_y as usize) {
                        if cell.sub_hit.iter().any(|h| *h) {
                            let mut min_lum = f32::MAX;
                            let mut bg = scene.clear_color;
                            for (i, hit) in cell.sub_hit.iter().enumerate() {
                                if *hit {
                                    let lum = cell.sub_colors[i].luminance();
                                    if lum < min_lum {
                                        min_lum = lum;
                                        bg = cell.sub_colors[i];
                                    }
                                }
                            }
                            cell.background = bg.lerp(scene.clear_color, 0.65);
                        }
                    }
                }
            }
        }
    }
}
