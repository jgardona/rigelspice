//! The amplitude spectrum of a transient signal (spec 003, FR-030 to FR-032, research R7).

use std::f64::consts::TAU;

use crate::measure::{Series, Window};
use crate::sim::Complex64;

/// The weighting of the samples before the transform.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum WindowFunction {
    /// A raised cosine, which keeps a strong frequency from hiding weak ones far from it.
    #[default]
    Hann,
    /// No weighting.
    Rectangular,
}

/// An amplitude spectrum.
#[derive(Clone, Debug, PartialEq)]
pub struct Spectrum {
    /// Frequencies in hertz, from zero upward, evenly spaced.
    pub frequencies: Vec<f64>,
    /// At each frequency the amplitude (peak) of a sine of that frequency, in the unit of the
    /// signal.
    pub amplitudes: Vec<f64>,
    /// The smallest difference between frequencies that can be told apart: one over the length
    /// of the analyzed range.
    pub resolution: f64,
    /// The highest frequency given.
    pub max_frequency: f64,
    /// The weighting used.
    pub window: WindowFunction,
}

/// Why there is no spectrum.
#[derive(Clone, Copy, Debug, PartialEq, Eq, thiserror::Error)]
pub enum SpectrumError {
    /// Fewer than [`MIN_SAMPLES`] finite samples in the range.
    #[error("too few samples for a spectrum: at least 16 are needed in the range")]
    TooFewSamples,
}

/// The least number of samples in the range that a spectrum is calculated from.
pub const MIN_SAMPLES: usize = 16;

/// Limits of the number of points that a range is resampled to.
const MIN_POINTS: usize = 1 << 10;
const MAX_POINTS: usize = 1 << 20;
/// The transform is this many times longer than the resampled range, the rest zero: the
/// frequencies between the resolvable ones are then close enough for a sine to read its amplitude
/// within 0.5 dB wherever it falls (SC-007).
const PADDING: usize = 4;

/// The amplitude spectrum of `series` over `window`.
///
/// The signal, straight between its samples, is resampled evenly to the next power of two at or
/// above the number of samples in the window, within 1 024 and 2^20 points. Values that are not
/// finite are passed over.
///
/// # Errors
///
/// [`SpectrumError::TooFewSamples`] when the window holds too few samples.
pub fn spectrum(
    series: &Series<'_>,
    window: Window,
    function: WindowFunction,
) -> Result<Spectrum, SpectrumError> {
    let (xs, ys) = (series.xs(), series.ys());
    let first = xs.partition_point(|&x| x < window.start());
    let end = xs.partition_point(|&x| x <= window.end()).max(first);
    let count = ys[first..end].iter().filter(|y| y.is_finite()).count();
    if count < MIN_SAMPLES {
        return Err(SpectrumError::TooFewSamples);
    }
    let points = count.next_power_of_two().clamp(MIN_POINTS, MAX_POINTS);
    let length = window.end() - window.start();
    let step = length / points as f64;
    // The finite samples from the last one before the window on.
    let from = (0..first)
        .rev()
        .find(|&i| ys[i].is_finite())
        .unwrap_or(first);
    let mut samples = (from..xs.len())
        .filter(|&i| ys[i].is_finite())
        .map(|i| (xs[i], ys[i]));
    let mut before = samples.next().ok_or(SpectrumError::TooFewSamples)?;
    let mut after = samples.next().unwrap_or(before);
    let mut data = vec![Complex64::new(0.0, 0.0); points * PADDING];
    let mut weight_sum = 0.0;
    for (k, slot) in data.iter_mut().take(points).enumerate() {
        let t = window.start() + k as f64 * step;
        while after.0 < t {
            before = after;
            match samples.next() {
                Some(next) => after = next,
                None => break,
            }
        }
        let value = if t <= before.0 {
            before.1
        } else if t >= after.0 {
            after.1
        } else {
            before.1 + (after.1 - before.1) * (t - before.0) / (after.0 - before.0)
        };
        let weight = match function {
            WindowFunction::Hann => 0.5 - 0.5 * (TAU * k as f64 / points as f64).cos(),
            WindowFunction::Rectangular => 1.0,
        };
        *slot = Complex64::new(value * weight, 0.0);
        weight_sum += weight;
    }
    fft(&mut data);
    // A real signal has all it has to tell in the first half.
    let half = data.len() / 2;
    let amplitudes = (0..=half)
        .map(|k| {
            // Every frequency but the two ends appears twice in the transform.
            let both = if k == 0 || k == half { 1.0 } else { 2.0 };
            both * data[k].abs() / weight_sum
        })
        .collect();
    let spacing = 1.0 / (PADDING as f64 * length);
    Ok(Spectrum {
        frequencies: (0..=half).map(|k| k as f64 * spacing).collect(),
        amplitudes,
        resolution: 1.0 / length,
        max_frequency: half as f64 * spacing,
        window: function,
    })
}

