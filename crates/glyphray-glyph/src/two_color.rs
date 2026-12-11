//! A terminal cell has one foreground and one background color, but its sub-cells may show several
//! surfaces and the clear color. This decides which sub-cells get which of the two.

use glyphray_core::{CellSample, Rgb};

/// Most sub-cells any encoder uses (braille).
pub const MAX_SUBCELLS: usize = 8;

/// Assignment of sub-cells to the foreground (lit) or background color.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct TwoColor {
    pub lit: [bool; MAX_SUBCELLS],
    pub foreground: Rgb,
    pub background: Rgb,
}

impl TwoColor {
    /// The assignment with the least squared color error over all sub-cells.
    ///
    /// Exact if the cell shows at most two colors. Only covered sub-cells are ever lit. If all are
    /// covered, the foreground is the brighter color.
    pub fn fit(sample: &CellSample) -> Self {
        let colors = &sample.sub_colors[..];
        if contrast(colors) == 0 {
            return Self::new(bits(&sample.sub_hit), colors[0], colors[0]);
        }
        let covered = bits(&sample.sub_hit);
        let all = (1 << colors.len()) - 1;

        // Visit the non-empty subsets of `covered`, from the full set down.
        let (mut best, mut best_error) = (covered, f32::INFINITY);
        let mut candidate = covered;
        while candidate != 0 && best_error > 0.5 {
            let error = spread(colors, candidate) + spread(colors, all & !candidate);
            // Rounding must not decide between equally good candidates.
            if error < best_error - 0.5 {
                (best, best_error) = (candidate, error);
            }
            candidate = (candidate - 1) & covered;
        }

        let rest = all & !best;
        let foreground = mean(colors, best).unwrap_or_default();
        let background = mean(colors, rest).unwrap_or(foreground);
        if covered == all && background.luminance() > foreground.luminance() {
            Self::new(rest, background, foreground)
        } else {
            Self::new(best, foreground, background)
        }
    }

    /// Light exactly the covered sub-cells, in their average color.
    pub fn coverage(sample: &CellSample) -> Self {
        let covered = bits(&sample.sub_hit);
        let foreground = mean(&sample.sub_colors, covered).unwrap_or_default();
        let background = mean(&sample.sub_colors, !covered).unwrap_or(sample.background);
        Self::new(covered, foreground, background)
    }

    fn new(lit: u32, foreground: Rgb, background: Rgb) -> Self {
        Self {
            lit: std::array::from_fn(|i| lit >> i & 1 == 1),
            foreground,
            background,
        }
    }
}

/// Largest difference between any two sub-cells in any color channel.
pub fn contrast(colors: &[Rgb]) -> u8 {
    let range = |channel: fn(&Rgb) -> u8| {
        let values = colors.iter().map(channel);
        values.clone().max().unwrap_or(0) - values.min().unwrap_or(0)
    };
    range(|c| c.r).max(range(|c| c.g)).max(range(|c| c.b))
}

fn bits(flags: &[bool]) -> u32 {
    debug_assert!(flags.len() <= MAX_SUBCELLS);
    flags
        .iter()
        .enumerate()
        .fold(0, |bits, (i, &flag)| bits | u32::from(flag) << i)
}

fn members(colors: &[Rgb], set: u32) -> impl Iterator<Item = [f32; 3]> + '_ {
    let in_set = move |&(i, _): &(usize, &Rgb)| set >> i & 1 == 1;
    let channels = |(_, c): (usize, &Rgb)| [f32::from(c.r), f32::from(c.g), f32::from(c.b)];
    colors.iter().enumerate().filter(in_set).map(channels)
}

fn mean_channels(colors: &[Rgb], set: u32) -> Option<[f32; 3]> {
    let count = members(colors, set).count();
    let sum = members(colors, set).fold([0.0; 3], |sum, c| [0, 1, 2].map(|i| sum[i] + c[i]));
    (count > 0).then(|| sum.map(|channel| channel / count as f32))
}

fn mean(colors: &[Rgb], set: u32) -> Option<Rgb> {
    mean_channels(colors, set).map(|c| {
        let [r, g, b] = c.map(|channel| channel.round() as u8);
        Rgb::new(r, g, b)
    })
}

/// Sum of squared distances from the mean.
fn spread(colors: &[Rgb], set: u32) -> f32 {
    let Some(mean) = mean_channels(colors, set) else {
        return 0.0;
    };
    members(colors, set)
        .flat_map(|c| [0, 1, 2].map(|i| (c[i] - mean[i]).powi(2)))
        .sum()
}
