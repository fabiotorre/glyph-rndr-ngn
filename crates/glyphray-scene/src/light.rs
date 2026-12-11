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

/// Lambert diffuse plus ambient, plus a Blinn–Phong specular highlight.
#[derive(Debug, Clone, Copy, Default)]
pub struct LightingModel;

impl LightingModel {
    /// `view` is the world-space direction from the shaded point toward the camera.
    pub fn shade(
        &self,
        material: &Material,
        normal: Vec3,
        light: &DirectionalLight,
        view: Vec3,
    ) -> (Rgb, LightingSample) {
        let n = normal.normalize_or_zero();
        let l = (-light.direction).normalize_or_zero();
        let v = view.normalize_or_zero();
        let h = (l + v).normalize_or_zero();
        let ndotl = n.dot(l).max(0.0);
        let ndoth = n.dot(h).max(0.0);

        let ambient = material.ambient;
        let diffuse = material.diffuse * ndotl * light.intensity;
        // No highlight on faces the light doesn't reach.
        let specular = if ndotl > 0.0 {
            ndoth.powf(material.shininess) * material.specular * light.intensity
        } else {
            0.0
        };

        let lit = ambient + diffuse;
        let scale = |c: u8| ((f32::from(c) / 255.0) * lit).clamp(0.0, 1.0);
        let base = material.base_color;
        let lr = f32::from(light.color.r) / 255.0;
        let lg = f32::from(light.color.g) / 255.0;
        let lb = f32::from(light.color.b) / 255.0;
        // Specular reflects the light's own color, not the material's base color.
        let color = Rgb::from_unit(
            (scale(base.r) * lr + specular * lr).clamp(0.0, 1.0),
            (scale(base.g) * lg + specular * lg).clamp(0.0, 1.0),
            (scale(base.b) * lb + specular * lb).clamp(0.0, 1.0),
        );

        let sample = LightingSample {
            ambient,
            diffuse,
            specular,
        };
        (color, sample)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A view vector that contributes no specular (zero reflectance material, or used with a
    /// material that otherwise has `specular == 0.0`).
    const NO_VIEW: Vec3 = Vec3::ZERO;

    fn lambert_material() -> Material {
        Material {
            base_color: Rgb::new(200, 100, 0),
            ambient: 0.25,
            diffuse: 0.5,
            specular: 0.0,
            shininess: 32.0,
        }
    }

    fn shade(normal: Vec3, light: &DirectionalLight) -> Rgb {
        LightingModel
            .shade(&lambert_material(), normal, light, NO_VIEW)
            .0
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

    #[test]
    fn specular_off_matches_old_lambert() {
        let light = DirectionalLight {
            direction: Vec3::new(-0.3, -1.0, 0.2).normalize(),
            color: Rgb::new(255, 220, 180),
            intensity: 1.3,
        };
        let normal = Vec3::new(0.2, 1.0, 0.1);
        // A view vector that would otherwise produce a strong highlight.
        let view = -light.direction;
        let material = lambert_material();
        let (with_specular, _) = LightingModel.shade(&material, normal, &light, view);
        let (without_view, _) = LightingModel.shade(&material, normal, &light, NO_VIEW);
        assert_eq!(with_specular, without_view);
    }

    #[test]
    fn mirror_alignment_peaks_specular() {
        // Normal, light and view all aligned: the ideal mirror reflection direction.
        let light = DirectionalLight {
            direction: Vec3::NEG_Y,
            color: Rgb::new(255, 255, 255),
            intensity: 1.0,
        };
        let material = Material {
            base_color: Rgb::new(10, 10, 10),
            ambient: 0.0,
            diffuse: 0.0,
            specular: 0.8,
            shininess: 16.0,
        };
        let (_, peak) = LightingModel.shade(&material, Vec3::Y, &light, Vec3::Y);
        assert!((peak.specular - 0.8).abs() < 1e-4, "{}", peak.specular);

        // Tilting the view away from the mirror direction lowers the highlight.
        let off_axis = Vec3::new(0.6, 1.0, 0.0);
        let (_, lower) = LightingModel.shade(&material, Vec3::Y, &light, off_axis);
        assert!(lower.specular < peak.specular);
    }

    #[test]
    fn grazing_angle_lowers_diffuse() {
        let light = DirectionalLight {
            direction: Vec3::NEG_Y,
            color: Rgb::new(255, 255, 255),
            intensity: 1.0,
        };
        let material = lambert_material();
        let (_, head_on) = LightingModel.shade(&material, Vec3::Y, &light, NO_VIEW);
        let grazing = Vec3::new(1.0, 0.05, 0.0);
        let (_, at_grazing) = LightingModel.shade(&material, grazing, &light, NO_VIEW);
        assert!(at_grazing.diffuse < head_on.diffuse);
    }
}
