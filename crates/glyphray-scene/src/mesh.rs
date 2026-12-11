use glam::Vec3;

#[derive(Debug, Clone)]
pub struct Vertex {
    pub position: Vec3,
    pub normal: Vec3,
    /// Texture coordinates, with the origin at the bottom left of the image.
    pub uv: glam::Vec2,
}

#[derive(Debug, Clone, Default)]
pub struct Mesh {
    pub vertices: Vec<Vertex>,
    pub indices: Vec<u32>,
}

impl Mesh {
    pub fn new(vertices: Vec<Vertex>, indices: Vec<u32>) -> Self {
        Self { vertices, indices }
    }

    pub fn triangle_count(&self) -> usize {
        self.indices.len() / 3
    }

    /// Panics unless the mesh consists of quads whose UVs cover the unit square, unmirrored and
    /// upright when seen from the front.
    #[cfg(test)]
    pub(crate) fn assert_quad_uvs(&self) {
        for corners in self.vertices.chunks(4) {
            let mut uvs: Vec<_> = corners.iter().map(|v| v.uv.to_array()).collect();
            uvs.sort_by(|a, b| a.partial_cmp(b).unwrap());
            assert_eq!(uvs, [[0.0, 0.0], [0.0, 1.0], [1.0, 0.0], [1.0, 1.0]]);

            let at = |u: f32, v: f32| {
                let found = corners.iter().find(|c| c.uv.to_array() == [u, v]);
                found.unwrap().position
            };
            let (right, up) = (at(1.0, 0.0) - at(0.0, 0.0), at(0.0, 1.0) - at(0.0, 0.0));
            let normal = corners[0].normal;
            assert!(right.cross(up).dot(normal) > 0.0, "mirrored: {normal}");
            if normal.y.abs() < 0.5 {
                assert!(
                    up.normalize().abs_diff_eq(Vec3::Y, 1e-6),
                    "not upright: {normal}"
                );
            }
        }
    }

    /// Whether every triangle is counter-clockwise when seen from the side its normals point to.
    #[cfg(test)]
    pub(crate) fn winding_matches_normals(&self) -> bool {
        self.indices.chunks_exact(3).all(|triangle| {
            let [a, b, c] = [0, 1, 2].map(|i| &self.vertices[triangle[i] as usize]);
            let face = (b.position - a.position).cross(c.position - a.position);
            [a, b, c].iter().all(|v| face.dot(v.normal) > 0.0)
        })
    }
}

/// Flat rectangle from its corners in counter-clockwise order, seen from where `normal` points.
///
/// UVs cover the unit square and are upright and unmirrored when seen from the front: V points
/// along +Y, or towards -Z on floors and towards +Z on ceilings.
pub(crate) fn quad(corners: [Vec3; 4], normal: Vec3) -> Mesh {
    let up = if normal.y.abs() > 0.9 {
        Vec3::NEG_Z * normal.y.signum()
    } else {
        Vec3::Y
    };
    let right = up.cross(normal);
    let along = |axis: Vec3, p: Vec3| {
        let range = corners.map(|corner| corner.dot(axis));
        let low = range.into_iter().fold(f32::INFINITY, f32::min);
        let high = range.into_iter().fold(f32::NEG_INFINITY, f32::max);
        (p.dot(axis) - low) / (high - low)
    };
    let vertices = corners.map(|position| Vertex {
        position,
        normal,
        uv: glam::Vec2::new(along(right, position), along(up, position)),
    });
    Mesh::new(vertices.to_vec(), vec![0, 1, 2, 0, 2, 3])
}

/// Unit cube centered at origin with per-face normals.
pub fn cube_mesh() -> Mesh {
    let mut cube = Mesh::default();
    for normal in [
        Vec3::X,
        Vec3::NEG_X,
        Vec3::Y,
        Vec3::NEG_Y,
        Vec3::Z,
        Vec3::NEG_Z,
    ] {
        let face = cube_face_quad(normal);
        let offset = cube.vertices.len() as u32;
        cube.indices.extend(face.indices.iter().map(|i| i + offset));
        cube.vertices.extend(face.vertices);
    }
    cube
}

/// Single axis-aligned quad for one cube face (centered unit cube faces).
pub fn cube_face_quad(face_normal: Vec3) -> Mesh {
    let half = 0.5f32;
    let (a, b, c) = if face_normal.x.abs() > 0.9 {
        (
            Vec3::Y,
            Vec3::Z,
            Vec3::new(half * face_normal.x.signum(), 0.0, 0.0),
        )
    } else if face_normal.y.abs() > 0.9 {
        (
            Vec3::Z,
            Vec3::X,
            Vec3::new(0.0, half * face_normal.y.signum(), 0.0),
        )
    } else {
        (
            Vec3::X,
            Vec3::Y,
            Vec3::new(0.0, 0.0, half * face_normal.z.signum()),
        )
    };

    // `a` x `b` is the positive axis; swap them so that negative faces are also counter-clockwise.
    let (a, b) = if c.dot(a.cross(b)) < 0.0 {
        (b, a)
    } else {
        (a, b)
    };

    let corners = [
        c - a * half - b * half,
        c + a * half - b * half,
        c + a * half + b * half,
        c - a * half + b * half,
    ];

    quad(corners, face_normal)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn cube_is_a_closed_unit_cube() {
        let cube = cube_mesh();
        assert_eq!((cube.vertices.len(), cube.triangle_count()), (24, 12));
        for vertex in &cube.vertices {
            assert_eq!(vertex.position.abs(), Vec3::splat(0.5));
            assert_eq!(vertex.position.dot(vertex.normal), 0.5);
        }
        // By the divergence theorem, the signed volume is only 1 if no face is missing or flipped.
        let volume: f32 = (cube.indices.chunks_exact(3))
            .map(|t| [0, 1, 2].map(|i| cube.vertices[t[i] as usize].position))
            .map(|[a, b, c]| a.dot(b.cross(c)) / 6.0)
            .sum();
        assert!((volume - 1.0).abs() < 1e-6);
    }

    #[test]
    fn cube_uvs_cover_each_face() {
        cube_mesh().assert_quad_uvs();
    }

    #[test]
    fn cube_winding_matches_normals() {
        assert!(cube_mesh().winding_matches_normals());
        for axis in [Vec3::X, Vec3::Y, Vec3::Z] {
            for normal in [axis, -axis] {
                assert!(cube_face_quad(normal).winding_matches_normals(), "{normal}");
            }
        }
    }
}
