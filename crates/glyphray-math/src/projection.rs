use glam::{Mat4, Vec3};

use crate::CellAspectRatio;

/// Right-handed look-at view matrix (camera at `eye` looking at `target`).
///
/// If the view direction is parallel to `up`, such as when looking straight down, another axis is
/// used as up instead. If `target` equals `eye`, the camera looks along -Z.
pub fn view_matrix(eye: Vec3, target: Vec3, up: Vec3) -> Mat4 {
    let forward = (target - eye).normalize_or(Vec3::NEG_Z);
    let up = up.normalize_or(Vec3::Y);
    let up = if forward.cross(up).length() > 1e-5 {
        up
    } else if forward.z.abs() < 0.9 {
        Vec3::NEG_Z
    } else {
        Vec3::Y
    };
    Mat4::look_to_rh(eye, forward, up)
}

/// Perspective projection with vertical FOV in radians.
///
/// This is the only place where the cell aspect is corrected for: the resulting NDC span the whole
/// cell grid, see [`ndc_to_screen`].
pub fn perspective(
    fov_y_rad: f32,
    cell_cols: f32,
    cell_rows: f32,
    aspect: CellAspectRatio,
    near: f32,
    far: f32,
) -> Mat4 {
    let screen_aspect = cell_cols / cell_rows * aspect.ratio();
    Mat4::perspective_rh(fov_y_rad, screen_aspect, near, far)
}

/// Map clip-space xy (after divide by w) to terminal cell coordinates `[0, width) × [0, height)`.
pub fn ndc_to_screen(ndc_x: f32, ndc_y: f32, width: usize, height: usize) -> (f32, f32) {
    let x = (ndc_x + 1.0) * 0.5 * width as f32;
    let y = (1.0 - ndc_y) * 0.5 * height as f32;
    (x, y)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn ndc_center_maps_to_frame_center() {
        let (x, y) = ndc_to_screen(0.0, 0.0, 80, 40);
        assert!((x - 40.0).abs() < 0.01);
        assert!((y - 20.0).abs() < 0.01);
    }

    #[test]
    fn looking_along_up_is_valid() {
        let eye = Vec3::new(1.0, 2.0, 3.0);
        for up in [Vec3::X, Vec3::Y, Vec3::Z] {
            for direction in [up, -up] {
                let view = view_matrix(eye, eye + direction * 4.0, up * 2.0);
                let target = view.transform_point3(eye + direction * 4.0);
                assert!(target.abs_diff_eq(Vec3::NEG_Z * 4.0, 1e-5), "{direction}");
                assert!((view.determinant() - 1.0).abs() < 1e-5);
            }
        }
    }

    #[test]
    fn looking_nowhere_falls_back_to_negative_z() {
        let eye = Vec3::new(1.0, 2.0, 3.0);
        let expected = view_matrix(eye, eye + Vec3::NEG_Z, Vec3::Y);
        assert_eq!(view_matrix(eye, eye, Vec3::Y), expected);
        assert_eq!(view_matrix(eye, eye + Vec3::NEG_Z, Vec3::ZERO), expected);
    }

    #[test]
    fn ndc_corners_map_to_frame_corners() {
        assert_eq!(ndc_to_screen(-1.0, 1.0, 80, 40), (0.0, 0.0));
        assert_eq!(ndc_to_screen(1.0, -1.0, 80, 40), (80.0, 40.0));
    }

    #[test]
    fn equal_lengths_look_equal_for_any_cell_aspect() {
        for ratio in [0.25, 0.5, 1.0, 2.0] {
            let aspect = CellAspectRatio::new(ratio, 1.0);
            let projection = perspective(1.0, 80.0, 40.0, aspect, 0.1, 100.0);
            let corner = projection.project_point3(Vec3::new(1.0, 1.0, -5.0));
            let (x, y) = ndc_to_screen(corner.x, corner.y, 80, 40);
            let (columns, rows) = (x - 40.0, 20.0 - y);
            assert!((columns * ratio - rows).abs() < 1e-3, "ratio {ratio}");
        }
    }
}
