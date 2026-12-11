//! Checks the renderer against a reference that shares none of its geometry code.
//!
//! The reference casts one ray per sub-cell straight from the camera parameters, in `f64`: no
//! matrices, clipping, screen-space interpolation or depth buffer. Scenes are random but
//! reproducible.

use glam::{DQuat, DVec3, EulerRot, Quat, Vec2, Vec3};
use glyphray::core::{Rgb, TerminalCell};
use glyphray::math::CellAspectRatio;
use glyphray::raster::{CellRenderBuffer, RasterConfig, Rasterizer};
use glyphray::scene::{Camera, DirectionalLight, Material, Mesh, Scene, SceneObject};
use glyphray::scene::{Transform, Vertex};
use glyphray::terminal::TerminalFrame;
use glyphray::{EncoderKind, RenderConfig, Renderer};

const SCENES: u32 = 60;
const WIDTH: usize = 24;
const HEIGHT: usize = 12;
const ENCODERS: [EncoderKind; 3] = [
    EncoderKind::Braille,
    EncoderKind::HalfBlock,
    EncoderKind::Quadrant,
];

/// Results may differ by this much from rounding alone.
const COLOR_TOLERANCE: f64 = 2.0;
const DEPTH_TOLERANCE: f64 = 2e-5;

// ---------------------------------------------------------------- random scenes

struct Random(u64);

impl Random {
    fn new(seed: u32) -> Self {
        Self(u64::from(seed).wrapping_mul(0x9e37_79b9_7f4a_7c15) | 1)
    }

    /// Xorshift; uniform in `[low, high)`.
    fn range(&mut self, low: f32, high: f32) -> f32 {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 7;
        self.0 ^= self.0 << 17;
        low + (high - low) * ((self.0 >> 40) as f32 / (1u32 << 24) as f32)
    }

    fn chance(&mut self, probability: f32) -> bool {
        self.range(0.0, 1.0) < probability
    }

    fn vec3(&mut self, extent: f32) -> Vec3 {
        Vec3::from_array([0; 3].map(|_| self.range(-extent, extent)))
    }

    fn color(&mut self) -> Rgb {
        let [r, g, b] = [0; 3].map(|_| self.range(0.0, 256.0) as u8);
        Rgb::new(r, g, b)
    }

    fn rotation(&mut self) -> Quat {
        let [a, b, c] = [0; 3].map(|_| self.range(-3.1, 3.1));
        Quat::from_euler(EulerRot::XYZ, a, b, c)
    }
}

/// Unconnected triangles, with vertex normals that vary across each of them.
fn triangle_soup(random: &mut Random) -> Mesh {
    let mut mesh = Mesh::default();
    for _ in 0..random.range(3.0, 12.0) as u32 {
        let center = random.vec3(1.0);
        let normal = random.vec3(1.0).normalize_or(Vec3::Y);
        for _ in 0..3 {
            mesh.indices.push(mesh.vertices.len() as u32);
            mesh.vertices.push(Vertex {
                position: center + random.vec3(1.0),
                normal: (normal + random.vec3(0.4)).normalize(),
                uv: Vec2::ZERO,
            });
        }
    }
    mesh
}

/// Closed unit sphere. Many triangles are smaller than a sub-cell, and any crack shows.
fn sphere(rings: u32) -> Mesh {
    use std::f32::consts::{PI, TAU};
    let segments = rings * 2;
    let mut mesh = Mesh::default();
    for ring in 0..=rings {
        for segment in 0..segments {
            let (latitude, longitude) = (
                PI * ring as f32 / rings as f32,
                TAU * segment as f32 / segments as f32,
            );
            let position = Vec3::new(
                latitude.sin() * longitude.cos(),
                latitude.cos(),
                latitude.sin() * longitude.sin(),
            );
            mesh.vertices.push(Vertex {
                position,
                normal: position,
                uv: Vec2::ZERO,
            });
            if ring < rings {
                let next = (segment + 1) % segments;
                let [a, b] = [ring * segments, (ring + 1) * segments];
                mesh.indices.extend([
                    a + segment,
                    a + next,
                    b + next,
                    a + segment,
                    b + next,
                    b + segment,
                ]);
            }
        }
    }
    mesh
}

