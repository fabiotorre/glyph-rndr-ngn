/// Layout of sub-cells inside one terminal character cell.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct SubCellResolution {
    pub columns: usize,
    pub rows: usize,
}

impl SubCellResolution {
    pub const ASCII: Self = Self {
        columns: 1,
        rows: 1,
    };

    pub const HALF_BLOCK: Self = Self {
        columns: 1,
        rows: 2,
    };

    pub const QUADRANT: Self = Self {
        columns: 2,
        rows: 2,
    };

    /// Unicode braille pattern (2×4 dots).
    pub const BRAILLE: Self = Self {
        columns: 2,
        rows: 4,
    };

    pub fn new(columns: usize, rows: usize) -> Self {
        Self { columns, rows }
    }

    pub fn subcell_count(self) -> usize {
        self.columns * self.rows
    }

    pub fn linear_index(self, sub_x: usize, sub_y: usize) -> u8 {
        debug_assert!(sub_x < self.columns && sub_y < self.rows);
        (sub_y * self.columns + sub_x) as u8
    }
}

impl Default for SubCellResolution {
    fn default() -> Self {
        Self::BRAILLE
    }
}
