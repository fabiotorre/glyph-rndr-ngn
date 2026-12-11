use glam::Vec3;

/// Axis-aligned bounding box.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Aabb {
    pub min: Vec3,
    pub max: Vec3,
}

impl Aabb {
    /// Smallest box containing every point, or `None` if there are no points.
    pub fn from_points(points: impl IntoIterator<Item = Vec3>) -> Option<Self> {
        points.into_iter().fold(None, |bounds, p| {
            let Self { min, max } = bounds.unwrap_or(Self { min: p, max: p });
            Some(Self {
                min: min.min(p),
                max: max.max(p),
            })
        })
    }

    pub fn center(self) -> Vec3 {
        (self.min + self.max) * 0.5
    }

    pub fn size(self) -> Vec3 {
        self.max - self.min
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn encloses_points() {
        let points = [Vec3::new(1.0, -2.0, 5.0), Vec3::new(3.0, 4.0, -1.0)];
        let bounds = Aabb::from_points(points).unwrap();
        assert_eq!(bounds.min, Vec3::new(1.0, -2.0, -1.0));
        assert_eq!(bounds.max, Vec3::new(3.0, 4.0, 5.0));
        assert_eq!(bounds.center(), Vec3::new(2.0, 1.0, 2.0));
        assert_eq!(bounds.size(), Vec3::new(2.0, 6.0, 6.0));
    }

    #[test]
    fn no_points_no_bounds() {
        assert_eq!(Aabb::from_points([]), None);
    }
}