/// `flat` objects have a single color each, regardless of the light.
fn random_scene(seed: u32, flat: bool) -> Scene {
    let random = &mut Random::new(seed + 1);
    let near = random.range(0.02, 0.5);
    let mut scene = Scene {
        camera: Camera {
            position: random.vec3(3.0),
            target: random.vec3(1.0),
            up: Vec3::Y,
            fov_y_deg: random.range(20.0, 110.0),
            near,
            far: random.range(4.0, 100.0),
        },
        light: DirectionalLight {
            direction: random.vec3(1.0).normalize_or(Vec3::NEG_Y),
            color: random.color(),
            intensity: random.range(0.5, 1.2),
        },
        clear_color: random.color(),
        objects: Vec::new(),
    };
    for _ in 0..random.range(2.0, 7.0) as u32 {
        let mesh = if random.chance(0.15) {
            sphere(6)
        } else {
            triangle_soup(random)
        };
        // Some objects are far larger than the view, some are mirrored.
        let size = if random.chance(0.2) { 40.0 } else { 1.5 };
        let scale = [0; 3]
            .map(|_| random.range(0.1, 1.0) * size * if random.chance(0.2) { -1.0 } else { 1.0 });
        scene.push_object(SceneObject {
            mesh,
            transform: Transform {
                translation: random.vec3(2.0),
                rotation: random.rotation(),
                scale: Vec3::from_array(scale),
            },
            material: Material {
                base_color: random.color(),
                ambient: if flat { 1.0 } else { random.range(0.0, 0.5) },
                diffuse: if flat { 0.0 } else { random.range(0.3, 1.0) },
                // `flat` objects must show a single color regardless of the light to satisfy
                // `displayed_cells_match_reference`'s "at most two colors per cell" check, and a
                // view-dependent specular term would break that; everything else gets one, so the
                // reference's independent Blinn-Phong math (below) is exercised too.
                specular: if flat { 0.0 } else { random.range(0.0, 1.0) },
                shininess: random.range(1.0, 160.0),
            },
        });
    }
    scene
}

// ---------------------------------------------------------------- reference

struct Reference {
    /// World-space corners and normals, and the index of the object they belong to.
    triangles: Vec<([DVec3; 3], [DVec3; 3], usize)>,
    origin: DVec3,
    forward: DVec3,
    right: DVec3,
    up: DVec3,
    scene: Scene,
}

#[derive(Clone, Copy)]
struct Hit {
    /// `None` for the clear color.
    depth: Option<f64>,
    color: [f64; 3],
}

fn channels(color: Rgb) -> [f64; 3] {
    [color.r, color.g, color.b].map(f64::from)
}

impl Reference {
    fn new(scene: &Scene, cell_aspect: f64) -> Self {
        let mut triangles = Vec::new();
        for (index, object) in scene.objects.iter().enumerate() {
            let rotation: DQuat = object.transform.rotation.as_dquat().normalize();
            let scale = object.transform.scale.as_dvec3();
            let translation = object.transform.translation.as_dvec3();
            for triangle in object.mesh.indices.chunks_exact(3) {
                let vertex = |i: usize| &object.mesh.vertices[triangle[i] as usize];
                triangles.push((
                    [0, 1, 2]
                        .map(|i| rotation * (vertex(i).position.as_dvec3() * scale) + translation),
                    [0, 1, 2]
                        .map(|i| (rotation * (vertex(i).normal.as_dvec3() / scale)).normalize()),
                    index,
                ));
            }
        }

        let camera = &scene.camera;
        let origin = camera.position.as_dvec3();
        let forward = (camera.target.as_dvec3() - origin).normalize();
        let right = forward.cross(camera.up.as_dvec3()).normalize();
        let up = right.cross(forward);
        let half_height = (f64::from(camera.fov_y_deg).to_radians() / 2.0).tan();
        let half_width = half_height * WIDTH as f64 * cell_aspect / HEIGHT as f64;
        Self {
            triangles,
            origin,
            forward,
            right: right * half_width,
            up: up * half_height,
            scene: scene.clone(),
        }
    }

