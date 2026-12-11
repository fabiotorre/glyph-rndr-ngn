use crate::Rgb;

/// Per-terminal-cell accumulation after sub-cell rasterization.
#[derive(Clone)]
pub struct CellSample {
    pub depth: f32,
    pub color: Rgb,
    /// Dimmed surface color, for glyphs that leave gaps in a fully covered cell.
    pub background: Rgb,
    /// Surface color, or the clear color where nothing was hit.
    pub sub_colors: Vec<Rgb>,
    pub sub_depth: Vec<f32>,
    pub sub_hit: Vec<bool>,
}

impl CellSample {
    pub fn new(sub_count: usize, clear_depth: f32, clear_color: Rgb) -> Self {
        Self {
            depth: clear_depth,
            color: clear_color,
            background: clear_color,
            sub_colors: vec![clear_color; sub_count],
            sub_depth: vec![clear_depth; sub_count],
            sub_hit: vec![false; sub_count],
        }
    }

    /// Back to the state after [`Self::new`], keeping the allocations.
    pub fn reset(&mut self, clear_depth: f32, clear_color: Rgb) {
        self.depth = clear_depth;
        self.color = clear_color;
        self.background = clear_color;
        self.sub_colors.fill(clear_color);
        self.sub_depth.fill(clear_depth);
        self.sub_hit.fill(false);
    }

    /// Depth test at a sub-cell index; returns whether `depth` won.
    pub fn try_set_subcell(&mut self, sub_idx: usize, depth: f32, color: Rgb) -> bool {
        if sub_idx >= self.sub_depth.len() {
            return false;
        }
        if depth >= self.sub_depth[sub_idx] {
            return false;
        }
        self.sub_depth[sub_idx] = depth;
        self.sub_hit[sub_idx] = true;
        self.sub_colors[sub_idx] = color;
        if depth < self.depth {
            self.depth = depth;
            self.color = color;
        }
        true
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn nearer_depth_wins_subcell() {
        let mut sample = CellSample::new(8, f32::INFINITY, Rgb::BLACK);
        assert!(sample.try_set_subcell(0, 0.8, Rgb::new(1, 0, 0)));
        assert!(sample.try_set_subcell(0, 0.2, Rgb::new(0, 1, 0)));
        assert_eq!(sample.sub_colors[0], Rgb::new(0, 1, 0));
    }

    #[test]
    fn farther_depth_rejected() {
        let mut sample = CellSample::new(1, f32::INFINITY, Rgb::BLACK);
        let white = Rgb::new(255, 255, 255);
        assert!(sample.try_set_subcell(0, 0.3, white));
        assert!(!sample.try_set_subcell(0, 0.9, Rgb::BLACK));
        assert_eq!(sample.sub_colors[0], white);
    }

    #[test]
    fn clear_depth_is_infinity() {
        let sample = CellSample::new(4, f32::INFINITY, Rgb::BLACK);
        assert!(sample.sub_depth.iter().all(|d| d.is_infinite()));
    }
}
