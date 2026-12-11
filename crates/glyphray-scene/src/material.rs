use glyphray_core::Rgb;

#[derive(Debug, Clone, Copy)]
pub struct Material {
    pub base_color: Rgb,
    pub ambient: f32,
    pub diffuse: f32,
    /// Blinn–Phong specular reflectance, tinted by the light color rather than `base_color`.
    pub specular: f32,
    /// Blinn–Phong shininess exponent: higher means a tighter, sharper highlight.
    pub shininess: f32,
}

impl Default for Material {
    fn default() -> Self {
        Self {
            base_color: Rgb::new(200, 200, 200),
            ambient: 0.15,
            diffuse: 0.85,
            specular: 0.0,
            shininess: 32.0,
        }
    }
}
