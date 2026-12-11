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
        let n = normal.normalize_or_zero();
        let l = (-light.direction).normalize_or_zero();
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

#[cfg(test)]
mod tests {
    use super::*;

    fn shade(normal: Vec3, light: &DirectionalLight) -> Rgb {
        let material = Material {
            base_color: Rgb::new(200, 100, 0),
            ambient: 0.25,
            diffuse: 0.5,
        };
        LightingModel.shade(&material, normal, light).0
    }

    #[test]
    fn ambient_plus_lambert() {
        let light = DirectionalLight {
            direction: Vec3::new(0.0, -3.0, 0.0),
            color: Rgb::new(255, 255, 255),
            intensity: 1.0,
        };
        assert_eq!(shade(Vec3::Y * 2.0, &light), Rgb::new(150, 75, 0));
        // 60 degrees off the light, so half the diffuse part.
        let slanted = Vec3::new(3f32.sqrt(), 1.0, 0.0);
        assert_eq!(shade(slanted, &light), Rgb::new(100, 50, 0));
        // Facing away, or without a direction: ambient only.
        for normal in [Vec3::X, Vec3::NEG_Y, Vec3::ZERO] {
            assert_eq!(shade(normal, &light), Rgb::new(50, 25, 0), "{normal}");
        }
    }

    #[test]
    fn light_color_and_intensity() {
        let light = DirectionalLight {
            direction: Vec3::NEG_Y,
            color: Rgb::new(51, 255, 255),
            intensity: 2.0,
        };
        // Brightness 0.25 + 0.5 * 2, limited to full intensity per channel before tinting.
        assert_eq!(shade(Vec3::Y, &light), Rgb::new(50, 125, 0));
    }
}
