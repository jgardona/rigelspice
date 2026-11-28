//! Frequency response measurements of a signal in decibels against frequency (spec 003, FR-021),
//! as defined in the measurement contract of that feature.

use super::pieces::{Point, crossing, skipped};
use super::{Series, Unavailable, Window};

/// A cutoff lies this many times log10(√2) decibels under the peak: 3.01 dB, half the power.
const CUTOFF_DROP: f64 = 20.0;

/// The frequency response measurements of a gain over a window. Frequencies are in hertz.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Response {
    /// The largest gain, in the unit of the signal (decibels).
    pub peak_gain: f64,
    /// The frequency of the largest gain.
    pub peak_frequency: f64,
    /// The first frequency below the peak where the gain is 3.01 dB under it.
    pub lower_cutoff: Result<f64, Unavailable>,
    /// The first frequency above the peak where the gain is 3.01 dB under it.
    pub upper_cutoff: Result<f64, Unavailable>,
    /// Upper minus lower cutoff.
    pub bandwidth: Result<f64, Unavailable>,
    /// Number of samples left out because they are not finite.
    pub skipped: usize,
}

/// Measures a gain in decibels, given against frequency in hertz.
///
/// # Errors
///
/// [`Unavailable::NoData`] when the window holds no finite sample at a positive frequency.
pub fn response(series: &Series<'_>, window: Window) -> Result<Response, Unavailable> {
    let (xs, ys) = (series.xs(), series.ys());
    let first = xs.partition_point(|&f| f < window.start());
    let end = xs.partition_point(|&f| f <= window.end()).max(first);
    let usable = |i: usize| xs[i] > 0.0 && ys[i].is_finite();
    // The largest sample in the window; the first of equal ones.
    let peak = (first..end)
        .filter(|&i| usable(i))
        .reduce(|best, i| if ys[i] > ys[best] { i } else { best })
        .ok_or(Unavailable::NoData)?;
    // The gain against the logarithm of the frequency: the samples of the window, and the
    // values at its edges where they fall between samples.
    let edge = |f: f64| -> Option<Point> {
        let i = xs.partition_point(|&x| x < f);
        if i == 0 || i >= xs.len() || xs[i] == f || !usable(i - 1) || !usable(i) {
            return None;
        }
        let (a, b) = ((xs[i - 1].log10(), ys[i - 1]), (xs[i].log10(), ys[i]));
        let x = f.log10();
        Some((x, a.1 + (b.1 - a.1) * (x - a.0) / (b.0 - a.0)))
    };
    let sample = |i: usize| (xs[i].log10(), ys[i]);
    let below = (first..peak)
        .rev()
        .filter(|&i| usable(i))
        .map(sample)
        .chain(edge(window.start()));
    let above = (peak + 1..end)
        .filter(|&i| usable(i))
        .map(sample)
        .chain(edge(window.end()));
    let threshold = ys[peak] - CUTOFF_DROP * 2f64.sqrt().log10();
    let cutoff = |side: &mut dyn Iterator<Item = Point>| {
        let mut previous = sample(peak);
        for point in side {
            if point.1 <= threshold {
                return Ok(10f64.powf(crossing(previous, point, threshold)));
            }
            previous = point;
        }
        Err(Unavailable::NoCutoff)
    };
    let lower_cutoff = cutoff(&mut { below });
    let upper_cutoff = cutoff(&mut { above });
    Ok(Response {
        peak_gain: ys[peak],
        peak_frequency: xs[peak],
        lower_cutoff,
        upper_cutoff,
        bandwidth: lower_cutoff.and_then(|low| upper_cutoff.map(|high| high - low)),
        skipped: skipped(series, window),
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    /// 100 points per decade from 10 Hz to 1 MHz, as `.ac dec 100 10 1meg` gives.
    fn sweep(gain_db: impl Fn(f64) -> f64) -> (Vec<f64>, Vec<f64>) {
        let xs: Vec<f64> = (0..=500)
            .map(|i| 10f64.powf(1.0 + f64::from(i) / 100.0))
            .collect();
        let ys = xs.iter().map(|&f| gain_db(f)).collect();
        (xs, ys)
    }

    fn measure(xs: &[f64], ys: &[f64], from: f64, to: f64) -> Result<Response, Unavailable> {
        let series = Series::new(xs, ys).unwrap();
        response(&series, Window::new(from, to, &series)?)
    }

    /// Within 1 % (SC-004).
    fn close(value: Result<f64, Unavailable>, expected: f64) {
        let value = value.unwrap_or_else(|e| panic!("{e}, expected {expected}"));
        assert!(
            (value - expected).abs() <= 0.01 * expected,
            "{value} != {expected}"
        );
    }

    /// First-order low-pass with its cutoff at 1/(2π·1 kΩ·100 nF).
    fn low_pass() -> (f64, impl Fn(f64) -> f64) {
        let cutoff = 1.0 / (std::f64::consts::TAU * 1e3 * 100e-9);
        (cutoff, move |f: f64| {
            -10.0 * (1.0 + (f / cutoff).powi(2)).log10()
        })
    }

    #[test]
    fn a_low_pass_has_an_upper_cutoff_only() {
        let (cutoff, gain) = low_pass();
        let (xs, ys) = sweep(gain);
        let r = measure(&xs, &ys, 10.0, 1e6).unwrap();
        assert!(r.peak_gain.abs() < 0.001);
        assert_eq!(r.peak_frequency, 10.0);
        close(r.upper_cutoff, cutoff);
        assert_eq!(r.lower_cutoff, Err(Unavailable::NoCutoff));
        assert_eq!(r.bandwidth, Err(Unavailable::NoCutoff));
    }

    #[test]
    fn a_band_pass_has_both_cutoffs_and_a_bandwidth() {
        // Second order with f0 = 1 kHz and Q = 2; analytical cutoffs
        // f0·(√(1 + 1/(4Q²)) ∓ 1/(2Q)) and bandwidth f0/Q.
        let (f0, q) = (1000.0, 2.0);
        let (xs, ys) = sweep(|f| -10.0 * (1.0 + (q * (f / f0 - f0 / f)).powi(2)).log10());
        let r = measure(&xs, &ys, 10.0, 1e6).unwrap();
        assert!(r.peak_gain.abs() < 0.001);
        close(Ok(r.peak_frequency), f0);
        let root = (1.0 + 1.0 / (4.0 * q * q)).sqrt();
        close(r.lower_cutoff, f0 * (root - 0.5 / q));
        close(r.upper_cutoff, f0 * (root + 0.5 / q));
        close(r.bandwidth, f0 / q);
    }

    #[test]
    fn cutoffs_are_interpolated_against_the_logarithm_of_the_frequency() {
        // 0 dB at 100 Hz and -6.0206 dB at 10 kHz: half way down is half way in decades.
        let drop = 20.0 * 2f64.sqrt().log10();
        let r = measure(&[100.0, 10_000.0], &[0.0, -2.0 * drop], 100.0, 10_000.0).unwrap();
        assert!((r.upper_cutoff.unwrap() - 1000.0).abs() < 1e-6, "{r:?}");
    }

    #[test]
    fn only_the_window_counts() {
        let (cutoff, gain) = low_pass();
        let (xs, ys) = sweep(gain);
        // From well above the cutoff on, the peak is the gain at the start and the cutoff lies
        // 3 dB below that.
        let r = measure(&xs, &ys, 10.0 * cutoff, 1e6).unwrap();
        assert!(r.peak_gain < -19.0 && r.peak_frequency >= 10.0 * cutoff);
        assert!(r.upper_cutoff.unwrap() > 10.0 * cutoff);
        // A window that ends before the gain has fallen has no cutoff.
        let r = measure(&xs, &ys, 10.0, cutoff / 2.0).unwrap();
        assert_eq!(r.upper_cutoff, Err(Unavailable::NoCutoff));
    }

    #[test]
    fn infinite_gains_are_left_out() {
        let r = measure(
            &[10.0, 100.0, 1000.0],
            &[f64::NEG_INFINITY, 0.0, -10.0],
            10.0,
            1000.0,
        )
        .unwrap();
        assert_eq!((r.peak_gain, r.skipped), (0.0, 1));
        assert_eq!(r.lower_cutoff, Err(Unavailable::NoCutoff));
        assert!(r.upper_cutoff.is_ok());
    }
}
