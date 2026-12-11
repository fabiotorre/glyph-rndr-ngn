use glam::{Mat4, Vec2, Vec3};
use glyphray_core::SubCellResolution;
use glyphray_math::{ndc_to_screen, CellAspectRatio};
use glyphray_scene::{Scene, SceneObject};

use crate::buffer::CellRenderBuffer;
use crate::clip::{clip_to_frustum, ClipVertex};
use crate::triangle::{interpolate_depth, interpolate_vec3, Barycentric};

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

struct ScreenVertex {
    screen: Vec2,
    depth: f32,
    /// World-space normal divided by clip-space `w`. Unlike the normal itself, this varies linearly
    /// across the screen; the scale drops out when the interpolated normal is normalized.
    normal_over_w: Vec3,
    /// World-space position divided by clip-space `w`, varying linearly across the screen like
    /// `normal_over_w`. Unlike a normal, a position's scale matters, so `inv_w` below is needed to
    /// recover it after interpolation.
    world_position_over_w: Vec3,
    inv_w: f32,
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
        buffer.clear(scene.clear_color);
        let view = scene.camera.view_matrix();
        let proj = scene
            .camera
            .projection(width, height, self.config.cell_aspect);
        let vp = proj * view;

        for object in &scene.objects {
            self.raster_object(object, vp, scene, width, height, buffer);
        }
    }

    fn raster_object(
        &self,
        object: &SceneObject,
        view_projection: Mat4,
        scene: &Scene,
        width: usize,
        height: usize,
        buffer: &mut CellRenderBuffer,
    ) {
        let mesh = &object.mesh;
        let model = object.transform.matrix();
        let mvp = view_projection * model;
        let normal_matrix = object.transform.normal_matrix();

        for indices in mesh.indices.chunks_exact(3) {
            let vertices = [0, 1, 2].map(|i| &mesh.vertices[indices[i] as usize]);
            let mut triangle = vertices.map(|vertex| ClipVertex {
                position: mvp * vertex.position.extend(1.0),
                normal: (normal_matrix * vertex.normal).normalize_or_zero(),
                world_position: model.transform_point3(vertex.position),
            });

            // Surfaces have two sides. Seen from behind, they are lit with reversed normals. This
            // compares the normals with the triangle's plane, not its winding, which files often
            // get wrong, nor the view direction, which smooth normals may lean away from.
            let [a, b, c] = vertices.map(|vertex| vertex.position);
            let face = (model.transform_vector3(b - a)).cross(model.transform_vector3(c - a));
            let to_camera = scene.camera.position - model.transform_point3(a);
            let normal_sum: Vec3 = triangle.iter().map(|vertex| vertex.normal).sum();
            if face.dot(to_camera) * face.dot(normal_sum) < 0.0 {
                for vertex in &mut triangle {
                    vertex.normal = -vertex.normal;
                }
            }

            let polygon: Vec<ScreenVertex> = clip_to_frustum(triangle)
                .into_iter()
                .map(|v| {
                    let inv_w = v.position.w.recip();
                    let ndc = v.position * inv_w;
                    ScreenVertex {
                        screen: ndc_to_screen(ndc.x, ndc.y, width, height).into(),
                        depth: ndc.z,
                        normal_over_w: v.normal * inv_w,
                        world_position_over_w: v.world_position * inv_w,
                        inv_w,
                    }
                })
                .collect();

            // Clipped polygons are convex, so a fan covers them.
            if let [first, rest @ ..] = &polygon[..] {
                for edge in rest.windows(2) {
                    let triangle = [first, &edge[0], &edge[1]];
                    self.raster_triangle(triangle, object, scene, width, height, buffer);
                }
            }
        }
    }

    fn raster_triangle(
        &self,
        triangle: [&ScreenVertex; 3],
        object: &SceneObject,
        scene: &Scene,
        width: usize,
        height: usize,
        buffer: &mut CellRenderBuffer,
    ) {
        let sub_w = self.config.sub_resolution.columns;
        let sub_h = self.config.sub_resolution.rows;
        let lighting = glyphray_scene::LightingModel;
        let [a, b, c] = triangle;
        let Some(barycentric) = Barycentric::new(a.screen, b.screen, c.screen) else {
            return;
        };

        let min_x = triangle
            .iter()
            .map(|v| v.screen.x.floor() as i32)
            .min()
            .unwrap_or(0)
            .max(0);
        let max_x = triangle
            .iter()
            .map(|v| v.screen.x.ceil() as i32)
            .max()
            .unwrap_or(0)
            .min(width as i32 - 1);
        let min_y = triangle
            .iter()
            .map(|v| v.screen.y.floor() as i32)
            .min()
            .unwrap_or(0)
            .max(0);
        let max_y = triangle
            .iter()
            .map(|v| v.screen.y.ceil() as i32)
            .max()
            .unwrap_or(0)
            .min(height as i32 - 1);

        if min_x > max_x || min_y > max_y {
            return;
        }

        for cell_y in min_y..=max_y {
            for cell_x in min_x..=max_x {
                let Some(cell) = buffer.cell_mut(cell_x as usize, cell_y as usize) else {
                    continue;
                };
                let mut changed = false;
                for sub_y in 0..sub_h {
                    for sub_x in 0..sub_w {
                        let px = cell_x as f32 + (sub_x as f32 + 0.5) / sub_w as f32;
                        let py = cell_y as f32 + (sub_y as f32 + 0.5) / sub_h as f32;
                        let Some(w) = barycentric.weights(Vec2::new(px, py)) else {
                            continue;
                        };

                        // Checked before shading, which is the expensive part.
                        let sub_idx = sub_y * sub_w + sub_x;
                        let depth = interpolate_depth(w, a.depth, b.depth, c.depth);
                        if depth >= cell.sub_depth[sub_idx] {
                            continue;
                        }

                        let normal =
                            interpolate_vec3(w, a.normal_over_w, b.normal_over_w, c.normal_over_w)
                                .normalize_or_zero();
                        let inv_w = interpolate_depth(w, a.inv_w, b.inv_w, c.inv_w);
                        let world_position = interpolate_vec3(
                            w,
                            a.world_position_over_w,
                            b.world_position_over_w,
                            c.world_position_over_w,
                        ) / inv_w;
                        let view = scene.camera.position - world_position;
                        let (color, _) =
                            lighting.shade(&object.material, normal, &scene.light, view);
                        changed |= cell.try_set_subcell(sub_idx, depth, color);
                    }
                }

                if changed {
                    let darkest = (cell.sub_hit.iter().zip(&cell.sub_colors))
                        .filter_map(|(hit, color)| hit.then_some(*color))
                        .min_by(|a, b| a.luminance().total_cmp(&b.luminance()));
                    if let Some(color) = darkest {
                        cell.background = color.lerp(scene.clear_color, 0.65);
                    }
                }
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use glyphray_core::{CellSample, Rgb};
    use glyphray_scene::{
        cube_face_quad, Camera, DirectionalLight, Material, Mesh, Transform, Vertex,
    };

    const WIDTH: usize = 80;
    const HEIGHT: usize = 40;

    /// Render one purely diffuse white object, lit from straight above.
    fn render(camera: Camera, mesh: Mesh, transform: Transform) -> CellRenderBuffer {
        let mut scene = Scene::new();
        scene.camera = camera;
        scene.light.direction = Vec3::NEG_Y;
        scene.push_object(SceneObject {
            mesh,
            transform,
            material: Material {
                base_color: Rgb::new(255, 255, 255),
                ambient: 0.0,
                diffuse: 1.0,
                ..Default::default()
            },
        });
        let rasterizer = Rasterizer::default();
        let resolution = rasterizer.config.sub_resolution;
        let mut buffer = CellRenderBuffer::new(WIDTH, HEIGHT, resolution, Rgb::BLACK);
        rasterizer.render_scene(&scene, WIDTH, HEIGHT, &mut buffer);
        buffer
    }

    fn fully_lit(cell: &CellSample) -> bool {
        cell.sub_hit.iter().all(|hit| *hit)
    }

    fn any_lit(buffer: &CellRenderBuffer) -> bool {
        buffer
            .iter()
            .any(|(_, _, cell)| cell.sub_hit.contains(&true))
    }

    /// Strip along -Z at `y`, from `z0` to `z1`, with normals blending from `n0` to `n1`.
    fn strip(half_width: f32, y: f32, z: [f32; 2], n: [Vec3; 2], segments: u32) -> Mesh {
        let mut mesh = Mesh::default();
        for i in 0..=segments {
            let t = i as f32 / segments as f32;
            for x in [-half_width, half_width] {
                mesh.vertices.push(Vertex {
                    position: Vec3::new(x, y, z[0] + (z[1] - z[0]) * t),
                    normal: n[0].lerp(n[1], t),
                    uv: Vec2::ZERO,
                });
            }
            if i < segments {
                let k = 2 * i;
                mesh.indices.extend([k, k + 1, k + 3, k, k + 3, k + 2]);
            }
        }
        mesh
    }

    #[test]
    fn floor_reaching_behind_the_camera_fills_the_lower_half() {
        let camera = Camera {
            position: Vec3::ZERO,
            target: Vec3::NEG_Z,
            ..Default::default()
        };
        let floor = strip(500.0, -1.0, [50.0, -90.0], [Vec3::Y; 2], 1);
        let buffer = render(camera, floor, Transform::default());
        for (x, y, cell) in buffer.iter() {
            // The horizon is in the middle; the floor's far edge ends just below it.
            if y > HEIGHT / 2 {
                assert!(fully_lit(cell), "hole at {x}, {y}");
            } else if y < HEIGHT / 2 {
                assert!(!cell.sub_hit.contains(&true), "stray hit at {x}, {y}");
            }
        }
    }

    #[test]
    fn only_geometry_between_near_and_far_is_drawn() {
        let camera = Camera::default();
        for (distance, visible) in [
            (-1.0, false),
            (camera.near * 0.5, false),
            (camera.near * 2.0, true),
            (camera.far * 0.9, true),
            (camera.far * 1.1, false),
        ] {
            // The quad sits half a unit in front of its origin.
            let scale = distance.abs();
            let transform = Transform {
                translation: camera.position + Vec3::NEG_Z * (distance + 0.5 * scale),
                scale: Vec3::splat(scale),
                ..Default::default()
            };
            let buffer = render(camera.clone(), cube_face_quad(Vec3::Z), transform);
            assert_eq!(any_lit(&buffer), visible, "distance {distance}");
        }
    }

    #[test]
    fn square_covers_twice_as_many_columns_as_rows() {
        // The default cells are twice as tall as wide.
        let buffer = render(
            Camera::default(),
            cube_face_quad(Vec3::Z),
            Transform::default(),
        );
        let lit = |x, y| buffer.cell(x, y).is_some_and(fully_lit);
        let columns = (0..WIDTH).filter(|&x| lit(x, HEIGHT / 2)).count();
        let rows = (0..HEIGHT).filter(|&y| lit(WIDTH / 2, y)).count();
        assert!(rows > 5);
        assert!(columns.abs_diff(rows * 2) <= 2, "{columns} x {rows}");
    }

    #[test]
    fn shading_does_not_depend_on_tessellation() {
        // A strip receding from the camera, where linear screen-space interpolation is far off.
        let normals = [Vec3::Y, Vec3::Z];
        let [coarse, fine] = [1, 200].map(|segments| {
            let mesh = strip(2.0, -1.0, [2.0, -18.0], normals, segments);
            render(Camera::default(), mesh, Transform::default())
        });
        assert!(any_lit(&coarse));
        for ((x, y, a), (_, _, b)) in coarse.iter().zip(fine.iter()) {
            for (a, b) in a.sub_colors.iter().zip(&b.sub_colors) {
                assert!(a.r.abs_diff(b.r) <= 2, "{a} vs {b} at {x}, {y}");
            }
        }
    }

    #[test]
    fn both_sides_of_a_surface_are_lit_by_what_they_face() {
        // A horizontal sheet under a light from above: bright from above, dark from below, no
        // matter which way its normals and winding go.
        for (normal, indices) in [
            (Vec3::Y, [0, 1, 3, 0, 3, 2]),
            (Vec3::Y, [0, 3, 1, 0, 2, 3]),
            (Vec3::NEG_Y, [0, 1, 3, 0, 3, 2]),
            (Vec3::NEG_Y, [0, 3, 1, 0, 2, 3]),
        ] {
            for (height, expected) in [(2.0, 255), (-2.0, 0)] {
                let mut mesh = strip(1.0, 0.0, [1.0, -1.0], [normal; 2], 1);
                mesh.indices = indices.to_vec();
                let camera = Camera {
                    position: Vec3::new(0.0, height, 2.0),
                    ..Default::default()
                };
                let buffer = render(camera, mesh, Transform::default());
                let cell = buffer.cell(WIDTH / 2, HEIGHT / 2).unwrap();
                assert!(fully_lit(cell));
                assert_eq!(cell.color.r, expected, "{normal} {indices:?} from {height}");
            }
        }
    }

    /// The specular highlight on a face tracks the camera's actual position, as Blinn–Phong
    /// predicts: it peaks when the camera sits on the light's mirror-reflection direction, and
    /// fades when the camera moves away from it at the same distance. A view vector that ignored
    /// the per-sub-cell world position (for example a stray `Vec3::ZERO`, which `shade` turns back
    /// into the light direction itself) would shine exactly as bright from either camera, since it
    /// would never see where the camera actually is.
    #[test]
    fn specular_highlight_tracks_the_true_view_direction() {
        // Quad faces +Z, centered at (0, 0, 0.5) (see `cube_face_quad`). Lit from an oblique
        // direction so the mirror-reflection direction isn't simply +Z either.
        let light = DirectionalLight {
            direction: Vec3::new(-0.6, 0.0, -0.8),
            color: Rgb::new(255, 255, 255),
            intensity: 1.0,
        };
        let material = Material {
            base_color: Rgb::new(40, 40, 40),
            ambient: 0.05,
            diffuse: 0.2,
            specular: 0.9,
            shininess: 64.0,
        };
        let target = Vec3::new(0.0, 0.0, 0.5);

        let render_from = |position: Vec3| {
            let mut scene = Scene::new();
            scene.camera = Camera {
                position,
                target,
                ..Default::default()
            };
            scene.light = light;
            scene.push_object(SceneObject {
                mesh: cube_face_quad(Vec3::Z),
                transform: Transform::default(),
                material,
            });
            let rasterizer = Rasterizer::default();
            let resolution = rasterizer.config.sub_resolution;
            let mut buffer = CellRenderBuffer::new(WIDTH, HEIGHT, resolution, Rgb::BLACK);
            rasterizer.render_scene(&scene, WIDTH, HEIGHT, &mut buffer);
            buffer.cell(WIDTH / 2, HEIGHT / 2).unwrap().color
        };

        // `light`'s direction mirrored off the +Z normal: the camera position where Blinn–Phong
        // predicts a dead-on highlight (H aligns exactly with N).
        let mirror_direction = Vec3::new(-0.6, 0.0, 0.8);
        let mirror_aligned = render_from(target + mirror_direction * 3.0);
        // Same distance from the face, but straight off it instead of along the mirror direction.
        let off_axis = render_from(target + Vec3::Z * 3.0);

        assert!(
            mirror_aligned.luminance() > off_axis.luminance(),
            "{mirror_aligned} vs {off_axis}"
        );
    }

    #[test]
    fn shading_follows_non_uniform_scale() {
        // Flattening a 45 degree slope turns its normal towards the light above.
        let slope = |height: f32| {
            let mut mesh = cube_face_quad(Vec3::Z);
            for vertex in &mut mesh.vertices {
                vertex.position.z = -vertex.position.y;
                vertex.position.y *= height;
                vertex.normal = Vec3::new(0.0, 1.0, height).normalize();
            }
            mesh
        };
        let scaled = Transform {
            scale: Vec3::new(1.0, 0.25, 1.0),
            ..Default::default()
        };
        let center = |mesh, transform| {
            let buffer = render(Camera::default(), mesh, transform);
            buffer.cell(WIDTH / 2, HEIGHT / 2).unwrap().color
        };
        let expected = center(slope(0.25), Transform::default());
        assert!(expected.r > 200);
        assert!(center(slope(1.0), scaled).r.abs_diff(expected.r) <= 1);
    }
}