    /// What is visible at a point of the frame, in cells from the top left.
    fn trace(&self, x: f64, y: f64) -> Hit {
        // The forward component is 1, so distances along the ray are view-space depths.
        let ray = self.forward
            + self.right * (2.0 * x / WIDTH as f64 - 1.0)
            + self.up * (1.0 - 2.0 * y / HEIGHT as f64);
        let (near, far) = (
            f64::from(self.scene.camera.near),
            f64::from(self.scene.camera.far),
        );

        let mut nearest = far;
        let mut hit = None;
        for (corners, normals, object) in &self.triangles {
            // Möller–Trumbore intersection.
            let (ab, ac) = (corners[1] - corners[0], corners[2] - corners[0]);
            let p = ray.cross(ac);
            let determinant = ab.dot(p);
            let to_origin = self.origin - corners[0];
            let q = to_origin.cross(ab);
            let b = to_origin.dot(p) / determinant;
            let c = ray.dot(q) / determinant;
            let t = ac.dot(q) / determinant;
            if b >= 0.0 && c >= 0.0 && b + c <= 1.0 && t >= near && t < nearest {
                nearest = t;
                let normal = normals[0] * (1.0 - b - c) + normals[1] * b + normals[2] * c;
                // The side of the triangle that the ray hits.
                let face = ab.cross(ac);
                let side = if face.dot(ray) < 0.0 { face } else { -face };
                let outwards = (normals[0] + normals[1] + normals[2]).dot(side) >= 0.0;
                hit = Some((
                    normal.normalize() * if outwards { 1.0 } else { -1.0 },
                    *object,
                ));
            }
        }

        let Some((normal, object)) = hit else {
            return Hit {
                depth: None,
                color: channels(self.scene.clear_color),
            };
        };
        let (material, light) = (&self.scene.objects[object].material, &self.scene.light);
        let l = (-light.direction.as_dvec3()).normalize();
        let lambert = normal.dot(l).max(0.0);
        let diffuse = f64::from(material.diffuse) * f64::from(light.intensity) * lambert;
        let lit = f64::from(material.ambient) + diffuse;

        // Blinn-Phong half vector, mirroring `glyphray_scene::LightingModel::shade` exactly: the
        // view direction is from the hit point (origin + nearest * ray) toward the camera.
        let view = (-ray * nearest).normalize_or_zero();
        let h = (l + view).normalize_or_zero();
        let ndoth = normal.dot(h).max(0.0);
        let specular = if lambert > 0.0 {
            ndoth.powf(f64::from(material.shininess))
                * f64::from(material.specular)
                * f64::from(light.intensity)
        } else {
            0.0
        };

        let (base, tint) = (channels(material.base_color), channels(light.color));
        let scale = |c: f64| (c / 255.0 * lit).clamp(0.0, 1.0);
        Hit {
            depth: Some(far * (nearest - near) / (nearest * (far - near))),
            color: [0, 1, 2].map(|i| {
                (scale(base[i]) * tint[i] / 255.0 + specular * tint[i] / 255.0).clamp(0.0, 1.0)
                    * 255.0
            }),
        }
    }

    /// Trace a point and its immediate surroundings. Right on an edge, the answer depends on
    /// rounding, and these are the results that would all be acceptable.
    fn trace_around(&self, x: f64, y: f64) -> [Hit; 5] {
        const OFFSET: f64 = 2e-3;
        [
            (0.0, 0.0),
            (-1.0, -1.0),
            (1.0, -1.0),
            (-1.0, 1.0),
            (1.0, 1.0),
        ]
            .map(|(dx, dy)| self.trace(x + dx * OFFSET, y + dy * OFFSET))
    }
}

/// Whether `value` lies within the range of `accepted`, give or take `tolerance`.
fn within(value: f64, accepted: impl Iterator<Item = f64> + Clone, tolerance: f64) -> bool {
    let low = accepted.clone().fold(f64::INFINITY, f64::min);
    let high = accepted.fold(f64::NEG_INFINITY, f64::max);
    (low - tolerance..=high + tolerance).contains(&value)
}

