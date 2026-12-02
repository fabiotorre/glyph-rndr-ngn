use glyphray_core::{Rgb, TerminalCell};

/// Native render target: a grid of terminal cells.
#[derive(Debug, Clone)]
pub struct TerminalFrame {
    pub width: usize,
    pub height: usize,
    cells: Vec<TerminalCell>,
}

impl TerminalFrame {
    pub fn new(width: usize, height: usize, fill: Rgb) -> Self {
        let cell = TerminalCell::blank(fill);
        Self {
            width,
            height,
            cells: vec![cell; width * height],
        }
    }

    pub fn cells(&self) -> &[TerminalCell] {
        &self.cells
    }

    pub fn cells_mut(&mut self) -> &mut [TerminalCell] {
        &mut self.cells
    }

    pub fn get(&self, x: usize, y: usize) -> Option<&TerminalCell> {
        if x >= self.width || y >= self.height {
            return None;
        }
        Some(&self.cells[y * self.width + x])
    }

    pub fn set(&mut self, x: usize, y: usize, cell: TerminalCell) {
        if x < self.width && y < self.height {
            self.cells[y * self.width + x] = cell;
        }
    }

    pub fn index(&self, x: usize, y: usize) -> usize {
        y * self.width + x
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn linear_indexing() {
        let frame = TerminalFrame::new(10, 5, Rgb::BLACK);
        assert_eq!(frame.index(3, 2), 23);
    }
}
