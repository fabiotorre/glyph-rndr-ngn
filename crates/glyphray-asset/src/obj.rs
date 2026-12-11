use std::collections::HashMap;
use std::io::ErrorKind;
use std::path::Path;

use glam::{Vec2, Vec3};
use glyphray_core::{GlyphRndrNgnError, Result};
use glyphray_math::Aabb;
use glyphray_scene::{Mesh, Vertex};

use crate::mtl::{parse_mtl, MaterialLibrary};
use crate::text::{for_each_statement, parse_floats, read_text, values};
use crate::triangulate::{area_normal, triangulate};
use crate::LoadedModel;

/// Load a Wavefront OBJ file and the MTL files it references.
///
/// **Meshes.** Faces are collected into one mesh per combination of object (`o`), group (`g`) and
/// material (`usemtl`), because a mesh is drawn with a single material. Polygons of any size are
/// triangulated, including concave ones.
///
/// **Normals and UVs.** Normals and texture coordinates in the file are used as they are. Missing
/// normals are computed following the file's smoothing groups: faces in the same group (`s 1`)
/// share normals averaged by angle, and all others are flat shaded, which is the format's default. Missing
/// UVs are zero.
///
/// **Materials.** The diffuse color (`Kd`) becomes
/// [`Material::base_color`](glyphray_scene::Material::base_color). Faces get
/// [`Material::default`](glyphray_scene::Material) if they name no material, if the material is
/// not defined, or if the MTL file does not exist.
///
/// Everything else in the file, such as lines, curves and textures, is ignored.
///
/// # Errors
///
/// [`GlyphRndrNgnError::AssetIo`] if a file cannot be read, and [`GlyphRndrNgnError::AssetParse`]
/// if one is malformed or the OBJ has no faces. Both name the file concerned.
pub fn load_obj(path: impl AsRef<Path>) -> Result<LoadedModel> {
    let path = path.as_ref();
    let source = read_text(path)?;
    parse_obj(&source, path, |name| {
        // Files exported on Windows may use its separator, which Windows itself does not insist on.
        let path = path.with_file_name(name.replace('\\', "/"));
        match read_text(&path) {
            Ok(source) => parse_mtl(&source, &path).map(Some),
            Err(GlyphRndrNgnError::AssetIo { source, .. })
            if source.kind() == ErrorKind::NotFound =>
                {
                    Ok(None)
                }
            Err(err) => Err(err),
        }
    })
}

/// Indices into the file's position, UV and normal lists.
struct Corner {
    position: usize,
    uv: Option<usize>,
    normal: Option<usize>,
}

struct Face {
    mesh: usize,
    /// Smoothing group, if any.
    smoothing: Option<u32>,
    corners: Vec<Corner>,
    /// Indices into `corners`.
    triangles: Vec<[usize; 3]>,
    /// Unit length, or zero if the face has no area.
    normal: Vec3,
}

/// Where a vertex normal comes from. Corners that agree on this, position and UV share a vertex.
#[derive(Clone, Copy, PartialEq, Eq, Hash)]
enum NormalSource {
    File(usize),
    SmoothingGroup(u32),
    Face(usize),
}

#[derive(Clone, Default, PartialEq, Eq, Hash)]
struct MeshKey {
    object: String,
    group: String,
    material: String,
}

