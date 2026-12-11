use glyphray_core::CellSample;
use glyphray_core::{Rgb, SubCellResolution, TerminalCell};

use crate::braille::{braille_bits_for_grid, braille_char};
use crate::half_block::half_block_char;
use crate::quadrant::{quadrant_bits, quadrant_char};
use crate::two_color::{contrast, TwoColor};

/// Encodes sub-cell raster data into a terminal cell.
pub trait GlyphEncoder: Send + Sync {
    fn resolution(&self) -> SubCellResolution;

    /// `clear` is used for samples without any coverage. In partly covered ones, the uncovered
    /// sub-cells carry their own color in [`CellSample::sub_colors`].
    fn encode(&self, sample: &CellSample, clear: Rgb) -> TerminalCell;
}

/// 2×4 dots per cell.
///
/// Dots do not fill their sub-cell, so a surface is drawn as dots over a dimmed background. Where
/// two clearly different surfaces fill a cell, the brighter one gets the dots and the other the
/// background, dimmed like in the cells around it.
#[derive(Debug, Clone, Copy, Default)]
pub struct BrailleGlyphEncoder;

impl BrailleGlyphEncoder {
    /// Up to this [`contrast`], a covered cell is drawn as one surface. Otherwise smooth shading
    /// would break up the dot pattern. The average color is then off by less than this.
    const SAME_SURFACE_CONTRAST: u8 = 32;
}

impl GlyphEncoder for BrailleGlyphEncoder {
    fn resolution(&self) -> SubCellResolution {
        SubCellResolution::BRAILLE
    }

    fn encode(&self, sample: &CellSample, clear: Rgb) -> TerminalCell {
        if !sample.sub_hit.contains(&true) {
            return TerminalCell::blank(clear);
        }
        let two_surfaces = !sample.sub_hit.contains(&false)
            && contrast(&sample.sub_colors) > Self::SAME_SURFACE_CONTRAST;
        let colors = if two_surfaces {
            TwoColor {
                background: sample.background,
                ..TwoColor::fit(sample)
            }
        } else {
            TwoColor::coverage(sample)
        };
        cell(braille_char(braille_bits_for_grid(&colors.lit)), colors)
    }
}

/// Upper and lower half of the cell. Always exact, as each half has a color of its own.
#[derive(Debug, Clone, Copy, Default)]
pub struct HalfBlockGlyphEncoder;

impl GlyphEncoder for HalfBlockGlyphEncoder {
    fn resolution(&self) -> SubCellResolution {
        SubCellResolution::HALF_BLOCK
    }

    fn encode(&self, sample: &CellSample, clear: Rgb) -> TerminalCell {
        if !sample.sub_hit.contains(&true) {
            return TerminalCell::blank(clear);
        }
        let colors = TwoColor::fit(sample);
        cell(half_block_char(colors.lit[0], colors.lit[1]), colors)
    }
}

/// 2×2 blocks per cell. Exact for up to two colors, otherwise the closest match.
#[derive(Debug, Clone, Copy, Default)]
pub struct QuadrantGlyphEncoder;

impl GlyphEncoder for QuadrantGlyphEncoder {
    fn resolution(&self) -> SubCellResolution {
        SubCellResolution::QUADRANT
    }

    fn encode(&self, sample: &CellSample, clear: Rgb) -> TerminalCell {
        if !sample.sub_hit.contains(&true) {
            return TerminalCell::blank(clear);
        }
        let colors = TwoColor::fit(sample);
        cell(quadrant_char(quadrant_bits(&colors.lit)), colors)
    }
}