fn color_within(color: Rgb, accepted: &[Hit], tolerance: f64) -> bool {
    let color = channels(color);
    (0..3).all(|i| within(color[i], accepted.iter().map(|hit| hit.color[i]), tolerance))
}

fn random_aspect(seed: u32) -> f32 {
    Random::new(seed + 1000).range(0.3, 1.2)
}

/// Calls `check(cell_x, cell_y, sub_index, accepted)` for all sub-cells.
fn for_each_subcell(
    reference: &Reference,
    encoder: EncoderKind,
    mut check: impl FnMut(usize, usize, usize, [Hit; 5]),
) {
    let resolution = encoder.sub_resolution();
    for y in 0..HEIGHT {
        for x in 0..WIDTH {
            for sub in 0..resolution.subcell_count() {
                let (sub_x, sub_y) = (sub % resolution.columns, sub / resolution.columns);
                let px = x as f64 + (sub_x as f64 + 0.5) / resolution.columns as f64;
                let py = y as f64 + (sub_y as f64 + 0.5) / resolution.rows as f64;
                check(x, y, sub, reference.trace_around(px, py));
            }
        }
    }
}

// ---------------------------------------------------------------- tests

#[test]
fn rasterizer_matches_reference() {
    let (mut total, mut covered, mut ambiguous, mut failures) = (0, 0, 0, Vec::new());
    for seed in 0..SCENES {
        let scene = random_scene(seed, false);
        let encoder = ENCODERS[seed as usize % 3];
        let aspect = random_aspect(seed);
        let reference = Reference::new(&scene, f64::from(aspect));

        let rasterizer = Rasterizer::new(RasterConfig {
            sub_resolution: encoder.sub_resolution(),
            cell_aspect: CellAspectRatio::new(aspect, 1.0),
        });
        let mut buffer = CellRenderBuffer::new(WIDTH, HEIGHT, encoder.sub_resolution(), Rgb::BLACK);
        rasterizer.render_scene(&scene, WIDTH, HEIGHT, &mut buffer);

        for_each_subcell(&reference, encoder, |x, y, sub, accepted| {
            let cell = buffer.cell(x, y).unwrap();
            let depth = cell.sub_hit[sub].then_some(f64::from(cell.sub_depth[sub]));
            let hits = accepted.iter().filter(|hit| hit.depth.is_some()).count();
            total += 1;
            covered += usize::from(hits == accepted.len());
            ambiguous += usize::from(hits != 0 && hits != accepted.len());

            let matches = match depth {
                None => hits < accepted.len(),
                Some(depth) => {
                    let depths = accepted.iter().filter_map(|hit| hit.depth);
                    hits > 0
                        && within(depth, depths, DEPTH_TOLERANCE)
                        && color_within(cell.sub_colors[sub], &accepted, COLOR_TOLERANCE)
                }
            };
            if !matches {
                failures.push(format!(
                    "scene {seed} cell {x},{y} sub {sub}: got {depth:?} {}, expected {:?} {:?}",
                    cell.sub_colors[sub], accepted[0].depth, accepted[0].color
                ));
            }
        });
    }

    println!("{total} sub-cells, {covered} covered, {ambiguous} ambiguous");
    assert!(covered > total / 5, "scenes are too empty to test much");
    assert!(ambiguous < total / 50, "too many sub-cells accept anything");
    let shown = failures
        .iter()
        .take(20)
        .cloned()
        .collect::<Vec<_>>()
        .join("\n");
    assert!(
        failures.is_empty(),
        "{} mismatches:\n{shown}",
        failures.len()
    );
}