/// `load_mtl` returns `None` for a library that does not exist.
fn parse_obj(
    source: &str,
    path: &Path,
    mut load_mtl: impl FnMut(&str) -> Result<Option<MaterialLibrary>>,
) -> Result<LoadedModel> {
    let mut positions: Vec<Vec3> = Vec::new();
    let mut uvs: Vec<Vec2> = Vec::new();
    let mut normals: Vec<Vec3> = Vec::new();
    let mut faces: Vec<Face> = Vec::new();
    let mut materials = MaterialLibrary::new();

    let mut mesh_keys: Vec<MeshKey> = Vec::new();
    let mut mesh_indices: HashMap<MeshKey, usize> = HashMap::new();
    let mut key = MeshKey::default();
    // Index for `key`, looked up at the first face so that unused combinations add no mesh.
    let mut mesh: Option<usize> = None;
    let mut smoothing = None;

    for_each_statement(source, path, |keyword, arguments| {
        match keyword {
            "v" => positions.push(Vec3::from_array(parse_floats(arguments, 3)?)),
            "vt" => uvs.push(Vec2::from_array(parse_floats(arguments, 1)?)),
            "vn" => {
                let normal = Vec3::from_array(parse_floats(arguments, 3)?);
                normals.push(normal.normalize_or_zero());
            }
            "f" => {
                let mut corners = values(arguments)
                    .map(|corner| parse_corner(corner, positions.len(), uvs.len(), normals.len()))
                    .collect::<std::result::Result<Vec<_>, _>>()?;
                for corner in &mut corners {
                    // Some exporters write zero normals; those count as missing.
                    corner.normal = corner.normal.filter(|&i| normals[i] != Vec3::ZERO);
                }
                if corners.len() < 3 {
                    return Err(format!("face has {} corners, needs 3", corners.len()).into());
                }
                let outline: Vec<Vec3> = corners.iter().map(|c| positions[c.position]).collect();
                faces.push(Face {
                    mesh: *mesh.get_or_insert_with(|| {
                        *mesh_indices.entry(key.clone()).or_insert_with(|| {
                            mesh_keys.push(key.clone());
                            mesh_keys.len() - 1
                        })
                    }),
                    smoothing,
                    corners,
                    triangles: triangulate(&outline),
                    normal: area_normal(&outline).normalize_or_zero(),
                });
            }
            "s" => {
                smoothing = match values(arguments).next() {
                    None | Some("off" | "0") => None,
                    Some(group) => Some(
                        group
                            .parse()
                            .map_err(|_| format!("invalid smoothing group `{group}`"))?,
                    ),
                }
            }
            "o" | "g" | "usemtl" => {
                let name = match keyword {
                    "o" => &mut key.object,
                    "g" => &mut key.group,
                    _ => &mut key.material,
                };
                *name = arguments.to_owned();
                mesh = None;
            }
            "mtllib" => {
                // Either one file name, possibly with spaces, or several names.
                if let Some(library) = load_mtl(arguments)? {
                    materials.extend(library);
                } else if arguments.contains(char::is_whitespace) {
                    for name in arguments.split_whitespace() {
                        materials.extend(load_mtl(name)?.unwrap_or_default());
                    }
                }
            }
            _ => {}
        }
        Ok(())
    })?;

    let meshes = build_meshes(mesh_keys.len(), &faces, &positions, &uvs, &normals);
    let vertices = meshes.iter().flat_map(|mesh| &mesh.vertices);
    let bounds = Aabb::from_points(vertices.map(|vertex| vertex.position)).ok_or_else(|| {
        GlyphRndrNgnError::AssetParse {
            path: path.to_owned(),
            message: "no faces".to_owned(),
        }
    })?;

    let materials = mesh_keys
        .iter()
        .map(|key| materials.get(&key.material).copied().unwrap_or_default());
    Ok(LoadedModel {
        meshes: meshes.into_iter().zip(materials).collect(),
        bounds,
    })
}

/// Parse `position[/[uv][/[normal]]]`, given how many of each are defined so far.
fn parse_corner(
    corner: &str,
    positions: usize,
    uvs: usize,
    normals: usize,
) -> std::result::Result<Corner, String> {
    let invalid = || format!("invalid face corner `{corner}`");

    // Indices are 1-based; negative ones count back from the latest definition.
    let resolve = |field: Option<&str>, count: usize, what: &str| match field {
        None | Some("") => Ok(None),
        Some(field) => {
            let index: i64 = field.parse().map_err(|_| invalid())?;
            let resolved = if index < 0 {
                index + count as i64
            } else {
                index - 1
            };
            if (0..count as i64).contains(&resolved) {
                Ok(Some(resolved as usize))
            } else {
                Err(format!(
                    "{what} index {index} out of range ({count} defined so far)"
                ))
            }
        }
    };

    let mut fields = corner.split('/');
    let parsed = Corner {
        position: resolve(fields.next(), positions, "position")?.ok_or_else(invalid)?,
        uv: resolve(fields.next(), uvs, "UV")?,
        normal: resolve(fields.next(), normals, "normal")?,
    };
    match fields.next() {
        None => Ok(parsed),
        Some(_) => Err(invalid()),
    }
}

