//! Features of a signal that cursors snap to: peaks, valleys and zero crossings (spec 003,
//! FR-013), as defined in the measurement contract of that feature.

use super::Series;

/// A kind of place on a signal.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Feature {
    /// A local maximum.
    #[default]
    Peak,
    /// A local minimum.
    Valley,
    /// A change of sign.
    ZeroCrossing,
}

/// The X values of every `feature` of `series`, ascending.
///
/// A peak counts when the signal falls from it by at least `threshold` on both sides before it
/// rises higher; valleys mirror this. Zero crossings do not use the threshold.
pub fn find(series: &Series<'_>, feature: Feature, threshold: f64) -> Vec<f64> {
    let (xs, ys) = (series.xs(), series.ys());
    let mut out = Vec::new();
    // Each unbroken stretch of finite values on its own: nothing is known across a break.
    let mut start = 0;
    while start < ys.len() {
        let end = ys[start..]
            .iter()
            .position(|y| !y.is_finite())
            .map_or(ys.len(), |n| start + n);
        let (xs, ys) = (&xs[start..end], &ys[start..end]);
        match feature {
            Feature::Peak => maxima(xs, ys, 1.0, threshold, &mut out),
            Feature::Valley => maxima(xs, ys, -1.0, threshold, &mut out),
            Feature::ZeroCrossing => zero_crossings(xs, ys, &mut out),
        }
        start = end + 1;
    }
    out
}

/// The peaks of `sign · ys`: with `sign` -1, the valleys of `ys`.
fn maxima(xs: &[f64], ys: &[f64], sign: f64, threshold: f64, out: &mut Vec<f64>) {
    let Some(&first) = ys.first() else {
        return;
    };
    // The lowest value since the last peak; the signal must rise from it to make a new one.
    let mut low = sign * first;
    // The highest value of a rise that is large enough: its first and last sample.
    let mut top: Option<(f64, usize, usize)> = None;
    for (i, &y) in ys.iter().enumerate() {
        let y = sign * y;
        match top {
            None => {
                low = low.min(y);
                if y > low && y - low >= threshold {
                    top = Some((y, i, i));
                }
            }
            Some((high, from, to)) => {
                if y > high {
                    top = Some((y, i, i));
                } else if y == high && i == to + 1 {
                    top = Some((high, from, i));
                } else if y < high && high - y >= threshold {
                    // Fallen far enough on this side too: the middle of a flat top.
                    out.push(xs[from.midpoint(to)]);
                    (top, low) = (None, y);
                }
            }
        }
    }
}

/// Where the signal changes sign, between samples by straight-line interpolation. A stretch at
/// exactly zero between two signs counts once, at its middle.
fn zero_crossings(xs: &[f64], ys: &[f64], out: &mut Vec<f64>) {
    // The last sample that was not zero.
    let mut signed: Option<usize> = None;
    for (i, &y) in ys.iter().enumerate() {
        if y == 0.0 {
            continue;
        }
        if let Some(j) = signed
            && (ys[j] < 0.0) != (y < 0.0)
        {
            out.push(if i == j + 1 {
                xs[j] - ys[j] * (xs[i] - xs[j]) / (y - ys[j])
            } else {
                f64::midpoint(xs[j + 1], xs[i - 1])
            });
        }
        signed = Some(i);
    }
}

#[cfg(test)]
mod tests {
    use std::f64::consts::TAU;

    use super::*;

    fn found(ys: &[f64], feature: Feature, threshold: f64) -> Vec<f64> {
        let xs: Vec<f64> = (0..ys.len()).map(|i| i as f64).collect();
        find(&Series::new(&xs, ys).unwrap(), feature, threshold)
    }

    #[test]
    fn peaks_and_valleys_of_a_sine_are_one_period_apart() {
        let xs: Vec<f64> = (0..=3000).map(|i| f64::from(i) * 1e-3).collect();
        let ys: Vec<f64> = xs.iter().map(|x| (TAU * x).sin()).collect();
        let series = Series::new(&xs, &ys).unwrap();
        let close = |found: Vec<f64>, expected: [f64; 3]| {
            assert_eq!(found.len(), 3, "{found:?}");
            for (a, b) in found.iter().zip(expected) {
                assert!((a - b).abs() <= 1e-3, "{found:?}");
            }
        };
        close(find(&series, Feature::Peak, 0.02), [0.25, 1.25, 2.25]);
        close(find(&series, Feature::Valley, 0.02), [0.75, 1.75, 2.75]);
    }

    #[test]
    fn bumps_below_the_threshold_are_ignored() {
        let ys = [0.0, 5.0, 4.95, 5.02, 0.0, 0.05, 0.0, 6.0, 0.0];
        assert_eq!(found(&ys, Feature::Peak, 0.1), [3.0, 7.0]);
        assert_eq!(found(&ys, Feature::Peak, 0.01), [1.0, 3.0, 5.0, 7.0]);
        assert_eq!(found(&ys, Feature::Valley, 0.1), [4.0]);
    }

    #[test]
    fn a_flat_top_counts_once_at_its_middle() {
        let ys = [0.0, 1.0, 2.0, 2.0, 2.0, 1.0, 0.0];
        assert_eq!(found(&ys, Feature::Peak, 0.5), [3.0]);
    }

    #[test]
    fn end_samples_are_neither_peaks_nor_valleys() {
        assert!(found(&[3.0, 2.0, 1.0], Feature::Peak, 0.1).is_empty());
        assert!(found(&[3.0, 2.0, 1.0], Feature::Valley, 0.1).is_empty());
        assert!(found(&[1.0, 2.0, 3.0], Feature::Peak, 0.1).is_empty());
        assert!(found(&[2.0, 2.0, 2.0], Feature::Peak, 0.0).is_empty());
        assert!(found(&[], Feature::Peak, 0.1).is_empty());
    }

    #[test]
    fn zero_crossings_lie_between_the_samples() {
        let xs = [0.0, 1.0, 3.0, 4.0];
        let ys = [-1.0, -1.0, 3.0, -3.0];
        let series = Series::new(&xs, &ys).unwrap();
        assert_eq!(find(&series, Feature::ZeroCrossing, 0.0), [1.5, 3.5]);
    }

    #[test]
    fn a_stretch_at_zero_counts_once_and_touching_does_not() {
        // Through zero by way of a flat stretch: its middle.
        let ys = [-1.0, 0.0, 0.0, 0.0, 1.0];
        assert_eq!(found(&ys, Feature::ZeroCrossing, 0.0), [2.0]);
        // Exactly on a sample.
        assert_eq!(found(&[1.0, 0.0, -1.0], Feature::ZeroCrossing, 0.0), [1.0]);
        // Touching and turning back, and starting or ending at zero.
        assert!(found(&[1.0, 0.0, 0.0, 1.0], Feature::ZeroCrossing, 0.0).is_empty());
        assert!(found(&[0.0, 1.0, 0.0], Feature::ZeroCrossing, 0.0).is_empty());
    }

    #[test]
    fn values_that_are_not_finite_break_the_signal() {
        let ys = [1.0, f64::NAN, -1.0, 0.0, 2.0, 0.0];
        assert_eq!(found(&ys, Feature::ZeroCrossing, 0.0), [3.0]);
        assert_eq!(found(&ys, Feature::Peak, 0.5), [4.0]);
    }
}
