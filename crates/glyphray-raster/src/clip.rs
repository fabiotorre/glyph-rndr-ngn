use glam::{Vec3, Vec4};

/// Vertex in homogeneous clip space, before the perspective divide.
#[derive(Debug, Clone, Copy)]
pub struct ClipVertex {
    pub position: Vec4,
    pub normal: Vec3,
    pub world_position: Vec3,
}

impl ClipVertex {
    fn lerp(self, other: Self, t: f32) -> Self {
        Self {
            position: self.position.lerp(other.position, t),
            normal: self.normal.lerp(other.normal, t),
            world_position: self.world_position.lerp(other.world_position, t),
        }
    }
}

/// A point is inside the view frustum if its dot product with every plane is non-negative.
///
/// Depth runs from 0 (near) to `w` (far). Near comes first so that the other planes only see
/// points in front of the camera.
const FRUSTUM_PLANES: [Vec4; 6] = [
    Vec4::new(0.0, 0.0, 1.0, 0.0),
    Vec4::new(0.0, 0.0, -1.0, 1.0),
    Vec4::new(1.0, 0.0, 0.0, 1.0),
    Vec4::new(-1.0, 0.0, 0.0, 1.0),
    Vec4::new(0.0, 1.0, 0.0, 1.0),
    Vec4::new(0.0, -1.0, 0.0, 1.0),
];

/// Cut a triangle to the view frustum.
///
/// Returns a convex polygon with the same winding, or fewer than 3 vertices if nothing is visible.
pub fn clip_to_frustum(triangle: [ClipVertex; 3]) -> Vec<ClipVertex> {
    let mut polygon = triangle.to_vec();
    for plane in FRUSTUM_PLANES {
        let distance = |v: &ClipVertex| plane.dot(v.position);
        if polygon.iter().all(|v| distance(v) >= 0.0) {
            continue;
        }

        let mut clipped = Vec::with_capacity(polygon.len() + 1);
        for (i, &current) in polygon.iter().enumerate() {
            let next = polygon[(i + 1) % polygon.len()];
            let (d_current, d_next) = (distance(&current), distance(&next));
            // Always cut from the inside out: triangles sharing this edge walk it in opposite
            // directions and must get the very same point, or a crack could open between them.
            if d_current >= 0.0 {
                clipped.push(current);
                if d_next < 0.0 {
                    clipped.push(current.lerp(next, d_current / (d_current - d_next)));
                }
            } else if d_next >= 0.0 {
                clipped.push(next.lerp(current, d_next / (d_next - d_current)));
            }
        }
        polygon = clipped;
    }
    polygon
}

#[cfg(test)]
mod tests {
    use super::*;

    fn triangle(positions: [[f32; 4]; 3]) -> [ClipVertex; 3] {
        positions.map(|p| ClipVertex {
            position: Vec4::from_array(p),
            normal: Vec3::Z,
            world_position: Vec3::ZERO,
        })
    }

    #[test]
    fn inside_is_unchanged() {
        let input = triangle([
            [0.0, 0.0, 0.5, 1.0],
            [0.5, 0.0, 0.5, 1.0],
            [0.0, 0.5, 0.5, 1.0],
        ]);
        let output = clip_to_frustum(input);
        assert_eq!(output.len(), 3);
        for (a, b) in input.iter().zip(&output) {
            assert_eq!(a.position, b.position);
        }
    }

    #[test]
    fn outside_any_plane_is_removed() {
        for offset in [
            [0.0, 0.0, -2.0],
            [0.0, 0.0, 2.0],
            [-3.0, 0.0, 0.0],
            [3.0, 0.0, 0.0],
            [0.0, -3.0, 0.0],
            [0.0, 3.0, 0.0],
        ] {
            let [x, y, z] = offset;
            let input = triangle([
                [x, y, z + 0.5, 1.0],
                [x + 0.5, y, z + 0.5, 1.0],
                [x, y + 0.5, z + 0.5, 1.0],
            ]);
            assert!(clip_to_frustum(input).len() < 3, "{offset:?}");
        }
    }

    #[test]
    fn crossing_the_camera_plane_keeps_the_front_part() {
        // Two corners in front of the camera, one behind it.
        let output = clip_to_frustum(triangle([
            [-0.5, 0.0, 1.0, 2.0],
            [0.5, 0.0, 1.0, 2.0],
            [0.0, 0.0, -3.0, -2.0],
        ]));
        assert_eq!(output.len(), 4);
        assert!(output.iter().all(|v| v.position.w > 0.0));
        assert!(output.iter().all(|v| v.position.z >= 0.0));
    }
}
