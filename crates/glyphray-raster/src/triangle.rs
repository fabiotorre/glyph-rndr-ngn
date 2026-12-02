use glam::Vec3;

/// Edge function for 2D point `p` against directed edge `a -> b`.
pub fn edge_function(a: glam::Vec2, b: glam::Vec2, p: glam::Vec2) -> f32 {
    (p.x - a.x) * (b.y - a.y) - (p.y - a.y) * (b.x - a.x)
}

pub fn barycentric(
    a: glam::Vec2,
    b: glam::Vec2,
    c: glam::Vec2,
    p: glam::Vec2,
) -> Option<(f32, f32, f32)> {
    let area = edge_function(a, b, c);
    if area.abs() < 1e-8 {
        return None;
    }
    let w0 = edge_function(b, c, p) / area;
    let w1 = edge_function(c, a, p) / area;
    let w2 = edge_function(a, b, p) / area;

    if w0 >= 0.0 && w1 >= 0.0 && w2 >= 0.0 {
        Some((w0, w1, w2))
    } else {
        None
    }
}

pub fn interpolate_depth(w: (f32, f32, f32), za: f32, zb: f32, zc: f32) -> f32 {
    w.0 * za + w.1 * zb + w.2 * zc
}

pub fn interpolate_vec3(w: (f32, f32, f32), a: Vec3, b: Vec3, c: Vec3) -> Vec3 {
    a * w.0 + b * w.1 + c * w.2
}

#[cfg(test)]
mod tests {
    use super::*;
    use glam::Vec2;

    #[test]
    fn barycentric_center_interpolates_depth() {
        let a = Vec2::new(0.0, 0.0);
        let b = Vec2::new(2.0, 0.0);
        let c = Vec2::new(0.0, 2.0);
        let p = Vec2::new(0.4, 0.4);
        let w = barycentric(a, b, c, p).expect("inside");
        let depth = interpolate_depth(w, 0.1, 0.3, 0.5);
        let expected = w.0 * 0.1 + w.1 * 0.3 + w.2 * 0.5;
        assert!((depth - expected).abs() < 0.001);
    }

    #[test]
    fn inside_unit_triangle_has_positive_barycentric() {
        let a = Vec2::new(0.0, 0.0);
        let b = Vec2::new(1.0, 0.0);
        let c = Vec2::new(0.0, 1.0);
        let p = Vec2::new(0.25, 0.25);
        let w = barycentric(a, b, c, p).expect("inside triangle");
        assert!(w.0 >= 0.0 && w.1 >= 0.0 && w.2 >= 0.0);
    }
}