fn cell(glyph: char, colors: TwoColor) -> TerminalCell {
    TerminalCell {
        glyph,
        foreground: colors.foreground,
        background: colors.background,
        attributes: Default::default(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const CLEAR: Rgb = Rgb {
        r: 10,
        g: 20,
        b: 40,
    };
    const DARK: Rgb = Rgb { r: 90, g: 0, b: 0 };
    const BRIGHT: Rgb = Rgb {
        r: 0,
        g: 250,
        b: 90,
    };

    const DIMMED: Rgb = Rgb {
        r: 38,
        g: 13,
        b: 26,
    };

    /// One sub-cell per item; `None` is uncovered.
    fn sample(surfaces: &[Option<Rgb>]) -> CellSample {
        let mut sample = CellSample::new(surfaces.len(), f32::INFINITY, CLEAR);
        for (i, surface) in surfaces.iter().enumerate() {
            if let Some(color) = surface {
                sample.try_set_subcell(i, 0.5, *color);
            }
        }
        sample.background = DIMMED;
        sample
    }

    /// All ways to fill `count` sub-cells with two kinds of content.
    fn mixtures(count: usize, a: Option<Rgb>, b: Option<Rgb>) -> Vec<Vec<Option<Rgb>>> {
        (0..1 << count)
            .map(|bits: u32| {
                (0..count)
                    .map(|i| if bits >> i & 1 == 1 { a } else { b })
                    .collect()
            })
            .collect()
    }

    /// Every mixture of two colors must come out as exactly those colors in the right places.
    fn assert_exact(encoder: &dyn GlyphEncoder, glyph_for: impl Fn(&[bool]) -> char) {
        let count = encoder.resolution().subcell_count();
        for (a, b) in [
            (Some(BRIGHT), Some(DARK)),
            (Some(BRIGHT), None),
            (Some(DARK), None),
        ] {
            for surfaces in mixtures(count, a, b) {
                let cell = encoder.encode(&sample(&surfaces), CLEAR);
                let lit: Vec<bool> = surfaces.iter().map(|s| *s == a).collect();
                if lit.contains(&true) && lit.contains(&false) {
                    assert_eq!(cell.glyph, glyph_for(&lit), "{surfaces:?}");
                    assert_eq!(cell.foreground, a.unwrap());
                    let covered = if count == 8 { Some(DIMMED) } else { b };
                    assert_eq!(cell.background, b.and(covered).unwrap_or(CLEAR));
                } else if let Some(color) = surfaces[0] {
                    assert_eq!(cell.glyph, glyph_for(&vec![true; count]));
                    assert_eq!(cell.foreground, color);
                } else {
                    assert_eq!(cell, TerminalCell::blank(CLEAR));
                }
            }
        }
    }

    #[test]
    fn two_colors_are_exact() {
        assert_exact(&HalfBlockGlyphEncoder, |lit| {
            half_block_char(lit[0], lit[1])
        });
        assert_exact(&QuadrantGlyphEncoder, |lit| {
            quadrant_char(quadrant_bits(lit))
        });
        assert_exact(&BrailleGlyphEncoder, |lit| {
            braille_char(braille_bits_for_grid(lit))
        });
    }

    #[test]
    fn quadrant_is_the_closest_possible_match() {
        let mut state = 11u32;
        let mut random = |limit: u32| {
            state = state.wrapping_mul(1_664_525).wrapping_add(1_013_904_223);
            (state >> 16) % limit
        };
        let distance = |a: Rgb, b: Rgb| -> i32 {
            let channels = [(a.r, b.r), (a.g, b.g), (a.b, b.b)];
            channels
                .iter()
                .map(|&(a, b)| (i32::from(a) - i32::from(b)).pow(2))
                .sum()
        };
        for _ in 0..2000 {
            let surfaces = [0; 4].map(|_| {
                let color = Rgb::new(random(256) as u8, random(256) as u8, random(256) as u8);
                (random(4) > 0).then_some(color)
            });
            let sample = sample(&surfaces);
            if !sample.sub_hit.contains(&true) {
                continue;
            }
            let cell = QuadrantGlyphEncoder.encode(&sample, CLEAR);
            let error = |lit: &dyn Fn(usize) -> bool, foreground, background| -> i32 {
                let shown = |i| if lit(i) { foreground } else { background };
                (0..4)
                    .map(|i| distance(sample.sub_colors[i], shown(i)))
                    .sum()
            };
            let bits = (0..16u8)
                .find(|&bits| quadrant_char(bits) == cell.glyph)
                .unwrap();
            let actual = error(&|i| bits >> i & 1 == 1, cell.foreground, cell.background);

            // No way of splitting the covered sub-cells from the rest may beat it, whichever of
            // the cell's own colors or their averages are used. The margin is for rounding.
            for lit in 0..16usize {
                if (0..4).any(|i| lit >> i & 1 == 1 && !sample.sub_hit[i]) {
                    continue;
                }
                let mean = |wanted: usize| {
                    let group: Vec<Rgb> = (0..4)
                        .filter(|i| lit >> i & 1 == wanted)
                        .map(|i| sample.sub_colors[i])
                        .collect();
                    let average = |channel: fn(&Rgb) -> u8| {
                        let sum: u32 = group.iter().map(|c| u32::from(channel(c))).sum();
                        (sum / group.len().max(1) as u32) as u8
                    };
                    Rgb::new(average(|c| c.r), average(|c| c.g), average(|c| c.b))
                };
                let alternative = error(&|i| lit >> i & 1 == 1, mean(1), mean(0));
                assert!(
                    actual <= alternative + 12,
                    "{surfaces:?}: {actual} > {alternative}"
                );
            }
        }
    }

    #[test]
    fn covered_block_cells_have_no_contrasting_background() {
        // Fonts often leave gaps around block glyphs, where the background shows.
        for difference in [0, 1] {
            let colors = [100, 100, 100, 100 + difference].map(|r| Some(Rgb::new(r, 50, 50)));
            let cell = QuadrantGlyphEncoder.encode(&sample(&colors), CLEAR);
            assert!(
                contrast(&[cell.foreground, cell.background]) <= 1,
                "{cell:?}"
            );
        }
    }

    #[test]
    fn resolutions_match_the_glyphs() {
        assert_eq!(
            BrailleGlyphEncoder.resolution(),
            SubCellResolution::new(2, 4)
        );
        assert_eq!(
            HalfBlockGlyphEncoder.resolution(),
            SubCellResolution::new(1, 2)
        );
        assert_eq!(
            QuadrantGlyphEncoder.resolution(),
            SubCellResolution::new(2, 2)
        );
    }

    #[test]
    fn braille_splits_above_the_contrast_limit() {
        for (difference, glyph) in [(32, '⣿'), (33, '⡇')] {
            let (bright, dark) = (Rgb::new(100 + difference, 0, 0), Rgb::new(100, 0, 0));
            let surfaces: Vec<_> = (0..8)
                .map(|i| Some(if i % 2 == 0 { bright } else { dark }))
                .collect();
            let cell = BrailleGlyphEncoder.encode(&sample(&surfaces), CLEAR);
            assert_eq!(cell.glyph, glyph, "{difference}");
        }
    }

    #[test]
    fn quadrant_merges_the_closest_of_three_colors() {
        let almost_dark = Rgb::new(100, 0, 0);
        let surfaces = [Some(BRIGHT), Some(DARK), Some(almost_dark), Some(BRIGHT)];
        let cell = QuadrantGlyphEncoder.encode(&sample(&surfaces), CLEAR);
        assert_eq!(cell.glyph, '▚');
        assert_eq!(cell.foreground, BRIGHT);
        assert_eq!(cell.background, Rgb::new(95, 0, 0));
    }

    #[test]
    fn braille_keeps_all_dots_on_smooth_shading() {
        let surfaces: Vec<_> = (0..8)
            .map(|i| Some(Rgb::new(100 + 4 * i, 50, 50)))
            .collect();
        let cell = BrailleGlyphEncoder.encode(&sample(&surfaces), CLEAR);
        assert_eq!(cell.glyph, '⣿');
        assert_eq!(cell.foreground, Rgb::new(114, 50, 50));
        assert_eq!(cell.background, DIMMED);
    }
}
