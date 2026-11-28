//! Plot measurements: interpolation, cursor readouts, deltas, AC conversions and decimation
//! (FR-038 to FR-040, research R9).

use std::ops::Range;

use crate::signal::unit::Unit;
use crate::sim::Complex64;

mod amplitude;
mod decimate;
mod features;
mod kind;
mod pieces;
mod response;
mod step;
mod timing;

pub use amplitude::{Amplitude, amplitude};
pub use decimate::decimate;
pub use features::{Feature, find};
pub use kind::{Kind, evaluate, evaluate_pair};
pub use response::{Response, response};
pub use step::{Step, step};
pub use timing::{Pair, Timing, delay_phase, rising_crossings, timing};

/// Axis scale of the plot's X axis.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum AxisScale {
    /// Plot coordinate equals the value.
    #[default]
    Linear,
    /// Plot coordinate is log10 of the value (AC frequency axes).
    Log10,
}

impl AxisScale {
    /// Converts a plot coordinate to the real value.
    pub fn to_real(self, plot: f64) -> f64 {
        match self {
            AxisScale::Linear => plot,
            AxisScale::Log10 => 10f64.powf(plot),
        }
    }

    /// Converts a real value to a plot coordinate (`None` for non-positive values on a log axis).
    pub fn to_plot(self, real: f64) -> Option<f64> {
        match self {
            AxisScale::Linear => Some(real),
            AxisScale::Log10 => (real > 0.0).then(|| real.log10()),
        }
    }
}

/// The direction in which the X values of a result run (spec 003, research R3).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum XOrder {
    /// Never decreasing.
    #[default]
    Ascending,
    /// Never increasing, and not constant: a sweep from high to low.
    Descending,
    /// Both directions occur, as in a DC sweep over two sources.
    Unordered,
}

impl XOrder {
    /// Classifies `xs`. Equal neighboring values do not make data unordered.
    pub fn of(xs: &[f64]) -> Self {
        if xs.windows(2).all(|w| w[0] <= w[1]) {
            XOrder::Ascending
        } else if xs.windows(2).all(|w| w[0] >= w[1]) {
            XOrder::Descending
        } else {
            XOrder::Unordered
        }
    }
}

/// Splits `xs` into the longest stretches that run in one direction, in order and together
/// covering every index. Each of them is [`XOrder::Ascending`] or [`XOrder::Descending`]. A step
/// against the direction of a stretch, such as the jump back at the start of the next sweep,
/// begins a new one.
pub fn monotonic_runs(xs: &[f64]) -> Vec<Range<usize>> {
    let mut runs = Vec::new();
    let mut start = 0;
    // -1, 0 (not known yet) or 1.
    let mut direction = 0;
    for i in 1..xs.len() {
        let step = if xs[i] > xs[i - 1] {
            1
        } else if xs[i] < xs[i - 1] {
            -1
        } else {
            0
        };
        if direction == 0 {
            direction = step;
        } else if step != 0 && step != direction {
            runs.push(start..i);
            start = i;
            direction = 0;
        }
    }
    if !xs.is_empty() {
        runs.push(start..xs.len());
    }
    runs
}

/// Samples of one signal with ascending X: the only input of measurements, so that they cannot be
/// given data they would misread.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Series<'a> {
    xs: &'a [f64],
    ys: &'a [f64],
}

impl<'a> Series<'a> {
    /// Creates a series, or `None` unless both slices have the same length and `xs` ascends.
    pub fn new(xs: &'a [f64], ys: &'a [f64]) -> Option<Self> {
        (xs.len() == ys.len() && XOrder::of(xs) == XOrder::Ascending).then_some(Self { xs, ys })
    }

    /// The X values.
    pub fn xs(&self) -> &'a [f64] {
        self.xs
    }

    /// The Y values.
    pub fn ys(&self) -> &'a [f64] {
        self.ys
    }
}