/// Whether a sub-cell has the foreground color, going by the glyph's definition in Unicode.
fn is_lit(cell: &TerminalCell, encoder: EncoderKind, sub: usize) -> bool {
    match encoder {
        EncoderKind::Braille if cell.glyph == ' ' => false,
        EncoderKind::Braille => {
            // Dots are numbered down the columns, with the fourth row added last.
            let bit = [0, 3, 1, 4, 2, 5, 6, 7][sub];
            (cell.glyph as u32 - 0x2800) >> bit & 1 == 1
        }
        _ => {
            let quadrants = match cell.glyph {
                ' ' => "....",
                '▘' => "#...",
                '▝' => ".#..",
                '▖' => "..#.",
                '▗' => "...#",
                '▀' => "##..",
                '▄' => "..##",
                '▌' => "#.#.",
                '▐' => ".#.#",
                '▚' => "#..#",
                '▞' => ".##.",
                '▛' => "###.",
                '▜' => "##.#",
                '▙' => "#.##",
                '▟' => ".###",
                '█' => "####",
                other => panic!("unexpected glyph {other}"),
            };
            let columns = encoder.sub_resolution().columns;
            quadrants.as_bytes()[sub / columns * 2 + sub % columns] == b'#'
        }
    }
}

/// With one color per object, any cell showing at most two of them can be displayed exactly.
#[test]
fn displayed_cells_match_reference() {
    let (mut two_colors, mut failures) = ([0; 3], Vec::new());
    for seed in 0..SCENES {
        let scene = random_scene(seed, true);
        let encoder = ENCODERS[seed as usize % 3];
        let aspect = random_aspect(seed);
        let reference = Reference::new(&scene, f64::from(aspect));

        let config = RenderConfig {
            encoder,
            cell_aspect: CellAspectRatio::new(aspect, 1.0),
        };
        let mut frame = TerminalFrame::new(WIDTH, HEIGHT, Rgb::BLACK);
        Renderer::new(WIDTH, HEIGHT, config)
            .render(&scene, &mut frame)
            .unwrap();

        let mut cell_hits = vec![Vec::new(); WIDTH * HEIGHT];
        for_each_subcell(&reference, encoder, |x, y, _, accepted| {
            cell_hits[y * WIDTH + x].push(accepted);
        });
        for (i, hits) in cell_hits.iter().enumerate() {
            let mut colors: Vec<[f64; 3]> = Vec::new();
            for hit in hits.iter().flatten() {
                if !colors.contains(&hit.color) {
                    colors.push(hit.color);
                }
            }
            if colors.len() > 2 {
                continue;
            }
            two_colors[seed as usize % 3] += usize::from(colors.len() == 2);

            // Braille averages surfaces of nearly the same color to keep its dot pattern intact.
            let fully_covered = hits.iter().flatten().all(|hit| hit.depth.is_some());
            let contrast = (0..3)
                .map(|i| (colors[0][i] - colors[colors.len() - 1][i]).abs())
                .fold(0.0, f64::max);
            let averaged = encoder == EncoderKind::Braille && fully_covered && contrast < 33.0;
            let tolerance = COLOR_TOLERANCE + if averaged { contrast } else { 0.0 };

            let cell = &frame.cells()[i];
            for (sub, accepted) in hits.iter().enumerate() {
                let mut accepted = *accepted;
                let shown = if is_lit(cell, encoder, sub) {
                    cell.foreground
                } else {
                    // Behind braille dots, surfaces are dimmed towards the clear color.
                    if encoder == EncoderKind::Braille && fully_covered {
                        let clear = channels(scene.clear_color);
                        for hit in &mut accepted {
                            hit.color = [0, 1, 2].map(|i| hit.color[i] * 0.35 + clear[i] * 0.65);
                        }
                    }
                    cell.background
                };
                if !color_within(shown, &accepted, tolerance) {
                    failures.push(format!(
                        "{encoder:?} scene {seed} cell {},{} sub {sub}: shows {shown}, expected {:?}",
                        i % WIDTH,
                        i / WIDTH,
                        accepted[0].color
                    ));
                }
            }
        }
    }

    println!("cells with two colors, per encoder: {two_colors:?}");
    assert!(two_colors.iter().all(|count| *count > 100));
    let shown = failures
        .iter()
        .take(20)
        .cloned()
        .collect::<Vec<_>>()
        .join("\n");
    assert!(
        failures.is_empty(),
        "{} mismatches:\n{shown}",
        failures.len()
    );
}
