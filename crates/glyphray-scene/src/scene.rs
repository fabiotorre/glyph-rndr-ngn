use glam::{Mat3, Mat4, Quat, Vec3};

use crate::{Camera, DirectionalLight, Material, Mesh};

#[derive(Debug, Clone, Copy)]
pub struct Transform {
    pub translation: Vec3,
    pub rotation: Quat,
    pub scale: Vec3,
}

impl Default for Transform {
    fn default() -> Self {
        Self {
            translation: Vec3::ZERO,
            rotation: Quat::IDENTITY,
            scale: Vec3::ONE,
        }
    }
}

impl Transform {
    pub fn matrix(&self) -> Mat4 {
        Mat4::from_scale_rotation_translation(self.scale, self.rotation, self.translation)
    }

    /// Transforms normals so that they stay perpendicular to the surface under any scale.
    ///
    /// The results are not unit length.
    pub fn normal_matrix(&self) -> Mat3 {
        // Inverse transpose of the scale, times its determinant so that flattening an axis to zero
        // works. Only the proportions matter; normalizing first avoids underflow at tiny scales.
        let s = self.scale / self.scale.abs().max_element();
        let sign = s.x.signum() * s.y.signum() * s.z.signum();
        let scale = Vec3::new(s.y * s.z, s.z * s.x, s.x * s.y) * sign;
        Mat3::from_quat(self.rotation) * Mat3::from_diagonal(scale)
    }
}

#[derive(Debug, Clone)]
pub struct SceneObject {
    pub mesh: Mesh,
    pub transform: Transform,
    pub material: Material,
}

#[derive(Debug, Clone, Default)]
pub struct Scene {
    pub objects: Vec<SceneObject>,
    pub camera: Camera,
    pub light: DirectionalLight,
    pub clear_color: glyphray_core::Rgb,
}

impl Scene {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn push_object(&mut self, object: SceneObject) {
        self.objects.push(object);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn normals_stay_perpendicular() {
        let (u, v) = (Vec3::new(1.0, 0.0, -1.0), Vec3::new(0.0, 1.0, -1.0));
        let normal = u.cross(v);
        for scale in [
            Vec3::ONE,
            Vec3::new(1.0, 0.25, 3.0),
            Vec3::new(-2.0, 1.0, 1.0),
            Vec3::new(-1.0, -0.5, -3.0),
            Vec3::splat(1e-12),
        ] {
            let transform = Transform {
                translation: Vec3::ONE,
                rotation: Quat::from_rotation_y(0.7) * Quat::from_rotation_x(0.3),
                scale,
            };
            let matrix = transform.matrix();
            let [u, v] = [u, v].map(|edge| matrix.transform_vector3(edge / scale.x.abs()));
            let transformed = (transform.normal_matrix() * normal).normalize();
            assert!(transformed.dot(u.normalize()).abs() < 1e-5, "{scale}");
            assert!(transformed.dot(v.normalize()).abs() < 1e-5, "{scale}");
            // Still on the same side of the surface, also when mirrored.
            assert!(
                transformed.dot(matrix.transform_vector3(normal)) > 0.0,
                "{scale}"
            );
        }
    }

    #[test]
    fn flattened_object_has_normals_along_the_flat_axis() {
        let transform = Transform {
            scale: Vec3::new(1.0, 0.0, 1.0),
            ..Default::default()
        };
        let normal = transform.normal_matrix() * Vec3::new(0.6, 0.8, 0.0);
        assert_eq!(normal.normalize(), Vec3::Y);
    }
}
