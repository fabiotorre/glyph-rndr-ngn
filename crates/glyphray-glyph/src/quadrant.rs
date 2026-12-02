//! 2×2 sub-cell block quadrant glyphs (Unicode block elements).
// Row-major 2×2: idx 0 top-left, 1 top-right, 2 bottom-left, 3 bottom-right
pub fn quadrant_bits(hit: &[bool]) -> u8 {
    let mut bits = 0u8;
    for (i, &lit) in hit.iter().take(4).enumerate() {
        if lit {
            bits |= 1 << i;
        }
    }
    bits
}

pub fn quadrant_char(bits: u8) -> char {
    match bits {
        0x0 => ' ',
        0x1 => '▘', // br
        0x2 => '▝', // tr
        0x3 => '▞',
        0x4 => '▖', // bl
        0x5 => '▚',
        0x6 => '▗',
        0x7 => '▟',
        0x8 => '▀', // tl
        0x9 => '▙',
        0xa => '▛',
        0xb => '▐',
        0xc => '▄',
        0xd => '▟',
        0xe => '▛',
        0xf => '█',
        _ => ' ',
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn full_block_all_lit() {
        assert_eq!(quadrant_char(0xf), '█');
    }

    #[test]
    fn empty_quadrant() {
        assert_eq!(quadrant_char(0), ' ');
    }
}
