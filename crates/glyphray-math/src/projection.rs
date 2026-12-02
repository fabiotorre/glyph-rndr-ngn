use glam::{Mat4, Vec3};

use crate::CellAspectRatio;

/// Right-handed look-at view matrix (camera at `eye` looking at `target`).
pub fn view_matrix(eye: Vec3, target: Vec3, up: Vec3) -> Mat4 {
    Mat4::look_at_rh(eye, target, up)
}

/// Perspective projection with vertical FOV in radians.
pub fn perspective(
    fov_y_rad: f32,
    cell_cols: f32,
    cell_rows: f32,
    aspect: CellAspectRatio,
    near: f32,
    far: f32,
) -> Mat4 {
    let screen_aspect = (cell_cols * aspect.width) / (cell_rows * aspect.height);
    Mat4::perspective_rh(fov_y_rad, screen_aspect, near, far)
}

/// Map clip-space xy (after divide by w) to terminal cell coordinates `[0, width) × [0, height)`.
pub fn ndc_to_screen(
    ndc_x: f32,
    ndc_y: f32,
    width: usize,
    height: usize,
    aspect: CellAspectRatio,
) -> (f32, f32) {
    let x = (ndc_x * aspect.horizontal_scale() + 1.0) * 0.5 * width as f32;
    let y = (1.0 - ndc_y) * 0.5 * height as f32;
    (x, y)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn ndc_center_maps_to_frame_center() {
        let (x, y) = ndc_to_screen(0.0, 0.0, 80, 40, CellAspectRatio::default());
        assert!((x - 40.0).abs() < 0.01);
        assert!((y - 20.0).abs() < 0.01);
    }
}
