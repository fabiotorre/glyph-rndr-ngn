use glam::{Vec2, Vec3};

/// Directed edge of a triangle in screen space.
struct Edge {
    origin: Vec2,
    direction: Vec2,
    /// Turns the cross product into a barycentric weight.
    scale: f32,
}

impl Edge {
    /// The edge is stored in the same direction no matter which way it is given. Triangles on
    /// either side of a shared edge then compute the same value with opposite signs, so they never
    /// both reject a point on it.
    fn new(from: Vec2, to: Vec2) -> Self {
        let (origin, end, scale) = if (to.x, to.y) < (from.x, from.y) {
            (to, from, -1.0)
        } else {
            (from, to, 1.0)
        };
        Self {
            origin,
            direction: end - origin,
            scale,
        }
    }

    fn evaluate(&self, p: Vec2) -> f32 {
        let offset = p - self.origin;
        (offset.x * self.direction.y - offset.y * self.direction.x) * self.scale
    }
}

/// Screen-space triangle, prepared for testing many points.
pub struct Barycentric {
    /// Opposite to the first, second and third corner.
    edges: [Edge; 3],
}

impl Barycentric {
    /// `None` if the triangle has no area.
    pub fn new(a: Vec2, b: Vec2, c: Vec2) -> Option<Self> {
        let mut edges = [Edge::new(b, c), Edge::new(c, a), Edge::new(a, b)];
        let area = edges[2].evaluate(c);
        if area.is_nan() || area.abs() < 1e-8 {
            return None;
        }
        for edge in &mut edges {
            edge.scale /= area;
        }
        Some(Self { edges })
    }

    /// Weights of the three corners at `p`, or `None` if it is outside. Edges count as inside.
    pub fn weights(&self, p: Vec2) -> Option<(f32, f32, f32)> {
        // Most points tested are outside, so stop at the first edge that rules them out.
        let weight = |edge: &Edge| Some(edge.evaluate(p)).filter(|w| *w >= 0.0);
        let [a, b, c] = &self.edges;
        Some((weight(a)?, weight(b)?, weight(c)?))
    }
}

/// Works on differences, as rounding can make the weights of thin triangles not quite add up to 1.
pub fn interpolate_depth(w: (f32, f32, f32), za: f32, zb: f32, zc: f32) -> f32 {
    za + w.1 * (zb - za) + w.2 * (zc - za)
}

pub fn interpolate_vec3(w: (f32, f32, f32), a: Vec3, b: Vec3, c: Vec3) -> Vec3 {
    a * w.0 + b * w.1 + c * w.2
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn barycentric_center_interpolates_depth() {
        let a = Vec2::new(0.0, 0.0);
        let b = Vec2::new(2.0, 0.0);
        let c = Vec2::new(0.0, 2.0);
        let p = Vec2::new(0.4, 0.4);
        let w = Barycentric::new(a, b, c)
            .unwrap()
            .weights(p)
            .expect("inside");
        let depth = interpolate_depth(w, 0.1, 0.3, 0.5);
        let expected = w.0 * 0.1 + w.1 * 0.3 + w.2 * 0.5;
        assert!((depth - expected).abs() < 0.001);
    }

    #[test]
    fn no_cracks_along_shared_edges() {
        // Small deterministic generator (LCG) for coordinates in [0, 100).
        let mut state = 1u32;
        let mut random = || {
            state = state.wrapping_mul(1_664_525).wrapping_add(1_013_904_223);
            (state >> 8) as f32 / (1 << 24) as f32 * 100.0
        };
        let covers = |a, b, c, p| Barycentric::new(a, b, c).is_some_and(|t| t.weights(p).is_some());
        for _ in 0..20_000 {
            let (a, b) = (Vec2::new(random(), random()), Vec2::new(random(), random()));
            let offset = (b - a).perp();
            let (left, right) = (a + offset, b - offset);
            let p = a.lerp(b, 0.1 + random() * 0.008);
            assert!(
                covers(a, b, left, p) || covers(b, a, right, p),
                "{p} on {a} -> {b}"
            );
        }
    }

    #[test]
    fn inside_unit_triangle_has_positive_barycentric() {
        let a = Vec2::new(0.0, 0.0);
        let b = Vec2::new(1.0, 0.0);
        let c = Vec2::new(0.0, 1.0);
        let p = Vec2::new(0.25, 0.25);
        let w = Barycentric::new(a, b, c).unwrap().weights(p).unwrap();
        assert!(w.0 >= 0.0 && w.1 >= 0.0 && w.2 >= 0.0);
    }

    #[test]
    fn weights_reproduce_the_point_in_either_winding() {
        let (a, b, c) = (
            Vec2::new(1.0, 2.0),
            Vec2::new(9.0, 3.0),
            Vec2::new(4.0, 8.0),
        );
        for [a, b, c] in [[a, b, c], [c, b, a]] {
            let triangle = Barycentric::new(a, b, c).unwrap();
            let p = Vec2::new(4.5, 4.0);
            let (wa, wb, wc) = triangle.weights(p).unwrap();
            assert!((a * wa + b * wb + c * wc).abs_diff_eq(p, 1e-5));
            assert!((wa + wb + wc - 1.0).abs() < 1e-6);
            for outside in [
                Vec2::new(5.0, 2.0),
                Vec2::new(8.0, 6.0),
                Vec2::new(1.0, 5.0),
            ] {
                assert!(triangle.weights(outside).is_none(), "{outside}");
            }
        }
    }

    #[test]
    fn no_area_no_triangle() {
        let (a, b) = (Vec2::new(1.0, 1.0), Vec2::new(3.0, 3.0));
        assert!(Barycentric::new(a, b, Vec2::new(2.0, 2.0)).is_none());
        assert!(Barycentric::new(a, b, Vec2::NAN).is_none());
    }
}
