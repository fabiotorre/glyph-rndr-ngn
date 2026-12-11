//! Sub-cell coverage inside a terminal cell.

use crate::SubCellResolution;

/// Bit mask for active sub-cells (layout depends on encoder).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct SubCellMask {
    bits: u8,
}

impl SubCellMask {
    pub const EMPTY: Self = Self { bits: 0 };

    pub fn from_bits(bits: u8) -> Self {
        Self { bits }
    }

    pub fn bits(self) -> u8 {
        self.bits
    }

    pub fn set(&mut self, index: u8, active: bool) {
        let mask = 1u8 << index;
        if active {
            self.bits |= mask;
        } else {
            self.bits &= !mask;
        }
    }

    pub fn is_set(self, index: u8) -> bool {
        (self.bits & (1u8 << index)) != 0
    }
}

/// Coverage samples for one terminal cell before glyph selection.
#[derive(Debug, Clone, Default)]
pub struct SubCellCoverage {
    pub mask: SubCellMask,
    pub lit_count: u8,
    pub resolution: SubCellResolution,
}

impl SubCellCoverage {
    pub fn new(resolution: SubCellResolution) -> Self {
        Self {
            mask: SubCellMask::EMPTY,
            lit_count: 0,
            resolution,
        }
    }

    pub fn set_lit(&mut self, sub_x: usize, sub_y: usize) {
        let idx = self.resolution.linear_index(sub_x, sub_y);
        if !self.mask.is_set(idx) {
            self.mask.set(idx, true);
            self.lit_count = self.lit_count.saturating_add(1);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn mask_sets_and_clears_single_bits() {
        let mut mask = SubCellMask::from_bits(0b1000_0001);
        mask.set(2, true);
        assert_eq!(mask.bits(), 0b1000_0101);
        mask.set(2, true);
        mask.set(0, false);
        mask.set(1, false);
        assert_eq!(mask.bits(), 0b1000_0100);
        let set: Vec<u8> = (0..8).filter(|&i| mask.is_set(i)).collect();
        assert_eq!(set, [2, 7]);
    }

    #[test]
    fn coverage_counts_each_subcell_once() {
        let mut coverage = SubCellCoverage::new(SubCellResolution::BRAILLE);
        for (x, y) in [(0, 0), (1, 0), (0, 3), (1, 0)] {
            coverage.set_lit(x, y);
        }
        assert_eq!(coverage.lit_count, 3);
        assert_eq!(coverage.mask.bits(), 0b0100_0011);
    }
}
