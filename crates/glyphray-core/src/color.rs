use std::fmt;

/// 24-bit sRGB color for truecolor terminals.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct Rgb {
    pub r: u8,
    pub g: u8,
    pub b: u8,
}

impl Rgb {
    pub const BLACK: Self = Self { r: 0, g: 0, b: 0 };

    pub fn new(r: u8, g: u8, b: u8) -> Self {
        Self { r, g, b }
    }

    pub fn from_linear_u8(r: u8, g: u8, b: u8) -> Self {
        Self::new(r, g, b)
    }

    /// Scale linear RGB components in `[0, 1]` to bytes.
    pub fn from_unit(r: f32, g: f32, b: f32) -> Self {
        Self::new(
            (r.clamp(0.0, 1.0) * 255.0).round() as u8,
            (g.clamp(0.0, 1.0) * 255.0).round() as u8,
            (b.clamp(0.0, 1.0) * 255.0).round() as u8,
        )
    }

    pub fn lerp(self, other: Self, t: f32) -> Self {
        let t = t.clamp(0.0, 1.0);
        let mix = |a: u8, b: u8| (f32::from(a) * (1.0 - t) + f32::from(b) * t).round() as u8;
        Self::new(
            mix(self.r, other.r),
            mix(self.g, other.g),
            mix(self.b, other.b),
        )
    }

    pub fn luminance(self) -> f32 {
        (0.2126 * f32::from(self.r) + 0.7152 * f32::from(self.g) + 0.0722 * f32::from(self.b))
            / 255.0
    }
}

impl fmt::Display for Rgb {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "rgb({}, {}, {})", self.r, self.g, self.b)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn luminance_weighs_channels() {
        let luminance = |r, g, b| Rgb::new(r, g, b).luminance();
        assert!((luminance(255, 255, 255) - 1.0).abs() < 1e-6);
        assert!((luminance(255, 0, 0) - 0.2126).abs() < 1e-6);
        assert!((luminance(0, 255, 0) - 0.7152).abs() < 1e-6);
        assert!((luminance(0, 0, 255) - 0.0722).abs() < 1e-6);
        assert_eq!(luminance(0, 0, 0), 0.0);
    }

    #[test]
    fn conversions() {
        assert_eq!(Rgb::from_unit(0.0, 0.5, 2.0), Rgb::new(0, 128, 255));
        assert_eq!(Rgb::from_linear_u8(1, 2, 3), Rgb::new(1, 2, 3));
        assert_eq!(Rgb::new(1, 2, 3).to_string(), "rgb(1, 2, 3)");
        let (a, b) = (Rgb::new(0, 100, 200), Rgb::new(100, 0, 200));
        assert_eq!(a.lerp(b, 0.25), Rgb::new(25, 75, 200));
        assert_eq!(a.lerp(b, 7.0), b);
    }
}
