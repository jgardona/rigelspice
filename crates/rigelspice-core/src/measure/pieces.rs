//! The signal inside a measurement window: straight lines between samples, with the values at the
//! window edges interpolated.

use super::{Series, Window, interpolate};

/// A point of the signal.
pub(super) type Point = (f64, f64);

/// The points of the signal from the start to the end of the window: the samples inside it, with
/// an interpolated point at an edge that falls between samples. A value that is not finite is
/// kept, so that callers see where the line breaks.
pub(super) fn points<'a>(
    series: &Series<'a>,
    window: Window,
) -> impl Iterator<Item = Point> + Clone + 'a {
    let (xs, ys) = (series.xs(), series.ys());
    let first = xs.partition_point(|&x| x < window.start());
    let end = xs.partition_point(|&x| x <= window.end()).max(first);
    // Samples exactly on an edge, including both sides of a jump, are samples of the window.
    let edge = move |x: f64, on_a_sample: bool| {
        (!on_a_sample).then(|| (x, interpolate(xs, ys, x).unwrap_or(f64::NAN)))
    };
    let start = edge(window.start(), xs.get(first) == Some(&window.start()));
    let last = edge(window.end(), end > first && xs[end - 1] == window.end());
    start
        .into_iter()
        .chain((first..end).map(move |i| (xs[i], ys[i])))
        .chain(last)
}

/// The straight pieces of the signal whose two ends are finite.
pub(super) fn pieces(
    points: impl Iterator<Item = Point> + Clone,
) -> impl Iterator<Item = (Point, Point)> {
    points
        .clone()
        .zip(points.skip(1))
        .filter(|(a, b)| a.1.is_finite() && b.1.is_finite())
}

/// Number of samples in the window that are not finite and so are left out.
pub(super) fn skipped(series: &Series<'_>, window: Window) -> usize {
    let xs = series.xs();
    let first = xs.partition_point(|&x| x < window.start());
    let end = xs.partition_point(|&x| x <= window.end()).max(first);
    series.ys()[first..end]
        .iter()
        .filter(|y| !y.is_finite())
        .count()
}

/// Smallest and largest finite value in the window.
pub(super) fn extremes(points: impl Iterator<Item = Point>) -> Option<(f64, f64)> {
    points
        .map(|(_, y)| y)
        .filter(|y| y.is_finite())
        .fold(None, |range, y| {
            let (low, high) = range.unwrap_or((y, y));
            Some((low.min(y), high.max(y)))
        })
}

/// A signal whose span is no more than this part of its magnitude is flat: what is left is
/// rounding.
const FLAT: f64 = 1e-12;

/// Whether a signal between `minimum` and `maximum` does not change.
pub(super) fn is_flat(minimum: f64, maximum: f64) -> bool {
    maximum - minimum <= FLAT * minimum.abs().max(maximum.abs())
}

/// The X value at which the line from `a` to `b` has the value `level`.
pub(super) fn crossing(a: Point, b: Point, level: f64) -> f64 {
    if b.1 == a.1 {
        a.0
    } else {
        a.0 + (level - a.1) / (b.1 - a.1) * (b.0 - a.0)
    }
}
