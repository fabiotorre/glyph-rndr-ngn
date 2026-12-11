/// Terminal cells are usually taller than they are wide; projection must compensate.
#[derive(Debug, Clone, Copy)]
pub struct CellAspectRatio {
    /// Width of one cell relative to height (typically < 1, e.g. 0.5 for 2:1 height).
    pub width: f32,
    pub height: f32,
}

impl Default for CellAspectRatio {
    /// Reasonable default when the terminal font is unknown (~0.5 cell width/height).
    fn default() -> Self {
        Self {
            width: 1.0,
            height: 2.0,
        }
    }
}

impl CellAspectRatio {
    pub fn new(width: f32, height: f32) -> Self {
        Self { width, height }
    }

    /// Cell width divided by cell height.
    pub fn ratio(self) -> f32 {
        self.width / self.height
    }
}
