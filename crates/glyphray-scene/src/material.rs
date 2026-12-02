use glyphray_core::Rgb;

#[derive(Debug, Clone, Copy)]
pub struct Material {
    pub base_color: Rgb,
    pub ambient: f32,
    pub diffuse: f32,
}

impl Default for Material {
    fn default() -> Self {
        Self {
            base_color: Rgb::new(200, 200, 200),
            ambient: 0.15,
            diffuse: 0.85,
        }
    }
}