/// Normals per position and smoothing group.
///
/// Taken over the whole file, so smooth surfaces have no seams where meshes meet. Faces are weighted
/// by their angle at the position, which makes the result independent of how they are divided into
/// triangles.
fn smooth_normals(faces: &[Face], positions: &[Vec3]) -> HashMap<(usize, u32), Vec3> {
    let mut normals: HashMap<(usize, u32), Vec3> = HashMap::new();
    for face in faces {
        let Some(group) = face.smoothing else {
            continue;
        };
        for triangle in &face.triangles {
            let corners = triangle.map(|corner| face.corners[corner].position);
            for i in 0..3 {
                let [tip, next, previous] =
                    [0, 1, 2].map(|offset| positions[corners[(i + offset) % 3]]);
                let (a, b) = (next - tip, previous - tip);
                let sine = a.cross(b).length();
                // Slivers have large angles but no reliable normal.
                let reliable = sine > 1e-5 * a.length_squared().max(b.length_squared());
                let angle = if reliable { sine.atan2(a.dot(b)) } else { 0.0 };
                *normals.entry((corners[i], group)).or_default() += face.normal * angle;
            }
        }
    }
    for normal in normals.values_mut() {
        *normal = normal.normalize_or_zero();
    }
    normals
}

fn build_meshes(
    mesh_count: usize,
    faces: &[Face],
    positions: &[Vec3],
    uvs: &[Vec2],
    normals: &[Vec3],
) -> Vec<Mesh> {
    let smooth_normals = smooth_normals(faces, positions);

    let mut meshes = vec![Mesh::default(); mesh_count];
    let mut vertex_indices = vec![HashMap::new(); mesh_count];
    for (face_index, face) in faces.iter().enumerate() {
        let mesh = &mut meshes[face.mesh];
        let indices: Vec<u32> = face
            .corners
            .iter()
            .map(|corner| {
                let normal_source = match (corner.normal, face.smoothing) {
                    (Some(normal), _) => NormalSource::File(normal),
                    (None, Some(group)) => NormalSource::SmoothingGroup(group),
                    (None, None) => NormalSource::Face(face_index),
                };
                *vertex_indices[face.mesh]
                    .entry((corner.position, corner.uv, normal_source))
                    .or_insert_with(|| {
                        mesh.vertices.push(Vertex {
                            position: positions[corner.position],
                            normal: match normal_source {
                                NormalSource::File(normal) => normals[normal],
                                NormalSource::SmoothingGroup(group) => {
                                    smooth_normals[&(corner.position, group)]
                                }
                                NormalSource::Face(_) => face.normal,
                            },
                            uv: corner.uv.map_or(Vec2::ZERO, |uv| uvs[uv]),
                        });
                        (mesh.vertices.len() - 1) as u32
                    })
            })
            .collect();

        for triangle in &face.triangles {
            mesh.indices.extend(triangle.map(|corner| indices[corner]));
        }
    }
    meshes
}

#[cfg(test)]
mod tests {
    use super::*;
    use glyphray_core::Rgb;
    use glyphray_scene::{Material, Scene, Transform};

    /// Parse with `mtl` as the content of `test.mtl`, the only library that exists.
    fn parse_with_mtl(obj: &str, mtl: &str) -> Result<LoadedModel> {
        parse_obj(obj, Path::new("dir/test.obj"), |name| {
            (name == "test.mtl")
                .then(|| parse_mtl(mtl, Path::new("dir/test.mtl")))
                .transpose()
        })
    }

    fn parse(obj: &str) -> Result<LoadedModel> {
        parse_with_mtl(obj, "")
    }

    const TRIANGLE_AND_QUAD: &str = "\
mtllib test.mtl
v 0 0 0
v 1 0 0
v 1 1 0
v 0 1 0
v 0 0 2
usemtl red
f 1 2 5
usemtl undefined
f 1 2 3 4
";

