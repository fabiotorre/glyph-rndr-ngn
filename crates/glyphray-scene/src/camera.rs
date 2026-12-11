use glam::Vec3;
use glyphray_math::{view_matrix, CellAspectRatio};

/// Perspective camera in world space.
#[derive(Debug, Clone)]
pub struct Camera {
    pub position: Vec3,
    pub target: Vec3,
    pub up: Vec3,
    pub fov_y_deg: f32,
    pub near: f32,
    pub far: f32,
}

impl Default for Camera {
    fn default() -> Self {
        Self {
            position: Vec3::new(0.0, 0.0, 3.0),
            target: Vec3::ZERO,
            up: Vec3::Y,
            fov_y_deg: 60.0,
            near: 0.1,
            far: 100.0,
        }
    }
}

impl Camera {
    pub fn view_matrix(&self) -> glam::Mat4 {
        view_matrix(self.position, self.target, self.up)
    }

    pub fn fov_y_radians(&self) -> f32 {
        self.fov_y_deg.to_radians()
    }

    /// Move along the view direction until a sphere around `target` fits into the frame.
    ///
    /// Takes the narrower of width and height into account. The near and far planes move along, to
    /// half the distance of the sphere's front and twice that of its back. The result does not
    /// depend on the previous distance, so this can be called again whenever the frame changes.
    pub fn fit_sphere(
        &mut self,
        radius: f32,
        cell_width: usize,
        cell_height: usize,
        aspect: CellAspectRatio,
    ) {
        let half_height = (self.fov_y_radians() * 0.5).tan();
        let frame_aspect = cell_width.max(1) as f32 / cell_height.max(1) as f32 * aspect.ratio();
        let half_angle = (half_height * frame_aspect.min(1.0)).atan();
        let distance = radius / half_angle.sin();

        let backward = (self.position - self.target).normalize_or(Vec3::Z);
        self.position = self.target + backward * distance;
        self.near = (distance - radius) * 0.5;
        self.far = (distance + radius) * 2.0;
    }

    pub fn projection(
        &self,
        cell_width: usize,
        cell_height: usize,
        aspect: CellAspectRatio,
    ) -> glam::Mat4 {
        glyphray_math::perspective(
            self.fov_y_radians(),
            cell_width as f32,
            cell_height as f32,
            aspect,
            self.near,
            self.far,
        )
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Points on a sphere around the target, in normalized device coordinates.
    fn sphere_ndc(
        camera: &Camera,
        radius: f32,
        size: (usize, usize),
        aspect: CellAspectRatio,
    ) -> Vec<Vec3> {
        let matrix = camera.projection(size.0, size.1, aspect) * camera.view_matrix();
        let directions = (0..2000).map(|i| {
            // Golden-angle spiral.
            let (y, angle) = (1.0 - (i as f32 + 0.5) / 1000.0, i as f32 * 2.399_963);
            let ring = (1.0 - y * y).sqrt();
            Vec3::new(ring * angle.cos(), y, ring * angle.sin())
        });
        directions
            .map(|d| matrix.project_point3(camera.target + d * radius))
            .collect()
    }

    #[test]
    fn fitted_sphere_touches_the_narrow_sides() {
        for size in [(200, 50), (80, 24), (40, 45), (10, 60), (1, 200), (3, 1)] {
            for (ratio, radius) in [(0.5, 1.2), (1.0, 0.01), (0.4, 500.0)] {
                let aspect = CellAspectRatio::new(ratio, 1.0);
                let mut camera = Camera {
                    position: Vec3::new(1.0, 2.4, 5.0),
                    target: Vec3::new(1.0, 2.0, 3.0),
                    fov_y_deg: 55.0,
                    ..Default::default()
                };
                let direction = (camera.target - camera.position).normalize();
                camera.fit_sphere(radius, size.0, size.1, aspect);

                let distance = camera.position.distance(camera.target);
                let expected = ((distance - radius) * 0.5, (distance + radius) * 2.0);
                assert!((camera.near / expected.0 - 1.0).abs() < 1e-2, "{size:?}");
                assert!((camera.far / expected.1 - 1.0).abs() < 1e-3, "{size:?}");

                let mut again = camera.clone();
                again.fit_sphere(radius, 7, 90, aspect);
                again.fit_sphere(radius, size.0, size.1, aspect);
                assert!(again
                    .position
                    .abs_diff_eq(camera.position, 1e-3 * radius.max(1.0)));
                assert!((again.far / camera.far - 1.0).abs() < 1e-3);

                let moved = (camera.target - camera.position).normalize();
                assert!(moved.abs_diff_eq(direction, 1e-3));
                let points = sphere_ndc(&camera, radius, size, aspect);
                assert!(
                    points.iter().all(|p| (0.0..=1.0).contains(&p.z)),
                    "{size:?}"
                );
                let extent = points
                    .iter()
                    .fold(0.0f32, |m, p| m.max(p.x.abs()).max(p.y.abs()));
                assert!((0.98..1.001).contains(&extent), "{size:?}: {extent}");
            }
        }
    }

    #[test]
    fn fitting_an_empty_frame_is_finite() {
        let mut camera = Camera::default();
        camera.fit_sphere(1.0, 0, 0, CellAspectRatio::default());
        assert!(camera.position.is_finite());
    }
}
