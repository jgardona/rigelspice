//! Timing measurements of a transient signal (spec 003, FR-017 and FR-018), as defined in the
//! measurement contract of that feature.

use super::pieces::{Point, crossing, extremes, is_flat, pieces, points, skipped};
use super::{Series, Unavailable, Window};

/// Part of the span that the signal must move away from the middle level, on both sides, for a
/// crossing of it to count.
const HYSTERESIS: f64 = 0.05;
/// Two periods within this part of each other are the same, so that a phase between the signals
/// means something.
const SAME_PERIOD: f64 = 0.01;

/// The timing measurements of a signal over a window.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Timing {
    /// Mean time between successive rising crossings of the middle level.
    pub period: Result<f64, Unavailable>,
    /// Inverse of the period.
    pub frequency: Result<f64, Unavailable>,
    /// Share of time above the middle level over the whole periods, from 0 to 1.
    pub duty_cycle: Result<f64, Unavailable>,
    /// Time from 10 % to 90 % of the signal's span on the first complete rising edge.
    pub rise_time: Result<f64, Unavailable>,
    /// Time from 90 % to 10 % on the first complete falling edge.
    pub fall_time: Result<f64, Unavailable>,
    /// Number of samples left out because they are not finite.
    pub skipped: usize,
}

/// Measures the timing of `series` over `window`.
///
/// # Errors
///
/// [`Unavailable::NoData`] when the window holds no finite value.
pub fn timing(series: &Series<'_>, window: Window) -> Result<Timing, Unavailable> {
    let points = points(series, window);
    let (minimum, maximum) = extremes(points.clone()).ok_or(Unavailable::NoData)?;
    let skipped = skipped(series, window);
    let span = maximum - minimum;
    if is_flat(minimum, maximum) {
        let flat = Err(Unavailable::Flat);
        return Ok(Timing {
            period: flat,
            frequency: flat,
            duty_cycle: flat,
            rise_time: flat,
            fall_time: flat,
            skipped,
        });
    }
    let middle = (minimum + maximum) / 2.0;
    let rising = crossings(points.clone(), middle, HYSTERESIS * span);
    let whole_periods = match rising.as_slice() {
        [first, .., last] if last > first => Ok((*first, *last)),
        _ => Err(Unavailable::NoFullPeriod),
    };
    let period = mean_period(&rising);
    let duty_cycle =
        whole_periods.map(|(first, last)| share_above(points.clone(), middle, first, last));
    let rise_time = edge_time(points.clone(), minimum + 0.1 * span, minimum + 0.9 * span);
    // A falling edge is a rising edge of the signal turned upside down.
    let fall_time = edge_time(
        points.map(|(x, y)| (x, -y)),
        -maximum + 0.1 * span,
        -maximum + 0.9 * span,
    );
    Ok(Timing {
        period,
        frequency: period.map(|p| 1.0 / p),
        duty_cycle,
        rise_time,
        fall_time,
        skipped,
    })
}

/// The mean time between successive crossings.
fn mean_period(crossings: &[f64]) -> Result<f64, Unavailable> {
    match crossings {
        [first, .., last] if last > first => Ok((last - first) / (crossings.len() - 1) as f64),
        _ => Err(Unavailable::NoFullPeriod),
    }
}

/// The times of the rising crossings of the middle level in `window`; none for a flat signal.
pub fn rising_crossings(series: &Series<'_>, window: Window) -> Vec<f64> {
    let points = points(series, window);
    match extremes(points.clone()) {
        Some((low, high)) if !is_flat(low, high) => {
            crossings(points, (low + high) / 2.0, HYSTERESIS * (high - low))
        }
        _ => Vec::new(),
    }
}