    #[test]
    fn triangle_and_quad() {
        let mtl = "newmtl red\nKa 0 1 0\nKd 1.0 0.2 0 # diffuse\n";
        let model = parse_with_mtl(TRIANGLE_AND_QUAD, mtl).unwrap();
        let [(triangle, red), (quad, fallback)] = &model.meshes[..] else {
            panic!("expected 2 meshes, got {}", model.meshes.len());
        };

        assert_eq!(triangle.vertices.len(), 3);
        assert_eq!(triangle.indices, [0, 1, 2]);
        assert_eq!(red.base_color, Rgb::new(255, 51, 0));

        assert_eq!(quad.vertices.len(), 4);
        assert_eq!(quad.indices, [0, 1, 2, 0, 2, 3]);
        assert!(quad.vertices.iter().all(|v| v.normal == Vec3::Z));
        assert_eq!(fallback.base_color, Material::default().base_color);

        assert_eq!(model.bounds.min, Vec3::ZERO);
        assert_eq!(model.bounds.max, Vec3::new(1.0, 1.0, 2.0));
    }

    #[test]
    fn missing_mtl_uses_default_material() {
        let obj = TRIANGLE_AND_QUAD.replace("test.mtl", "gone.mtl");
        for (_, material) in parse(&obj).unwrap().meshes {
            assert_eq!(material.base_color, Material::default().base_color);
        }
    }

    #[test]
    fn single_value_kd_is_gray() {
        let model = parse_with_mtl(TRIANGLE_AND_QUAD, "newmtl red\nKd 0.4 # gray").unwrap();
        assert_eq!(model.meshes[0].1.base_color, Rgb::new(102, 102, 102));
    }

    #[test]
    fn mtllib_with_several_files() {
        let obj = TRIANGLE_AND_QUAD.replace("test.mtl", "gone.mtl test.mtl");
        let model = parse_with_mtl(&obj, "newmtl red\nKd 1 0 0").unwrap();
        assert_eq!(model.meshes[0].1.base_color, Rgb::new(255, 0, 0));
    }

    #[test]
    fn file_normals_and_uvs_are_kept() {
        let model = parse(
            "v 0 0 0\nv 1 0 0\nv 0 1 0\n\
             vt 0.25 0.75\nvt 0.5\n\
             vn 0 0 -2\n\
             f 1/1/1 2/2/1 3//1\n\
             f -3/-2/-1 -2/-1/-1 -1//-1\n",
        )
            .unwrap();
        let mesh = &model.meshes[0].0;

        // The second face names the same corners with relative indices.
        assert_eq!(mesh.vertices.len(), 3);
        assert_eq!(mesh.indices, [0, 1, 2, 0, 1, 2]);
        assert!(mesh.vertices.iter().all(|v| v.normal == Vec3::NEG_Z));
        let uvs: Vec<Vec2> = mesh.vertices.iter().map(|v| v.uv).collect();
        assert_eq!(
            uvs,
            [Vec2::new(0.25, 0.75), Vec2::new(0.5, 0.0), Vec2::ZERO]
        );
    }

    #[test]
    fn computed_normals_follow_smoothing_groups() {
        // Two unit squares meeting at a right angle along the edge between positions 1 and 2.
        let fold = "v 0 0 0\nv 1 0 0\nv 1 1 0\nv 0 1 0\nv 1 0 1\nv 0 0 1\n";
        let faces = "f 1 2 3 4\nf 2 1 6 5\n";

        for flat in ["", "s off\n", "s 1\ns 0\n"] {
            let mesh = parse(&format!("{fold}{flat}{faces}"))
                .unwrap()
                .meshes
                .remove(0)
                .0;
            assert_eq!(mesh.vertices.len(), 8);
            assert!(mesh.vertices[..4].iter().all(|v| v.normal == Vec3::Z));
            assert!(mesh.vertices[4..].iter().all(|v| v.normal == Vec3::Y));
        }

        let mesh = parse(&format!("{fold}s 1\n{faces}"))
            .unwrap()
            .meshes
            .remove(0)
            .0;
        assert_eq!(mesh.vertices.len(), 6);
        let edge = Vec3::new(0.0, 1.0, 1.0).normalize();
        assert!(mesh.vertices[0].normal.abs_diff_eq(edge, 1e-6));
        assert!(mesh.vertices[2].normal.abs_diff_eq(Vec3::Z, 1e-6));
    }

    #[test]
    fn zero_normals_count_as_missing() {
        let model = parse("v 0 0 0\nv 1 0 0\nv 0 1 0\nvn 0 0 0\nf 1//1 2//1 3//1").unwrap();
        let vertices = &model.meshes[0].0.vertices;
        assert!(vertices.iter().all(|v| v.normal == Vec3::Z));
    }