/// Why a value cannot be given (spec 003, FR-022).
#[derive(Clone, Copy, Debug, PartialEq, Eq, thiserror::Error)]
pub enum Unavailable {
    /// The window lies outside the data, or there is none.
    #[error("no data")]
    NoData,
    /// The window has no width.
    #[error("not available: the window is empty")]
    EmptyWindow,
    /// Less than one period in the window.
    #[error("not available: no full period")]
    NoFullPeriod,
    /// No complete rising or falling edge in the window.
    #[error("not available: no complete edge")]
    NoEdge,
    /// The signal does not change.
    #[error("not available: the signal is flat")]
    Flat,
    /// The signal ends where it started.
    #[error("not available: no step")]
    NoStep,
    /// The signal has not settled by the end of the window.
    #[error("not available: not settled")]
    NotSettled,
    /// Two compared signals have different periods.
    #[error("not available: the periods differ")]
    PeriodsDiffer,
    /// The gain does not fall far enough in the window.
    #[error("not available: no cutoff in the window")]
    NoCutoff,
    /// The X values do not run in one direction.
    #[error("not available: X is not in one direction")]
    UnorderedX,
    /// The measurement does not apply to this kind of result.
    #[error("not available: not for this analysis")]
    NotForAnalysis,
}

/// A range of X values with `start < end`, inside the data of a series.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Window {
    start: f64,
    end: f64,
}

impl Window {
    /// Builds the window between `a` and `b`, in either order, clipped to the data of `series`.
    ///
    /// # Errors
    ///
    /// [`Unavailable::EmptyWindow`] when no width remains, and [`Unavailable::NoData`] when the
    /// window lies wholly outside the data, the series is empty, or a bound is not a number.
    pub fn new(a: f64, b: f64, series: &Series<'_>) -> Result<Self, Unavailable> {
        let (Some(&first), Some(&last)) = (series.xs.first(), series.xs.last()) else {
            return Err(Unavailable::NoData);
        };
        if a.is_nan() || b.is_nan() {
            return Err(Unavailable::NoData);
        }
        let (low, high) = (a.min(b), a.max(b));
        if low == high {
            return Err(Unavailable::EmptyWindow);
        }
        if high < first || low > last {
            return Err(Unavailable::NoData);
        }
        let (start, end) = (low.max(first), high.min(last));
        if start < end {
            Ok(Self { start, end })
        } else {
            Err(Unavailable::EmptyWindow)
        }
    }

    /// First X value.
    pub fn start(&self) -> f64 {
        self.start
    }

    /// Last X value, greater than [`Window::start`].
    pub fn end(&self) -> f64 {
        self.end
    }
}

/// A measured value.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Measured {
    /// The value, in the unit.
    pub value: f64,
    /// Its unit.
    pub unit: Unit,
}

/// The outcome of one measurement.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Reading {
    /// The value, or why there is none.
    pub result: Result<Measured, Unavailable>,
    /// Number of samples left out because they are not finite.
    pub skipped: usize,
}

/// Linearly interpolates `ys` at `x`. `xs` must be monotonic (ascending or descending).
/// Returns `None` outside the data range or for empty data ("no data", FR-040).
pub fn interpolate(xs: &[f64], ys: &[f64], x: f64) -> Option<f64> {
    let n = xs.len().min(ys.len());
    if n == 0 || !x.is_finite() {
        return None;
    }
    let (lo, hi) = (xs[0].min(xs[n - 1]), xs[0].max(xs[n - 1]));
    if x < lo || x > hi {
        return None;
    }
    if n == 1 {
        return Some(ys[0]);
    }
    let ascending = xs[n - 1] >= xs[0];
    let i = if ascending {
        xs[..n].partition_point(|&v| v < x)
    } else {
        xs[..n].partition_point(|&v| v > x)
    };
    if i == 0 {
        return Some(ys[0]);
    }
    if i >= n {
        return Some(ys[n - 1]);
    }
    let (x0, x1, y0, y1) = (xs[i - 1], xs[i], ys[i - 1], ys[i]);
    if x1 == x0 {
        return Some(y1);
    }
    Some(y0 + (y1 - y0) * (x - x0) / (x1 - x0))
}