/// Times at which the signal rises through `level`, counting each rise once: it must come from
/// `level - margin` or lower and go on to `level + margin` or higher. The time is that of the
/// first upward crossing on the way.
fn crossings(points: impl Iterator<Item = Point>, level: f64, margin: f64) -> Vec<f64> {
    let mut out = Vec::new();
    let mut previous: Option<Point> = None;
    let mut armed = false;
    let mut candidate = None;
    for point in points {
        if !point.1.is_finite() {
            // Nothing is known across a break in the line.
            (previous, armed, candidate) = (None, false, None);
            continue;
        }
        if let Some(before) = previous
            && armed
            && candidate.is_none()
            && before.1 < level
            && point.1 >= level
        {
            candidate = Some(crossing(before, point, level));
        }
        if point.1 >= level + margin
            && let Some(time) = candidate.take()
        {
            out.push(time);
            armed = false;
        }
        if point.1 <= level - margin {
            armed = true;
            candidate = None;
        }
        previous = Some(point);
    }
    out
}

/// The share of the time from `start` to `end` that the signal spends above `level`.
fn share_above(
    points: impl Iterator<Item = Point> + Clone,
    level: f64,
    start: f64,
    end: f64,
) -> f64 {
    let (mut above, mut covered) = (0.0, 0.0);
    for (a, b) in pieces(points) {
        let (from, to) = (a.0.max(start), b.0.min(end));
        if to <= from {
            continue;
        }
        let at = |x: f64| a.1 + (b.1 - a.1) * (x - a.0) / (b.0 - a.0);
        let (y0, y1) = (at(from), at(to));
        let (low, high) = (y0.min(y1), y0.max(y1));
        let part = if low >= level {
            1.0
        } else if high <= level {
            0.0
        } else {
            (high - level) / (high - low)
        };
        above += part * (to - from);
        covered += to - from;
    }
    above / covered
}

/// The time of the first complete edge from `low` (or below) up to `high`, from the last time the
/// signal left `low`.
fn edge_time(points: impl Iterator<Item = Point>, low: f64, high: f64) -> Result<f64, Unavailable> {
    let mut previous: Option<Point> = None;
    let mut start = None;
    for point in points {
        if !point.1.is_finite() {
            (previous, start) = (None, None);
            continue;
        }
        if let Some(before) = previous {
            if before.1 <= low {
                start = Some(if point.1 > low {
                    crossing(before, point, low)
                } else {
                    point.0
                });
            }
            if before.1 < high
                && point.1 >= high
                && let Some(start) = start
            {
                return Ok(crossing(before, point, high) - start);
            }
        }
        previous = Some(point);
    }
    Err(Unavailable::NoEdge)
}

/// The delay and phase of one signal against another.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Pair {
    /// Time from the first rising crossing of the first signal to the nearest rising crossing of
    /// the second; positive when the second is later.
    pub delay: f64,
    /// The delay as a part of the period, in degrees within (−180, 180]; negative when the
    /// second signal lags.
    pub phase: Result<f64, Unavailable>,
    /// Number of samples of both signals left out because they are not finite.
    pub skipped: usize,
}

/// Compares the rising crossings of `second` with those of `first` over `window`.
///
/// # Errors
///
/// [`Unavailable::NoEdge`] when either signal has no rising crossing in the window.
pub fn delay_phase(
    first: &Series<'_>,
    second: &Series<'_>,
    window: Window,
) -> Result<Pair, Unavailable> {
    let a = rising_crossings(first, window);
    let b = rising_crossings(second, window);
    let &start = a.first().ok_or(Unavailable::NoEdge)?;
    let nearest = b
        .iter()
        .copied()
        .min_by(|x, y| (x - start).abs().total_cmp(&(y - start).abs()))
        .ok_or(Unavailable::NoEdge)?;
    let delay = nearest - start;
    let phase = mean_period(&a).and_then(|period| {
        let other = mean_period(&b)?;
        if (period - other).abs() > SAME_PERIOD * period {
            return Err(Unavailable::PeriodsDiffer);
        }
        // Into (−180°, 180°].
        let degrees = (-360.0 * delay / period) % 360.0;
        Ok(if degrees > 180.0 {
            degrees - 360.0
        } else if degrees <= -180.0 {
            degrees + 360.0
        } else {
            degrees
        })
    });
    Ok(Pair {
        delay,
        phase,
        skipped: skipped(first, window) + skipped(second, window),
    })
}

