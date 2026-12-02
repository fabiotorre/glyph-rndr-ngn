use glyphray_core::{CellSample, Rgb, SubCellResolution};

/// Frame buffer at terminal-cell resolution with sub-cell slots per cell.
#[derive(Clone)]
pub struct CellRenderBuffer {
    pub width: usize,
    pub height: usize,
    pub resolution: SubCellResolution,
    cells: Vec<CellSample>,
    clear_depth: f32,
    clear_color: Rgb,
}

impl CellRenderBuffer {
    pub fn new(
        width: usize,
        height: usize,
        resolution: SubCellResolution,
        clear_color: Rgb,
    ) -> Self {
        let sub_count = resolution.subcell_count();
        let cells = (0..width * height)
            .map(|_| CellSample::new(sub_count, f32::INFINITY, clear_color))
            .collect();
        Self {
            width,
            height,
            resolution,
            cells,
            clear_depth: f32::INFINITY,
            clear_color,
        }
    }

    pub fn clear(&mut self) {
        let sub_count = self.resolution.subcell_count();
        for cell in &mut self.cells {
            *cell = CellSample::new(sub_count, self.clear_depth, self.clear_color);
        }
    }

    pub fn cell_mut(&mut self, x: usize, y: usize) -> Option<&mut CellSample> {
        if x >= self.width || y >= self.height {
            return None;
        }
        Some(&mut self.cells[y * self.width + x])
    }

    pub fn cell(&self, x: usize, y: usize) -> Option<&CellSample> {
        if x >= self.width || y >= self.height {
            return None;
        }
        Some(&self.cells[y * self.width + x])
    }

    pub fn iter(&self) -> impl Iterator<Item = (usize, usize, &CellSample)> + '_ {
        self.cells.iter().enumerate().map(move |(i, sample)| {
            let x = i % self.width;
            let y = i / self.width;
            (x, y, sample)
        })
    }
}
