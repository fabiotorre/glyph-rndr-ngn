//! Unicode braille dot numbering:
//!
//! ```text
//! 1 4
//! 2 5
//! 3 6
//! 7 8
//! ```

const BRAILLE_BASE: u32 = 0x2800;

/// Maps linear grid indices (row-major, 2×4) to braille dot bits.
#[derive(Debug, Clone, Copy)]
pub struct BrailleLayout;

impl BrailleLayout {
    /// Linear index (sub_x + sub_y * columns) → braille bit mask.
    pub const GRID_TO_DOT: [u8; 8] = [
        0x01, // dot 1 (0,0)
        0x08, // dot 4 (1,0)
        0x02, // dot 2 (0,1)
        0x10, // dot 5 (1,1)
        0x04, // dot 3 (0,2)
        0x20, // dot 6 (1,2)
        0x40, // dot 7 (0,3)
        0x80, // dot 8 (1,3)
    ];
}

/// Build braille bitmask from 8 booleans in row-major 2×4 order.
pub fn braille_bits_for_grid(hit: &[bool]) -> u8 {
    debug_assert!(hit.len() >= 8);
    let mut bits = 0u8;
    for (i, &lit) in hit.iter().take(8).enumerate() {
        if lit {
            bits |= BrailleLayout::GRID_TO_DOT[i];
        }
    }
    bits
}

pub fn braille_char(bits: u8) -> char {
    char::from_u32(BRAILLE_BASE + u32::from(bits)).unwrap_or(' ')
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn single_dot_one() {
        let mut grid = [false; 8];
        grid[0] = true;
        assert_eq!(braille_bits_for_grid(&grid), 0x01);
        assert_eq!(braille_char(0x01), '⠁');
    }

    #[test]
    fn all_dots_full_cell() {
        let ch = braille_char(0xFF);
        assert_eq!(ch, '\u{28ff}');
    }
}
