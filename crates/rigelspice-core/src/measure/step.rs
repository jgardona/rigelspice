//! Step response measurements of a transient signal (spec 003, FR-019), as defined in the
//! measurement contract of that feature.

use super::pieces::{Point, crossing, extremes, is_flat, points, skipped};
use super::{Series, Unavailable, Window};

/// Half width of the settling band, as a part of the step.
const BAND: f64 = 0.02;
/// The signal must stay in the band for at least this last part of the window to count as
/// settled: it always ends inside it, because the final value is the value at the end.
const SETTLED_PART: f64 = 0.1;

/// The step response measurements of a signal over a window.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Step {
    /// How far the signal goes beyond its final value, as a share of the step (1 is the whole
    /// step).
    pub overshoot: f64,
    /// Time from the start of the window until the signal stays within 2 % of the step around its
    /// final value.
    pub settling_time: Result<f64, Unavailable>,
    /// Number of samples left out because they are not finite.
    pub skipped: usize,
}

/// Measures the step from the value at the start of `window` to the value at its end.
///
/// # Errors
///
/// [`Unavailable::NoData`] without finite values at both ends, and [`Unavailable::NoStep`] when
/// the signal ends where it started.
pub fn step(series: &Series<'_>, window: Window) -> Result<Step, Unavailable> {
    let points = points(series, window);
    let (minimum, maximum) = extremes(points.clone()).ok_or(Unavailable::NoData)?;
    let value = |point: Option<Point>| {
        point
            .map(|p| p.1)
            .filter(|y| y.is_finite())
            .ok_or(Unavailable::NoData)
    };
    let initial = value(points.clone().next())?;
    let last = value(points.clone().last())?;
    let step = last - initial;
    // A difference that is rounding in a signal of this size is no step.
    if is_flat(minimum, maximum) || is_flat(minimum, minimum + step.abs()) {
        return Err(Unavailable::NoStep);
    }
    let beyond = if step > 0.0 { maximum } else { minimum };
    let overshoot = ((beyond - last) / step).max(0.0);
    let entry = last_entry(points, last, BAND * step.abs()).unwrap_or(window.start());
    let length = window.end() - window.start();
    let settling_time = if entry > window.end() - SETTLED_PART * length {
        Err(Unavailable::NotSettled)
    } else {
        Ok(entry - window.start())
    };
    Ok(Step {
        overshoot,
        settling_time,
        skipped: skipped(series, window),
    })
}

/// The last time at which the signal comes within `half_width` of `target` from outside.
fn last_entry(points: impl Iterator<Item = Point>, target: f64, half_width: f64) -> Option<f64> {
    let mut previous: Option<Point> = None;
    let mut outside = false;
    let mut entry = None;
    for point in points {
        if !point.1.is_finite() {
            previous = None;
            continue;
        }
        let now_outside = (point.1 - target).abs() > half_width;
        if outside && !now_outside {
            entry = Some(match previous {
                Some(before) => {
                    let edge = target + half_width.copysign(before.1 - target);
                    crossing(before, point, edge)
                }
                None => point.0,
            });
        }
        outside = now_outside;
        previous = Some(point);
    }
    entry
}

#[cfg(test)]
mod tests {
    use std::f64::consts::{PI, TAU};

    use super::*;

    /// Unit step response of a series RLC circuit with natural frequency 10 000 rad/s and
    /// damping 0.1 (20 Ω, 10 mH, 1 µF): analytical.
    fn rlc(t: f64) -> f64 {
        let (natural, damping) = (1e4, 0.1_f64);
        let root = (1.0 - damping * damping).sqrt();
        let angle = natural * root * t;
        1.0 - (-damping * natural * t).exp() * (angle.cos() + damping / root * angle.sin())
    }

    /// Analytical overshoot exp(−πζ/√(1 − ζ²)).
    fn rlc_overshoot() -> f64 {
        (-PI * 0.1 / (1.0 - 0.01_f64).sqrt()).exp()
    }

    /// The 2 % settling time of the analytical response up to `end`, searched on a grid of 5 ns.
    fn rlc_settling(end: f64) -> f64 {
        let last = rlc(end);
        let n = 2_000_000;
        (0..=n)
            .rev()
            .map(|i| end * f64::from(i) / f64::from(n))
            .find(|&t| (rlc(t) - last).abs() > 0.02 * last.abs())
            .expect("the response starts outside the band")
    }

    fn measure(end: f64, samples: u32, f: impl Fn(f64) -> f64) -> Result<Step, Unavailable> {
        let xs: Vec<f64> = (0..=samples)
            .map(|i| end * f64::from(i) / f64::from(samples))
            .collect();
        let ys: Vec<f64> = xs.iter().map(|&x| f(x)).collect();
        let series = Series::new(&xs, &ys).unwrap();
        step(&series, Window::new(0.0, end, &series).unwrap())
    }

    /// Within 1 % (SC-004).
    fn close(value: f64, expected: f64) {
        assert!(
            (value - expected).abs() <= 0.01 * expected.abs(),
            "{value} != {expected}"
        );
    }

    #[test]
    fn an_underdamped_step() {
        let s = measure(10e-3, 5000, rlc).unwrap();
        close(s.overshoot, rlc_overshoot());
        close(s.settling_time.unwrap(), rlc_settling(10e-3));
    }

    #[test]
    fn a_falling_step_measures_the_same() {
        let s = measure(10e-3, 5000, |t| 3.0 - 2.0 * rlc(t)).unwrap();
        close(s.overshoot, rlc_overshoot());
        close(s.settling_time.unwrap(), rlc_settling(10e-3));
    }

    #[test]
    fn without_overshoot_it_reads_zero() {
        // Analytical: an RC step settles within 2 % after τ·ln 50.
        let tau = 100e-6;
        let s = measure(15.0 * tau, 3000, |t| 1.0 - (-t / tau).exp()).unwrap();
        assert_eq!(s.overshoot, 0.0);
        close(s.settling_time.unwrap(), tau * 50f64.ln());
    }

    #[test]
    fn a_signal_that_ends_where_it_started_has_no_step() {
        let s = measure(2e-3, 400, |t| (TAU * 1000.0 * t).sin());
        assert_eq!(s, Err(Unavailable::NoStep));
        assert_eq!(measure(1.0, 4, |_| 3.0), Err(Unavailable::NoStep));
    }

    #[test]
    fn a_signal_still_moving_at_the_end_has_not_settled() {
        // The ringing is still large after 0.9 ms.
        let s = measure(0.9e-3, 900, rlc).unwrap();
        assert_eq!(s.settling_time, Err(Unavailable::NotSettled));
        assert!(s.overshoot > 0.0);
    }
}