    #[test]
    fn smooth_normals_do_not_depend_on_triangulation() {
        let cube = [
            [0, 0, 0],
            [1, 0, 0],
            [1, 1, 0],
            [0, 1, 0],
            [0, 0, 1],
            [1, 0, 1],
            [1, 1, 1],
            [0, 1, 1],
        ];
        let quads = [
            [1, 4, 3, 2],
            [5, 6, 7, 8],
            [1, 2, 6, 5],
            [2, 3, 7, 6],
            [3, 4, 8, 7],
            [4, 1, 5, 8],
        ];
        // Each bit chooses the diagonal of one face; the last round keeps the quads.
        for diagonals in 0..=64 {
            // Sizes from millimeters to kilometers must not matter either.
            let size = [1.0, 0.001, 1000.0][diagonals % 3];
            let mut obj = String::from("s 1\n");
            for corner in cube {
                let [x, y, z] = corner.map(|c| c as f32 * size);
                obj += &format!("v {x} {y} {z}\n");
            }
            for (i, [a, b, c, d]) in quads.into_iter().enumerate() {
                obj += &if diagonals == 64 {
                    format!("f {a} {b} {c} {d}\n")
                } else if diagonals >> i & 1 == 0 {
                    format!("f {a} {b} {c}\nf {a} {c} {d}\n")
                } else {
                    format!("f {b} {c} {d}\nf {b} {d} {a}\n")
                };
            }
            let mesh = parse(&obj).unwrap().meshes.remove(0).0;
            assert_eq!(mesh.vertices.len(), 8);
            for vertex in &mesh.vertices {
                let outwards = (vertex.position / size - 0.5).normalize();
                assert!(vertex.normal.abs_diff_eq(outwards, 1e-5), "{diagonals}");
            }
        }
    }

    #[test]
    fn random_polygons_keep_area_and_winding() {
        let mut state = 3u32;
        let mut random = |low: f32, high: f32| {
            state = state.wrapping_mul(1_664_525).wrapping_add(1_013_904_223);
            low + (high - low) * (state >> 8) as f32 / (1 << 24) as f32
        };
        for round in 0..500 {
            // Star-shaped around a center: never self-intersecting, and usually very concave.
            let normal = Vec3::new(random(-1.0, 1.0), random(-1.0, 1.0), random(-1.0, 1.0));
            let (u, v) = normal.normalize_or(Vec3::Y).any_orthonormal_pair();
            let normal = u.cross(v);
            let count = random(3.0, 30.0) as usize;
            let center = normal * random(-5.0, 5.0);
            let mut outline = Vec::new();
            let mut obj = String::new();
            for i in 0..count {
                let turn = (i as f32 + random(0.0, 0.8)) / count as f32;
                let (sin, cos) = (turn * std::f32::consts::TAU).sin_cos();
                let p = center + (u * cos + v * sin) * random(0.2, 1.0);
                obj += &format!("v {} {} {}\n", p.x, p.y, p.z);
                outline.push(p);
            }
            let expected = area_normal(&outline).dot(normal);
            if expected <= 0.0 {
                continue;
            }
            obj += "f";
            (1..=count).for_each(|i| obj += &format!(" {i}"));

            let mesh = parse(&obj).unwrap().meshes.remove(0).0;
            assert_eq!(mesh.triangle_count(), count - 2);
            assert!(mesh.vertices.iter().all(|v| v.normal.dot(normal) > 0.999));
            let areas = mesh.indices.chunks(3).map(|t| {
                let corners = [0, 1, 2].map(|i| mesh.vertices[t[i] as usize].position);
                area_normal(&corners).dot(normal)
            });
            assert!(
                areas.clone().all(|area| area > -1e-5),
                "round {round}: flipped"
            );
            let total: f32 = areas.sum();
            assert!((total / expected - 1.0).abs() < 1e-3, "round {round}: area");
        }
    }

