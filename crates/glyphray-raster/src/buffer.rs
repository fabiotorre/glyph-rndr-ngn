use glyphray_core::{CellSample, Rgb, SubCellResolution};

/// Frame buffer at terminal-cell resolution with sub-cell slots per cell.
#[derive(Clone)]
pub struct CellRenderBuffer {
    pub width: usize,
    pub height: usize,
    pub resolution: SubCellResolution,
    cells: Vec<CellSample>,
    clear_depth: f32,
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
        }
    }

    pub fn clear(&mut self, clear_color: Rgb) {
        for cell in &mut self.cells {
            cell.reset(self.clear_depth, clear_color);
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

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn cells_are_row_major_and_bounded() {
        let mut buffer = CellRenderBuffer::new(3, 2, SubCellResolution::HALF_BLOCK, Rgb::BLACK);
        for (x, y) in [(3, 0), (0, 2), (3, 2)] {
            assert!(buffer.cell(x, y).is_none());
            assert!(buffer.cell_mut(x, y).is_none());
        }

        buffer.cell_mut(2, 1).unwrap().depth = 0.5;
        assert_eq!(buffer.cell(2, 1).unwrap().depth, 0.5);
        let coordinates: Vec<_> = buffer.iter().map(|(x, y, _)| (x, y)).collect();
        assert_eq!(
            coordinates,
            [(0, 0), (1, 0), (2, 0), (0, 1), (1, 1), (2, 1)]
        );
        let marked = buffer
            .iter()
            .find(|(_, _, cell)| cell.depth == 0.5)
            .unwrap();
        assert_eq!((marked.0, marked.1), (2, 1));
    }

    #[test]
    fn clear_restores_a_fresh_buffer() {
        let (old, new) = (Rgb::new(1, 1, 1), Rgb::new(2, 2, 2));
        let mut buffer = CellRenderBuffer::new(1, 1, SubCellResolution::QUADRANT, old);
        let cell = buffer.cell_mut(0, 0).unwrap();
        cell.try_set_subcell(3, 0.5, Rgb::new(9, 9, 9));
        cell.background = Rgb::new(8, 8, 8);

        buffer.clear(new);
        let cell = buffer.cell(0, 0).unwrap();
        assert_eq!((cell.color, cell.background), (new, new));
        assert_eq!(cell.sub_colors, [new; 4]);
        assert_eq!(cell.sub_hit, [false; 4]);
        assert_eq!(cell.sub_depth, [f32::INFINITY; 4]);
        assert_eq!(cell.depth, f32::INFINITY);
    }
}
