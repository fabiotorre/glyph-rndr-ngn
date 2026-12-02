use glam::Vec3;
use glyphray_core::LightingSample;
use glyphray_core::Rgb;

use crate::Material;

#[derive(Debug, Clone, Copy)]
pub struct DirectionalLight {
    /// Direction FROM the light toward the scene (normalized).
    pub direction: Vec3,
    pub color: Rgb,
    pub intensity: f32,
}

impl Default for DirectionalLight {
    fn default() -> Self {
        Self {
            direction: Vec3::new(-0.4, -0.8, -0.4).normalize(),
            color: Rgb::new(255, 255, 255),
            intensity: 1.0,
        }
    }
}

/// Minimal Lambert diffuse plus ambient.
#[derive(Debug, Clone, Copy, Default)]
pub struct LightingModel;

impl LightingModel {
    pub fn shade(
        &self,
        material: &Material,
        normal: Vec3,
        light: &DirectionalLight,
    ) -> (Rgb, LightingSample) {
        let n = normal.normalize();
        let l = (-light.direction).normalize();
        let ndotl = n.dot(l).max(0.0);

        let ambient = material.ambient;
        let diffuse = material.diffuse * ndotl * light.intensity;

        let lit = ambient + diffuse;
        let scale = |c: u8| ((f32::from(c) / 255.0) * lit).clamp(0.0, 1.0);
        let base = material.base_color;
        let lr = f32::from(light.color.r) / 255.0;
        let lg = f32::from(light.color.g) / 255.0;
        let lb = f32::from(light.color.b) / 255.0;
        let color = Rgb::from_unit(scale(base.r) * lr, scale(base.g) * lg, scale(base.b) * lb);

        let sample = LightingSample { ambient, diffuse };
        (color, sample)
    }
}