    #[test]
    fn damaged_files_never_panic() {
        let house = include_str!("../../../examples/obj_viewer/house.obj");
        let mtl = include_str!("../../../examples/obj_viewer/house.mtl");
        let mut state = 5u32;
        let mut random = |limit: usize| {
            state = state.wrapping_mul(1_664_525).wrapping_add(1_013_904_223);
            (state >> 8) as usize % limit
        };
        let junk = [
            "-",
            "/",
            "\\",
            "\n",
            " ",
            "0",
            "99999999999999999999",
            "1e39",
            "nan",
            "f ",
            "#",
            "é",
        ];
        let mut loaded = 0;
        for _ in 0..3000 {
            let mut texts = [house.to_owned(), mtl.to_owned()];
            for _ in 0..=random(4) {
                let text = &mut texts[random(2)];
                let start = random(text.len());
                let end = (start + random(6)).min(text.len());
                if text.is_char_boundary(start) && text.is_char_boundary(end) {
                    text.replace_range(start..end, junk[random(junk.len())]);
                }
            }
            let path = Path::new("x.obj");
            let model = parse_obj(&texts[0], path, |_| parse_mtl(&texts[1], path).map(Some));
            if let Ok(model) = model {
                loaded += 1;
                assert!(model.bounds.min.is_finite() && model.bounds.max.is_finite());
                for (mesh, _) in &model.meshes {
                    assert!(mesh
                        .indices
                        .iter()
                        .all(|&i| (i as usize) < mesh.vertices.len()));
                    assert!(mesh.vertices.iter().all(|v| v.normal.is_finite()));
                }
            }
        }
        // Both outcomes need to occur for this to test anything.
        assert!((300..2700).contains(&loaded), "{loaded}");
    }

    #[test]
    fn one_mesh_per_group_and_material() {
        let model = parse(
            "v 0 0 0\nv 1 0 0\nv 0 1 0\n\
             g unused\n\
             g a\nusemtl x\nf 1 2 3\n\
             usemtl y\nf 1 2 3\n\
             g b\nf 1 2 3\n\
             g a\nf 1 2 3\n",
        )
            .unwrap();
        let triangles: Vec<usize> = model
            .meshes
            .iter()
            .map(|(m, _)| m.triangle_count())
            .collect();
        // The last face returns to group `a` with material `y`.
        assert_eq!(triangles, [1, 2, 1]);

        let mut scene = Scene::new();
        let transform = Transform {
            translation: Vec3::X,
            ..Default::default()
        };
        model.add_to_scene(&mut scene, transform);
        assert_eq!(scene.objects.len(), 3);
        assert!(scene
            .objects
            .iter()
            .all(|o| o.transform.translation == Vec3::X));
    }

    #[test]
    fn comments_and_line_continuations() {
        let model = parse(
            "# exported to C:\\models\\\nv 0 0 0 # origin\r\nv 1 0 0\n\n  v 0 \\\n 1 0\nf 1 2 \\\n3\n",
        )
            .unwrap();
        assert_eq!(model.meshes[0].0.indices, [0, 1, 2]);
    }

    #[test]
    fn errors_name_file_and_line() {
        for (obj, expected) in [
            ("v 0 0", "line 1: expected 3 numbers, found 2"),
            ("\nv 0 zero 0", "line 2: invalid number `zero`"),
            ("v 0 nan 0", "line 1: invalid number `nan`"),
            ("v 0 0 0\nf 1 1", "line 2: face has 2 corners, needs 3"),
            (
                "v 0 0 0\nf 1 1 2",
                "line 2: position index 2 out of range (1 defined so far)",
            ),
            (
                "v 0 0 0\nf 1 1 0",
                "line 2: position index 0 out of range (1 defined so far)",
            ),
            (
                "v 0 0 0\nf 1 1 -2",
                "line 2: position index -2 out of range (1 defined so far)",
            ),
            (
                "v 0 0 0\nf 1 1 1/1",
                "line 2: UV index 1 out of range (0 defined so far)",
            ),
            ("v 0 0 0\nf 1 1 /1", "line 2: invalid face corner `/1`"),
            (
                "v 0 0 0\nf 1 1 1///1",
                "line 2: invalid face corner `1///1`",
            ),
            ("v 0 0 0", "no faces"),
        ] {
            let message = parse(obj).unwrap_err().to_string();
            assert_eq!(message, format!("invalid asset dir/test.obj: {expected}"));
        }

        let err = parse_with_mtl("mtllib test.mtl", "newmtl a\nKd 1 0").unwrap_err();
        assert_eq!(
            err.to_string(),
            "invalid asset dir/test.mtl: line 2: expected 3 numbers, found 2"
        );
    }

