use glam::Vec3;

#[derive(Debug, Clone)]
pub struct Vertex {
    pub position: Vec3,
    pub normal: Vec3,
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
}

/// Unit cube centered at origin with per-face normals.
pub fn cube_mesh() -> Mesh {
    let positions = [
        // +X
        (Vec3::new(1.0, -1.0, -1.0), Vec3::X),
        (Vec3::new(1.0, 1.0, -1.0), Vec3::X),
        (Vec3::new(1.0, 1.0, 1.0), Vec3::X),
        (Vec3::new(1.0, -1.0, 1.0), Vec3::X),
        // -X
        (Vec3::new(-1.0, -1.0, 1.0), Vec3::NEG_X),
        (Vec3::new(-1.0, 1.0, 1.0), Vec3::NEG_X),
        (Vec3::new(-1.0, 1.0, -1.0), Vec3::NEG_X),
        (Vec3::new(-1.0, -1.0, -1.0), Vec3::NEG_X),
        // +Y
        (Vec3::new(-1.0, 1.0, -1.0), Vec3::Y),
        (Vec3::new(-1.0, 1.0, 1.0), Vec3::Y),
        (Vec3::new(1.0, 1.0, 1.0), Vec3::Y),
        (Vec3::new(1.0, 1.0, -1.0), Vec3::Y),
        // -Y
        (Vec3::new(-1.0, -1.0, 1.0), Vec3::NEG_Y),
        (Vec3::new(-1.0, -1.0, -1.0), Vec3::NEG_Y),
        (Vec3::new(1.0, -1.0, -1.0), Vec3::NEG_Y),
        (Vec3::new(1.0, -1.0, 1.0), Vec3::NEG_Y),
        // +Z
        (Vec3::new(-1.0, -1.0, 1.0), Vec3::Z),
        (Vec3::new(1.0, -1.0, 1.0), Vec3::Z),
        (Vec3::new(1.0, 1.0, 1.0), Vec3::Z),
        (Vec3::new(-1.0, 1.0, 1.0), Vec3::Z),
        // -Z
        (Vec3::new(1.0, -1.0, -1.0), Vec3::NEG_Z),
        (Vec3::new(-1.0, -1.0, -1.0), Vec3::NEG_Z),
        (Vec3::new(-1.0, 1.0, -1.0), Vec3::NEG_Z),
        (Vec3::new(1.0, 1.0, -1.0), Vec3::NEG_Z),
    ];

    let mut vertices = Vec::with_capacity(24);
    for (i, (pos, n)) in positions.iter().enumerate() {
        let u = (i % 4) as f32 * 0.25;
        let v = (i / 4) as f32 * 0.25;
        vertices.push(Vertex {
            position: *pos * 0.5,
            normal: *n,
            uv: glam::Vec2::new(u, v),
        });
    }

    let indices: Vec<u32> = vec![
        0, 1, 2, 0, 2, 3, 4, 5, 6, 4, 6, 7, 8, 9, 10, 8, 10, 11, 12, 13, 14, 12, 14, 15, 16, 17,
        18, 16, 18, 19, 20, 21, 22, 20, 22, 23,
    ];

    Mesh::new(vertices, indices)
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
            Vec3::X,
            Vec3::Z,
            Vec3::new(0.0, half * face_normal.y.signum(), 0.0),
        )
    } else {
        (
            Vec3::X,
            Vec3::Y,
            Vec3::new(0.0, 0.0, half * face_normal.z.signum()),
        )
    };

    let corners = [
        c - a * half - b * half,
        c + a * half - b * half,
        c + a * half + b * half,
        c - a * half + b * half,
    ];

    let vertices: Vec<Vertex> = corners
        .iter()
        .map(|p| Vertex {
            position: *p,
            normal: face_normal,
            uv: glam::Vec2::ZERO,
        })
        .collect();

    Mesh::new(vertices, vec![0, 1, 2, 0, 2, 3])
}
