//! Amplitude measurements (spec 003, FR-016), as defined in the measurement contract of that
//! feature.

use super::pieces::{extremes, pieces, points, skipped};
use super::{Series, Unavailable, Window};

/// The amplitude measurements of a signal over a window.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Amplitude {
    /// Smallest value.
    pub minimum: f64,
    /// Largest value.
    pub maximum: f64,
    /// Largest minus smallest value.
    pub peak_to_peak: f64,
    /// Mean over X.
    pub mean: f64,
    /// Root of the mean square over X.
    pub rms: f64,
    /// Number of samples left out because they are not finite.
    pub skipped: usize,
}

/// Measures the amplitude of `series` over `window`, taking the signal as straight lines between
/// its samples, so that mean and RMS do not depend on how densely a part is sampled.
///
/// # Errors
///
/// [`Unavailable::NoData`] when the window holds no finite stretch of the signal.
pub fn amplitude(series: &Series<'_>, window: Window) -> Result<Amplitude, Unavailable> {
    let points = points(series, window);
    let (minimum, maximum) = extremes(points.clone()).ok_or(Unavailable::NoData)?;
    let (mut length, mut area, mut square) = (0.0, 0.0, 0.0);
    for ((x0, y0), (x1, y1)) in pieces(points) {
        let width = x1 - x0;
        length += width;
        // The exact integrals of the straight line and of its square.
        area += width * (y0 + y1) / 2.0;
        square += width * (y0 * y0 + y0 * y1 + y1 * y1) / 3.0;
    }
    if length <= 0.0 {
        return Err(Unavailable::NoData);
    }
    Ok(Amplitude {
        minimum,
        maximum,
        peak_to_peak: maximum - minimum,
        mean: area / length,
        rms: (square / length).sqrt(),
        skipped: skipped(series, window),
    })
}

#[cfg(test)]
mod tests {
    use std::f64::consts::{SQRT_2, TAU};

    use super::*;

    fn measure(xs: &[f64], ys: &[f64], from: f64, to: f64) -> Result<Amplitude, Unavailable> {
        let series = Series::new(xs, ys).expect("ascending");
        amplitude(&series, Window::new(from, to, &series)?)
    }

    /// Within 0.5 % of `expected`, or of `scale` when zero is expected (SC-004).
    fn close(value: f64, expected: f64, scale: f64) {
        let reference = if expected == 0.0 {
            scale
        } else {
            expected.abs()
        };
        assert!(
            (value - expected).abs() <= 0.005 * reference,
            "{value} != {expected}"
        );
    }

    #[test]
    fn a_sine_over_whole_periods() {
        // Analytical: mean 0 and RMS A/√2.
        let xs: Vec<f64> = (0..=2000).map(|i| f64::from(i) * 5e-6).collect();
        let ys: Vec<f64> = xs.iter().map(|t| 3.0 * (TAU * 1000.0 * t).sin()).collect();
        let a = measure(&xs, &ys, 0.0, 10e-3).unwrap();
        close(a.minimum, -3.0, 0.0);
        close(a.maximum, 3.0, 0.0);
        close(a.peak_to_peak, 6.0, 0.0);
        close(a.mean, 0.0, 6.0);
        close(a.rms, 3.0 / SQRT_2, 0.0);
        assert_eq!(a.skipped, 0);
    }

    #[test]
    fn uneven_sampling_does_not_change_mean_and_rms() {
        // One straight line from 0 to 1, sampled a thousand times in its first tenth and once
        // for the rest: mean 1/2 and RMS 1/√3 (analytical), where the samples average 0.05.
        let mut xs: Vec<f64> = (0..1000).map(|i| f64::from(i) * 1e-4).collect();
        xs.push(1.0);
        let a = measure(&xs, &xs, 0.0, 1.0).unwrap();
        assert!((a.mean - 0.5).abs() < 1e-12, "{}", a.mean);
        assert!((a.rms - 1.0 / 3f64.sqrt()).abs() < 1e-12, "{}", a.rms);
    }

    #[test]
    fn window_edges_between_samples_are_interpolated() {
        let xs = [0.0, 1.0, 2.0];
        let ys = [0.0, 10.0, 0.0];
        let a = measure(&xs, &ys, 0.5, 1.5).unwrap();
        assert_eq!((a.minimum, a.maximum, a.peak_to_peak), (5.0, 10.0, 5.0));
        assert!((a.mean - 7.5).abs() < 1e-12);
        // A window inside one piece.
        let a = measure(&xs, &ys, 0.2, 0.4).unwrap();
        assert!((a.minimum - 2.0).abs() < 1e-12 && (a.maximum - 4.0).abs() < 1e-12);
        assert!((a.mean - 3.0).abs() < 1e-12);
    }

    #[test]
    fn values_that_are_not_finite_are_left_out_and_counted() {
        let xs = [0.0, 1.0, 2.0, 3.0, 4.0];
        let ys = [2.0, 2.0, f64::NAN, 4.0, 4.0];
        let a = measure(&xs, &ys, 0.0, 4.0).unwrap();
        assert_eq!((a.minimum, a.maximum, a.skipped), (2.0, 4.0, 1));
        // Only the two finite stretches count.
        assert!((a.mean - 3.0).abs() < 1e-12);
        let a = measure(&xs, &[f64::NEG_INFINITY; 5], 0.0, 4.0);
        assert_eq!(a, Err(Unavailable::NoData));
    }

    #[test]
    fn a_flat_signal_has_values_and_an_empty_window_none() {
        let xs = [0.0, 1.0];
        let a = measure(&xs, &[2.0, 2.0], 0.0, 1.0).unwrap();
        assert_eq!((a.peak_to_peak, a.mean, a.rms), (0.0, 2.0, 2.0));
        assert_eq!(measure(&xs, &xs, 5.0, 6.0), Err(Unavailable::NoData));
        assert_eq!(measure(&xs, &xs, 0.5, 0.5), Err(Unavailable::EmptyWindow));
    }
}
