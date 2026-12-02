use glam::{Mat4, Quat, Vec3};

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