    #[test]
    fn mtl_files_on_disk() {
        let dir = std::env::temp_dir().join(format!("glyphray-asset-{}", std::process::id()));
        std::fs::create_dir_all(dir.join("materials")).unwrap();
        let obj = dir.join("model.obj");
        std::fs::write(dir.join("materials/a.mtl"), "newmtl red\nKd 1 0 0").unwrap();
        let load = |library: &str| {
            std::fs::write(&obj, TRIANGLE_AND_QUAD.replace("test.mtl", library)).unwrap();
            load_obj(&obj)
        };
        let color = |library: &str| load(library).unwrap().meshes[0].1.base_color;

        assert_eq!(color("materials/a.mtl"), Rgb::new(255, 0, 0));
        assert_eq!(color("materials\\a.mtl"), Rgb::new(255, 0, 0));
        assert_eq!(color("gone.mtl"), Material::default().base_color);
        // Exists, but cannot be read as a file.
        let err = load("materials").unwrap_err();
        assert!(matches!(
            err,
            GlyphRndrNgnError::AssetIo { path, .. } if path == dir.join("materials")
        ));

        std::fs::remove_dir_all(&dir).unwrap();
    }

    #[test]
    fn objects_are_separate_meshes() {
        let obj = "mtllib test.mtl\nv 0 0 0\nv 1 0 0\nv 0 1 0\nusemtl red\n\
                   o a\nf 1 2 3\no b\nf 1 2 3\nf 1 2 3";
        let model = parse_with_mtl(obj, "newmtl red\nKd 1 0 0").unwrap();
        // The material stays in effect until the next `usemtl`.
        assert!(model
            .meshes
            .iter()
            .all(|(_, m)| m.base_color == Rgb::new(255, 0, 0)));
        let triangles: Vec<_> = model
            .meshes
            .iter()
            .map(|(m, _)| m.triangle_count())
            .collect();
        assert_eq!(triangles, [1, 2]);
    }

    #[test]
    fn slivers_do_not_disturb_smooth_normals() {
        // A flat quad, plus a needle along its edge whose plane is only rounding noise.
        let mesh = parse(
            "v 0 0 0\nv 1 0 0\nv 1 1 0\nv 0 1 0\nv 0.5 0 0.000001\n\
             s 1\nf 1 2 3 4\nf 1 5 2\n",
        );
        let mesh = mesh.unwrap().meshes.remove(0).0;
        for vertex in mesh.vertices.iter().filter(|v| v.position.x != 0.5) {
            assert!(
                vertex.normal.abs_diff_eq(Vec3::Z, 1e-6),
                "{}",
                vertex.normal
            );
        }
    }

    #[test]
    fn sample_house_has_no_holes() {
        let path = concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../../examples/obj_viewer/house.obj"
        );
        // Door and walls together form a closed surface: every edge is used once in each direction.
        let mut edges: HashMap<[String; 2], i32> = HashMap::new();
        for (mesh, _) in &load_obj(path).unwrap().meshes[..2] {
            for triangle in mesh.indices.chunks(3) {
                let corners = [0, 1, 2].map(|i| {
                    let position = mesh.vertices[triangle[i] as usize].position;
                    position.to_string()
                });
                for i in 0..3 {
                    let (from, to) = (corners[i].clone(), corners[(i + 1) % 3].clone());
                    *edges.entry([from.clone(), to.clone()]).or_default() += 1;
                    *edges.entry([to, from]).or_default() -= 1;
                }
            }
        }
        let open: Vec<_> = edges.iter().filter(|(_, balance)| **balance != 0).collect();
        assert!(edges.len() > 40 && open.is_empty(), "{open:?}");
    }

    #[test]
    fn loads_files_relative_to_the_obj() {
        let examples = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../examples/obj_viewer");
        let model = load_obj(examples.join("house.obj")).unwrap();
        let colors: Vec<Rgb> = model.meshes.iter().map(|(_, m)| m.base_color).collect();
        assert_eq!(colors.len(), 4);
        assert!(!colors.contains(&Material::default().base_color));

        let missing = examples.join("missing.obj");
        let err = load_obj(&missing).unwrap_err();
        assert!(matches!(&err, GlyphRndrNgnError::AssetIo { path, .. } if *path == missing));
        assert!(err.to_string().contains("missing.obj"));
    }
}