#[cfg(test)]
mod tests {
    use std::f64::consts::TAU;

    use super::*;

    fn measure(xs: &[f64], ys: &[f64]) -> Timing {
        let series = Series::new(xs, ys).expect("ascending");
        let window = Window::new(xs[0], xs[xs.len() - 1], &series).unwrap();
        timing(&series, window).unwrap()
    }

    /// Within 1 % (SC-004).
    fn close(value: Result<f64, Unavailable>, expected: f64) {
        let value = value.unwrap_or_else(|e| panic!("{e}, expected {expected}"));
        assert!(
            (value - expected).abs() <= 0.01 * expected.abs(),
            "{value} != {expected}"
        );
    }

    /// `n` + 1 samples of `f` from 0 to `end`.
    fn sampled(n: u32, end: f64, f: impl Fn(f64) -> f64) -> (Vec<f64>, Vec<f64>) {
        let xs: Vec<f64> = (0..=n).map(|i| end * f64::from(i) / f64::from(n)).collect();
        let ys = xs.iter().map(|&x| f(x)).collect();
        (xs, ys)
    }

    #[test]
    fn a_sine_over_ten_periods() {
        let (xs, ys) = sampled(2000, 10e-3, |t| (TAU * 1000.0 * t).sin());
        let t = measure(&xs, &ys);
        close(t.period, 1e-3);
        close(t.frequency, 1000.0);
        close(t.duty_cycle, 0.5);
        // Analytical: from -0.8 to 0.8 of a unit sine takes 2·asin(0.8)/ω.
        let rise = 2.0 * 0.8f64.asin() / (TAU * 1000.0);
        close(t.rise_time, rise);
        close(t.fall_time, rise);
        let series = Series::new(&xs, &ys).unwrap();
        let window = Window::new(0.0, 10e-3, &series).unwrap();
        let crossings = rising_crossings(&series, window);
        // The signal starts on the middle level, so the first crossing counted is the next one.
        assert_eq!(crossings.len(), 9, "{crossings:?}");
        assert!((crossings[0] - 1e-3).abs() < 1e-5);
    }

    #[test]
    fn a_pulse_train_with_a_quarter_duty_cycle() {
        // Ideal edges: high for the first quarter of every millisecond.
        let mut xs = Vec::new();
        let mut ys = Vec::new();
        for k in 0..5 {
            let t = f64::from(k) * 1e-3;
            xs.extend([t, t, t + 0.25e-3, t + 0.25e-3]);
            ys.extend([0.0, 1.0, 1.0, 0.0]);
        }
        let t = measure(&xs, &ys);
        close(t.period, 1e-3);
        close(t.duty_cycle, 0.25);
    }

    #[test]
    fn noise_on_an_edge_does_not_add_periods() {
        // A triangle of period 1 with ripple of 3 % of its span, which crosses the middle level
        // several times on every edge.
        let (xs, ys) = sampled(5000, 5.0, |t| {
            let triangle = 1.0 - 2.0 * ((t.fract()) - 0.5).abs();
            triangle + 0.015 * (TAU * 97.0 * t).sin()
        });
        let t = measure(&xs, &ys);
        close(t.period, 1.0);
        let series = Series::new(&xs, &ys).unwrap();
        let window = Window::new(0.0, 5.0, &series).unwrap();
        assert_eq!(rising_crossings(&series, window).len(), 5);
    }

    #[test]
    fn less_than_one_period_has_no_period() {
        let (xs, ys) = sampled(200, 0.8e-3, |t| (TAU * 1000.0 * t).sin());
        let t = measure(&xs, &ys);
        for value in [t.period, t.frequency, t.duty_cycle] {
            assert_eq!(value, Err(Unavailable::NoFullPeriod));
        }
    }

    #[test]
    fn a_flat_signal_is_flat() {
        let t = measure(&[0.0, 1.0, 2.0], &[3.0, 3.0, 3.0]);
        for value in [
            t.period,
            t.frequency,
            t.duty_cycle,
            t.rise_time,
            t.fall_time,
        ] {
            assert_eq!(value, Err(Unavailable::Flat));
        }
    }

