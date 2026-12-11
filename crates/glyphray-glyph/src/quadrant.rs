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
        0x1 => '▘', // TL
        0x2 => '▝', // TR
        0x3 => '▀', // TL TR
        0x4 => '▖', // BL
        0x5 => '▌', // TL BL
        0x6 => '▞', // TR BL
        0x7 => '▛', // TL TR BL
        0x8 => '▗', // BR
        0x9 => '▚', // TL BR
        0xa => '▐', // TR BR
        0xb => '▜', // TL TR BR
        0xc => '▄', // BL BR
        0xd => '▙', // TL BL BR
        0xe => '▟', // TR BL BR
        0xf => '█', // TL TR BL BR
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

    #[test]
    fn glyph_matches_lit_quadrants() {
        // Each pattern is drawn as [top-left, top-right, bottom-left, bottom-right].
        let cases = [
            ("....", ' '),
            ("#...", '▘'),
            (".#..", '▝'),
            ("..#.", '▖'),
            ("...#", '▗'),
            ("##..", '▀'),
            ("..##", '▄'),
            ("#.#.", '▌'),
            (".#.#", '▐'),
            ("#..#", '▚'),
            (".##.", '▞'),
            ("###.", '▛'),
            ("##.#", '▜'),
            ("#.##", '▙'),
            (".###", '▟'),
            ("####", '█'),
        ];
        for (pattern, glyph) in cases {
            let hit: Vec<bool> = pattern.chars().map(|c| c == '#').collect();
            assert_eq!(quadrant_char(quadrant_bits(&hit)), glyph, "{pattern}");
        }
    }
}