/// Differences between cursors.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Deltas {
    /// X2 − X1 (real values).
    pub delta_x: Option<f64>,
    /// 1 / ΔX (`None` when ΔX is zero).
    pub inv_delta_x: Option<f64>,
    /// Y2 − Y1.
    pub delta_y: Option<f64>,
}

/// Computes cursor deltas from real X values and Y values.
pub fn deltas(x1: Option<f64>, x2: Option<f64>, y1: Option<f64>, y2: Option<f64>) -> Deltas {
    let delta_x = x1.zip(x2).map(|(a, b)| b - a);
    Deltas {
        delta_x,
        inv_delta_x: delta_x.filter(|d| *d != 0.0).map(|d| 1.0 / d),
        delta_y: y1.zip(y2).map(|(a, b)| b - a),
    }
}

/// Readout of one X cursor.
#[derive(Clone, Debug, PartialEq)]
pub struct CursorReadout {
    /// Real X value of the cursor.
    pub x: f64,
    /// Each signal's interpolated value, `None` outside its data.
    pub values: Vec<(String, Option<f64>)>,
}

/// Magnitude in decibels: 20·log10|v|.
pub fn to_db(v: Complex64) -> f64 {
    20.0 * v.abs().log10()
}

/// Phase in degrees.
pub fn to_phase_deg(v: Complex64) -> f64 {
    v.arg().to_degrees()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn x_order() {
        assert_eq!(XOrder::of(&[]), XOrder::Ascending);
        assert_eq!(XOrder::of(&[1.0]), XOrder::Ascending);
        assert_eq!(XOrder::of(&[0.0, 1.0, 1.0, 2.0]), XOrder::Ascending);
        assert_eq!(XOrder::of(&[2.0, 2.0]), XOrder::Ascending);
        assert_eq!(XOrder::of(&[2.0, 1.0, 1.0, 0.0]), XOrder::Descending);
        assert_eq!(XOrder::of(&[0.0, 1.0, 0.0]), XOrder::Unordered);
    }

    #[test]
    fn runs_of_nested_sweeps() {
        assert!(monotonic_runs(&[]).is_empty());
        assert_eq!(monotonic_runs(&[1.0]), std::slice::from_ref(&(0..1)));
        assert_eq!(
            monotonic_runs(&[0.0, 1.0, 2.0]),
            std::slice::from_ref(&(0..3))
        );
        assert_eq!(
            monotonic_runs(&[2.0, 1.0, 0.0]),
            std::slice::from_ref(&(0..3))
        );
        // Two upward sweeps, then two downward ones: the jump back starts the next run.
        assert_eq!(
            monotonic_runs(&[0.0, 1.0, 2.0, 0.0, 1.0, 2.0]),
            [0..3, 3..6]
        );
        assert_eq!(
            monotonic_runs(&[2.0, 1.0, 0.0, 2.0, 1.0, 0.0]),
            [0..3, 3..6]
        );
        // Repeated values belong to the run around them.
        assert_eq!(monotonic_runs(&[1.0, 1.0, 2.0, 2.0, 1.0]), [0..4, 4..5]);
    }

    #[test]
    fn series_need_equal_lengths_and_ascending_x() {
        let ys = [1.0, 2.0];
        assert!(Series::new(&[0.0, 1.0], &ys).is_some());
        assert!(Series::new(&[1.0, 1.0], &ys).is_some());
        assert!(Series::new(&[1.0, 0.0], &ys).is_none());
        assert!(Series::new(&[0.0], &ys).is_none());
    }

    #[test]
    fn windows_are_ordered_and_clipped() {
        let (xs, ys) = ([0.0, 1.0, 2.0], [0.0, 1.0, 2.0]);
        let s = Series::new(&xs, &ys).unwrap();
        let w = Window::new(1.5, 0.5, &s).unwrap();
        assert_eq!((w.start(), w.end()), (0.5, 1.5));
        let w = Window::new(-5.0, 5.0, &s).unwrap();
        assert_eq!((w.start(), w.end()), (0.0, 2.0));
        assert_eq!(Window::new(1.0, 1.0, &s), Err(Unavailable::EmptyWindow));
        assert_eq!(Window::new(2.0, 3.0, &s), Err(Unavailable::EmptyWindow));
        assert_eq!(Window::new(3.0, 4.0, &s), Err(Unavailable::NoData));
        assert_eq!(Window::new(-2.0, -1.0, &s), Err(Unavailable::NoData));
        assert_eq!(Window::new(f64::NAN, 1.0, &s), Err(Unavailable::NoData));
        let empty = Series::new(&[], &[]).unwrap();
        assert_eq!(Window::new(0.0, 1.0, &empty), Err(Unavailable::NoData));
    }

    #[test]
    fn unavailable_reasons_read_as_text() {
        assert_eq!(Unavailable::NoData.to_string(), "no data");
        assert_eq!(
            Unavailable::UnorderedX.to_string(),
            "not available: X is not in one direction"
        );
    }

    #[test]
    fn interpolation() {
        let xs = [0.0, 1.0, 2.0];
        let ys = [0.0, 10.0, 0.0];
        assert_eq!(interpolate(&xs, &ys, 0.0), Some(0.0));
        assert_eq!(interpolate(&xs, &ys, 0.5), Some(5.0));
        assert_eq!(interpolate(&xs, &ys, 1.0), Some(10.0));
        assert_eq!(interpolate(&xs, &ys, 2.0), Some(0.0));
        assert_eq!(interpolate(&xs, &ys, 2.5), None);
        assert_eq!(interpolate(&xs, &ys, -0.1), None);
        assert_eq!(interpolate(&[], &[], 0.0), None);
        // Descending scale (a DC sweep from high to low).
        assert_eq!(
            interpolate(&[2.0, 1.0, 0.0], &[4.0, 2.0, 0.0], 1.5),
            Some(3.0)
        );
    }

    #[test]
    fn cursor_deltas() {
        let d = deltas(Some(1e-3), Some(3e-3), Some(0.1), Some(0.9));
        assert!((d.delta_x.unwrap() - 2e-3).abs() < 1e-15);
        assert!((d.inv_delta_x.unwrap() - 500.0).abs() < 1e-9);
        assert!((d.delta_y.unwrap() - 0.8).abs() < 1e-12);
        let zero = deltas(Some(1.0), Some(1.0), None, Some(1.0));
        assert_eq!(zero.delta_x, Some(0.0));
        assert_eq!(zero.inv_delta_x, None);
        assert_eq!(zero.delta_y, None);
    }

    #[test]
    fn log_axis_deltas_use_real_frequencies() {
        let scale = AxisScale::Log10;
        let x1 = scale.to_real(scale.to_plot(100.0).unwrap());
        let x2 = scale.to_real(scale.to_plot(1000.0).unwrap());
        let d = deltas(Some(x1), Some(x2), None, None);
        assert!((d.delta_x.unwrap() - 900.0).abs() < 1e-9);
        assert!((d.inv_delta_x.unwrap() - 1.0 / 900.0).abs() < 1e-15);
        assert_eq!(scale.to_plot(0.0), None);
    }

    #[test]
    fn complex_conversions() {
        let v = Complex64::new(0.0, 1.0);
        assert!((to_db(v) - 0.0).abs() < 1e-12);
        assert!((to_phase_deg(v) - 90.0).abs() < 1e-12);
        assert!((to_db(Complex64::new(0.1, 0.0)) + 20.0).abs() < 1e-12);
    }
}