    #[test]
    fn rise_and_fall_of_an_rc_step() {
        // Analytical: τ·ln 9 over a window of at least ten time constants.
        let tau = 100e-6;
        let (xs, ys) = sampled(4000, 20.0 * tau, |t| 1.0 - (-t / tau).exp());
        let t = measure(&xs, &ys);
        close(t.rise_time, tau * 9f64.ln());
        assert_eq!(t.fall_time, Err(Unavailable::NoEdge));
        let (xs, ys) = sampled(4000, 20.0 * tau, |t| (-t / tau).exp());
        let t = measure(&xs, &ys);
        close(t.fall_time, tau * 9f64.ln());
        assert_eq!(t.rise_time, Err(Unavailable::NoEdge));
    }

    #[test]
    fn the_first_complete_edge_is_measured() {
        // Up part of the way and back, then a full edge from 2 to 4.
        let t = measure(&[0.0, 1.0, 2.0, 4.0], &[0.0, 0.5, 0.0, 1.0]);
        close(t.rise_time, 1.6);
    }

    /// A sine of 1 kHz shifted by `shift` periods (positive is later), compared with an
    /// unshifted one over ten periods.
    fn compared(shift: f64) -> Pair {
        let (xs, first) = sampled(2000, 10e-3, |t| (TAU * 1000.0 * t).sin());
        let (_, second) = sampled(2000, 10e-3, |t| (TAU * (1000.0 * t - shift)).sin());
        let a = Series::new(&xs, &first).unwrap();
        let b = Series::new(&xs, &second).unwrap();
        delay_phase(&a, &b, Window::new(0.0, 10e-3, &a).unwrap()).unwrap()
    }

    #[test]
    fn a_lagging_signal_has_a_positive_delay_and_a_negative_phase() {
        let p = compared(0.25);
        assert!((p.delay - 0.25e-3).abs() < 2.5e-6, "{}", p.delay);
        close(p.phase, -90.0);
    }

    #[test]
    fn a_leading_signal_has_a_negative_delay_and_a_positive_phase() {
        let p = compared(-0.125);
        assert!((p.delay + 0.125e-3).abs() < 2.5e-6, "{}", p.delay);
        close(p.phase, 45.0);
    }

    #[test]
    fn the_phase_stays_within_half_a_turn() {
        // Three quarters of a period late is a quarter early.
        close(compared(0.75).phase, 90.0);
        let half = compared(0.5).phase.unwrap();
        assert!(half > -180.0 && half <= 180.0 && (half.abs() - 180.0).abs() < 1.0);
    }

    #[test]
    fn different_periods_give_a_delay_but_no_phase() {
        let (xs, first) = sampled(2000, 10e-3, |t| (TAU * 1000.0 * t).sin());
        let (_, second) = sampled(2000, 10e-3, |t| (TAU * 1100.0 * t).sin());
        let a = Series::new(&xs, &first).unwrap();
        let b = Series::new(&xs, &second).unwrap();
        let p = delay_phase(&a, &b, Window::new(0.0, 10e-3, &a).unwrap()).unwrap();
        assert!(p.delay.is_finite());
        assert_eq!(p.phase, Err(Unavailable::PeriodsDiffer));
        // A signal without a crossing has neither.
        let flat = vec![0.0; xs.len()];
        let none = Series::new(&xs, &flat).unwrap();
        let window = Window::new(0.0, 10e-3, &a).unwrap();
        assert_eq!(delay_phase(&a, &none, window), Err(Unavailable::NoEdge));
        // One crossing each gives the delay alone.
        let window = Window::new(0.0, 1.5e-3, &a).unwrap();
        let (_, late) = sampled(2000, 10e-3, |t| (TAU * (1000.0 * t - 0.25)).sin());
        let late = Series::new(&xs, &late).unwrap();
        let p = delay_phase(&a, &late, window).unwrap();
        assert_eq!(p.phase, Err(Unavailable::NoFullPeriod));
    }
}
