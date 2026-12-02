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
