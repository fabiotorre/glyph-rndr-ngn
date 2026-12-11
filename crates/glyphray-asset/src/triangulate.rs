use glam::Vec3;

/// Polygon normal whose length is twice the polygon's area (counter-clockwise is front).
pub fn area_normal(polygon: &[Vec3]) -> Vec3 {
    let origin = polygon[0];
    polygon
        .windows(2)
        .map(|edge| (edge[0] - origin).cross(edge[1] - origin))
        .sum()
}

/// Split a polygon into `len - 2` triangles of indices into `polygon`, keeping its winding.
///
/// Uses ear clipping, so concave polygons are handled; convex ones come out as a plain fan around
/// the first corner. Degenerate or self-intersecting polygons also fall back to fan triangles.
pub fn triangulate(polygon: &[Vec3]) -> Vec<[usize; 3]> {
    let normal = area_normal(polygon).normalize_or_zero();
    let mut remaining: Vec<usize> = (0..polygon.len()).collect();
    let mut triangles = Vec::with_capacity(polygon.len().saturating_sub(2));

    while remaining.len() > 3 {
        let len = remaining.len();
        let corners = |tip: usize| {
            [
                remaining[(tip + len - 1) % len],
                remaining[tip % len],
                remaining[(tip + 1) % len],
            ]
        };
        let tip = (1..=len)
            .find(|&tip| is_ear(polygon, &remaining, corners(tip), normal))
            .unwrap_or(1);
        triangles.push(corners(tip));
        remaining.remove(tip % len);
    }
    if let [a, b, c] = remaining[..] {
        triangles.push([a, b, c]);
    }
    triangles
}

/// Whether the triangle is convex at its tip and no other remaining corner lies in it.
fn is_ear(polygon: &[Vec3], remaining: &[usize], triangle: [usize; 3], normal: Vec3) -> bool {
    let [a, b, c] = triangle.map(|i| polygon[i]);
    // Positive if `p` is to the left of `from -> to`, seen from the front.
    let side = |from: Vec3, to: Vec3, p: Vec3| (to - from).cross(p - from).dot(normal);

    side(a, b, c) > 0.0
        && !remaining.iter().map(|&i| polygon[i]).any(|p| {
        // Compared by position: outlines with holes visit the same point twice.
        ![a, b, c].contains(&p)
            && side(a, b, p) >= 0.0
            && side(b, c, p) >= 0.0
            && side(c, a, p) >= 0.0
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    fn polygon(points: &[(f32, f32)]) -> Vec<Vec3> {
        points.iter().map(|&(x, y)| Vec3::new(x, y, 0.0)).collect()
    }

    /// Every triangle keeps the winding and they cover exactly the polygon's area.
    fn assert_covers(polygon: &[Vec3]) {
        let triangles = triangulate(polygon);
        assert_eq!(triangles.len(), polygon.len() - 2);
        let areas = triangles
            .iter()
            .map(|t| area_normal(&t.map(|i| polygon[i])));
        let expected = area_normal(polygon);
        assert!(areas.clone().all(|area| area.dot(expected) >= 0.0));
        let total: f32 = areas.map(Vec3::length).sum();
        assert!((total - expected.length()).abs() < 1e-4);
    }

    #[test]
    fn convex_is_a_fan() {
        let pentagon = polygon(&[(0.0, 0.0), (2.0, 0.0), (3.0, 1.0), (1.0, 2.0), (-1.0, 1.0)]);
        assert_eq!(triangulate(&pentagon), [[0, 1, 2], [0, 2, 3], [0, 3, 4]]);
    }

    #[test]
    fn concave_stays_inside_outline() {
        // Arrowhead whose notch is opposite the first corner, then an L and a U shape.
        let arrow = polygon(&[(0.0, 0.0), (2.0, -1.0), (0.5, 0.0), (2.0, 1.0)]);
        let notch_second = polygon(&[(2.0, 1.0), (0.0, 0.0), (2.0, -1.0), (0.5, 0.0)]);
        let l = polygon(&[
            (0.0, 0.0),
            (2.0, 0.0),
            (2.0, 1.0),
            (1.0, 1.0),
            (1.0, 2.0),
            (0.0, 2.0),
        ]);
        let u = polygon(&[
            (0.0, 0.0),
            (3.0, 0.0),
            (3.0, 2.0),
            (2.0, 2.0),
            (2.0, 1.0),
            (1.0, 1.0),
            (1.0, 2.0),
            (0.0, 2.0),
        ]);
        for mut shape in [arrow, notch_second, l, u] {
            for _ in 0..shape.len() {
                assert_covers(&shape);
                shape.rotate_left(1);
            }
            shape.reverse();
            assert_covers(&shape);
        }
    }

    #[test]
    fn points_along_straight_sides_make_no_empty_triangles() {
        let square = polygon(&[
            (0.0, 0.0),
            (1.0, 0.0),
            (2.0, 0.0),
            (2.0, 1.0),
            (2.0, 2.0),
            (1.0, 2.0),
            (0.0, 2.0),
            (0.0, 1.0),
        ]);
        assert_covers(&square);
        for triangle in triangulate(&square) {
            assert!(
                area_normal(&triangle.map(|i| square[i])).z > 0.0,
                "{triangle:?}"
            );
        }
    }

    #[test]
    fn degenerate_still_terminates() {
        assert_eq!(triangulate(&[Vec3::ONE; 5]).len(), 3);
    }
}
