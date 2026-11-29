//! The dash patterns of lines and the tiles of patterned fills (research R5 of feature 007).

use rigelspice_core::painting::{FillPattern, LineStyle};

/// Cells along each side of a fill tile; a cell is one point.
pub const TILE: usize = 8;

/// The lengths of the dashes and gaps of a line style, in multiples of the line width; `None` for
/// a solid line. They are those of the Qt pen styles.
pub fn dashes(style: LineStyle) -> Option<&'static [f32]> {
    match style {
        LineStyle::Solid => None,
        LineStyle::Dash => Some(&[4.0, 2.0]),
        LineStyle::Dot => Some(&[1.0, 2.0]),
        LineStyle::DashDot => Some(&[4.0, 2.0, 1.0, 2.0]),
        LineStyle::DashDotDot => Some(&[4.0, 2.0, 1.0, 2.0, 1.0, 2.0]),
    }
}

/// The rank of a cell in an ordered dither of 64 levels (the Bayer matrix).
fn rank(x: usize, y: usize) -> usize {
    let difference = x ^ y;
    (0..3).fold(0, |value, bit| {
        let pair = (((difference >> bit) & 1) << 1) | ((y >> bit) & 1);
        value | (pair << (4 - 2 * bit))
    })
}

/// Whether the cell at column `x` and row `y` of the tile of `pattern` is painted. The tiles of
/// [`FillPattern::None`] and [`FillPattern::Solid`] are empty and full.
pub fn cell(pattern: FillPattern, x: usize, y: usize) -> bool {
    let (x, y) = (x % TILE, y % TILE);
    // The middle row and column of the line patterns.
    let middle = TILE / 2 - 1;
    // Qt draws the backward hatching rising to the right, and the forward one falling.
    let (rising, falling) = (x + y == TILE - 1, x == y);
    let dense = |cells| rank(x, y) < cells;
    match pattern {
        FillPattern::None => false,
        FillPattern::Solid => true,
        FillPattern::Dense1 => dense(60),
        FillPattern::Dense2 => dense(56),
        FillPattern::Dense3 => dense(40),
        FillPattern::Dense4 => dense(32),
        FillPattern::Dense5 => dense(24),
        FillPattern::Dense6 => dense(8),
        FillPattern::Dense7 => dense(4),
        FillPattern::Horizontal => y == middle,
        FillPattern::Vertical => x == middle,
        FillPattern::Cross => x == middle || y == middle,
        FillPattern::Backward => rising,
        FillPattern::Forward => falling,
        FillPattern::DiagonalCross => rising || falling,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn painted(pattern: FillPattern) -> Vec<(usize, usize)> {
        (0..TILE)
            .flat_map(|y| (0..TILE).map(move |x| (x, y)))
            .filter(|&(x, y)| cell(pattern, x, y))
            .collect()
    }

    #[test]
    fn dense_tiles_cover_their_share() {
        use FillPattern::*;
        let counts: Vec<usize> = [Dense1, Dense2, Dense3, Dense4, Dense5, Dense6, Dense7]
            .map(|p| painted(p).len())
            .to_vec();
        assert_eq!(counts, [60, 56, 40, 32, 24, 8, 4]);
        // Each rank appears once, so the matrix is an ordered dither.
        let mut ranks: Vec<usize> = (0..TILE)
            .flat_map(|y| (0..TILE).map(move |x| rank(x, y)))
            .collect();
        ranks.sort_unstable();
        assert_eq!(ranks, (0..64).collect::<Vec<_>>());
        // Half coverage is a checkerboard.
        assert!(painted(Dense4).iter().all(|(x, y)| (x + y) % 2 == 0));
    }

    #[test]
    fn line_tiles_have_their_direction() {
        use FillPattern::*;
        assert!(painted(Horizontal).iter().all(|&(_, y)| y == 3));
        assert!(painted(Vertical).iter().all(|&(x, _)| x == 3));
        assert_eq!(painted(Horizontal).len(), 8);
        assert_eq!(painted(Cross).len(), 15);
        assert!(painted(Backward).iter().all(|&(x, y)| x + y == 7));
        assert!(painted(Forward).iter().all(|&(x, y)| x == y));
        assert_eq!(painted(DiagonalCross).len(), 16);
        assert!(painted(None).is_empty());
        assert_eq!(painted(Solid).len(), 64);
        assert_eq!(cell(Forward, 9, 17), cell(Forward, 1, 1), "tiles repeat");
    }

    #[test]
    fn dash_arrays_are_those_of_qt() {
        assert_eq!(dashes(LineStyle::Solid), Option::None);
        assert_eq!(dashes(LineStyle::Dash), Some(&[4.0, 2.0][..]));
        for style in LineStyle::ALL.into_iter().skip(1) {
            assert!(dashes(style).is_some_and(|d| d.len() % 2 == 0), "{style:?}");
        }
    }
}