/// The discrete Fourier transform in place, by the radix-2 method. The length must be a power of
/// two.
fn fft(data: &mut [Complex64]) {
    let n = data.len();
    debug_assert!(n.is_power_of_two(), "radix 2 needs a power of two");
    if n < 2 {
        return;
    }
    let bits = n.trailing_zeros();
    for i in 0..n {
        let j = i.reverse_bits() >> (usize::BITS - bits);
        if j > i {
            data.swap(i, j);
        }
    }
    // The factors of the longest stage; shorter stages use every second, fourth and so on.
    let factors: Vec<Complex64> = (0..n / 2)
        .map(|k| {
            let angle = -TAU * k as f64 / n as f64;
            Complex64::new(angle.cos(), angle.sin())
        })
        .collect();
    let mut length = 2;
    while length <= n {
        let (half, stride) = (length / 2, n / length);
        for block in data.chunks_exact_mut(length) {
            let (low, high) = block.split_at_mut(half);
            for (k, (a, b)) in low.iter_mut().zip(high).enumerate() {
                let turned = *b * factors[k * stride];
                (*a, *b) = (*a + turned, *a - turned);
            }
        }
        length *= 2;
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn of(xs: &[f64], ys: &[f64], function: WindowFunction) -> Result<Spectrum, SpectrumError> {
        let series = Series::new(xs, ys).unwrap();
        let window = Window::new(xs[0], xs[xs.len() - 1], &series).unwrap();
        spectrum(&series, window, function)
    }

    /// The largest amplitude within `reach` of `frequency`, in decibels, and where it is.
    fn peak(s: &Spectrum, frequency: f64, reach: f64) -> (f64, f64) {
        s.frequencies
            .iter()
            .zip(&s.amplitudes)
            .filter(|(f, _)| (**f - frequency).abs() <= reach)
            .map(|(&f, &a)| (20.0 * a.log10(), f))
            .max_by(|a, b| a.0.total_cmp(&b.0))
            .expect("frequencies there")
    }

    const BOTH: [WindowFunction; 2] = [WindowFunction::Hann, WindowFunction::Rectangular];

    #[test]
    fn the_transform_matches_a_direct_one() {
        let input: Vec<Complex64> = (0..64)
            .map(|i| {
                let t = f64::from(i);
                Complex64::new((0.37 * t).sin() + 0.1 * t, (0.11 * t * t).cos())
            })
            .collect();
        let mut fast = input.clone();
        fft(&mut fast);
        for (k, value) in fast.iter().enumerate() {
            // The definition of the discrete Fourier transform.
            let direct = input
                .iter()
                .enumerate()
                .fold(Complex64::new(0.0, 0.0), |sum, (n, &x)| {
                    let angle = -TAU * (k * n) as f64 / 64.0;
                    sum + x * Complex64::new(angle.cos(), angle.sin())
                });
            assert!(
                (*value - direct).abs() < 1e-9,
                "bin {k}: {value:?} {direct:?}"
            );
        }
    }

    /// 1 V at 1 kHz and 0.1 V at 5 kHz, sampled at the given times.
    fn two_tones(xs: &[f64]) -> Vec<f64> {
        xs.iter()
            .map(|t| (TAU * 1000.0 * t).sin() + 0.1 * (TAU * 5000.0 * t).sin())
            .collect()
    }

    #[test]
    fn two_tones_read_their_amplitudes() {
        let xs: Vec<f64> = (0..=10_000).map(|i| f64::from(i) * 1e-6).collect();
        let ys = two_tones(&xs);
        for function in BOTH {
            let s = of(&xs, &ys, function).unwrap();
            for (frequency, decibels) in [(1000.0, 0.0), (5000.0, -20.0)] {
                let (value, at) = peak(&s, frequency, 300.0);
                assert!((value - decibels).abs() < 0.5, "{function:?}: {value} dB");
                assert!((at - frequency).abs() <= 25.0, "{function:?}: at {at}");
            }
            assert_eq!(s.window, function);
        }
    }

    #[test]
    fn a_frequency_between_two_bins_reads_its_amplitude() {
        // 1050 Hz over 10 ms lies half way between the resolvable 1000 and 1100 Hz.
        let xs: Vec<f64> = (0..=10_000).map(|i| f64::from(i) * 1e-6).collect();
        let ys: Vec<f64> = xs.iter().map(|t| 2.0 * (TAU * 1050.0 * t).sin()).collect();
        for function in BOTH {
            let (value, _) = peak(&of(&xs, &ys, function).unwrap(), 1050.0, 100.0);
            let expected = 20.0 * 2f64.log10();
            assert!((value - expected).abs() < 0.5, "{function:?}: {value} dB");
        }
    }

    #[test]
    fn uneven_sampling_gives_the_same_amplitudes() {
        // Steps between 0.2 and 1.8 µs, as a simulator takes them where the signal asks.
        let mut xs = vec![0.0];
        let mut state = 7u64;
        while *xs.last().unwrap() < 10e-3 {
            state = state
                .wrapping_mul(6_364_136_223_846_793_005)
                .wrapping_add(1);
            let jitter = (state >> 40) as f64 / (1u64 << 24) as f64;
            xs.push((xs.last().unwrap() + (0.2 + 1.6 * jitter) * 1e-6).min(10e-3));
        }
        let s = of(&xs, &two_tones(&xs), WindowFunction::Hann).unwrap();
        assert!((peak(&s, 1000.0, 300.0).0).abs() < 0.5);
        assert!((peak(&s, 5000.0, 300.0).0 + 20.0).abs() < 0.5);
    }

    #[test]
    fn a_constant_reads_at_zero_frequency() {
        let xs: Vec<f64> = (0..100).map(|i| f64::from(i) * 1e-3).collect();
        let s = of(&xs, &vec![3.0; 100], WindowFunction::Hann).unwrap();
        assert!((s.amplitudes[0] - 3.0).abs() < 1e-9, "{}", s.amplitudes[0]);
    }

    #[test]
    fn resolution_and_highest_frequency() {
        // 3 000 samples over 20 ms: the next power of two is 4 096.
        let xs: Vec<f64> = (0..=2999).map(|i| 20e-3 * f64::from(i) / 2999.0).collect();
        let s = of(&xs, &xs, WindowFunction::Rectangular).unwrap();
        assert!((s.resolution - 50.0).abs() < 1e-9);
        assert!((s.max_frequency - 4096.0 / (2.0 * 20e-3)).abs() < 1e-6);
        assert_eq!(s.frequencies.len(), s.amplitudes.len());
        assert_eq!(s.frequencies[0], 0.0);
        let last = s.frequencies[s.frequencies.len() - 1];
        assert!((last - s.max_frequency).abs() < 1e-6);
        // A few samples are still spread over at least 1 024 points.
        let few = of(&xs[..20], &xs[..20], WindowFunction::Hann).unwrap();
        assert!((few.max_frequency - 1024.0 / (2.0 * xs[19])).abs() < 1e-3);
    }

    #[test]
    fn too_few_samples_give_none() {
        let xs: Vec<f64> = (0..16).map(f64::from).collect();
        assert!(of(&xs, &xs, WindowFunction::Hann).is_ok());
        assert_eq!(
            of(&xs[..15], &xs[..15], WindowFunction::Hann),
            Err(SpectrumError::TooFewSamples)
        );
        let mut ys = xs.clone();
        ys[3] = f64::NAN;
        assert_eq!(
            of(&xs, &ys, WindowFunction::Hann),
            Err(SpectrumError::TooFewSamples),
            "values that are not finite do not count"
        );
    }
}
