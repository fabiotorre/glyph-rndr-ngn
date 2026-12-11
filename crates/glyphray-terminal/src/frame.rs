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

    pub fn same_size(&self, other: &Self) -> bool {
        (self.width, self.height) == (other.width, other.height)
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
    fn access_outside_is_ignored() {
        let mut frame = TerminalFrame::new(3, 2, Rgb::BLACK);
        let marked = TerminalCell::blank(Rgb::new(9, 9, 9));
        for (x, y) in [(3, 0), (0, 2), (3, 2)] {
            frame.set(x, y, marked.clone());
            assert!(frame.get(x, y).is_none());
        }
        assert!(!frame.cells().contains(&marked));

        frame.set(2, 1, marked.clone());
        assert_eq!(frame.get(2, 1), Some(&marked));
        assert_eq!(frame.cells()[5], marked);
    }

    #[test]
    fn same_size_compares_both_dimensions() {
        let frame = |width, height| TerminalFrame::new(width, height, Rgb::BLACK);
        assert!(frame(4, 3).same_size(&frame(4, 3)));
        for other in [frame(4, 2), frame(2, 3), frame(3, 4)] {
            assert!(!frame(4, 3).same_size(&other));
        }
    }

    #[test]
    fn linear_indexing() {
        let frame = TerminalFrame::new(10, 5, Rgb::BLACK);
        assert_eq!(frame.index(3, 2), 23);
    }
}
