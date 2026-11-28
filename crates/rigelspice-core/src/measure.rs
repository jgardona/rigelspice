//! Plot measurements: interpolation, cursor readouts, deltas, AC conversions and decimation
//! (FR-038 to FR-040, research R9).

use crate::sim::Complex64;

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

/// Reduces a trace to at most two points per column over `x_range`, keeping each column's
/// minimum and maximum (in x order), so that drawing cost depends on the plot width rather than
/// the number of samples (SC-006). Points just outside the range are kept so lines reach the
/// edges. When the data is already small enough, the points in range are returned unchanged.
pub fn decimate_min_max(
    xs: &[f64],
    ys: &[f64],
    x_range: (f64, f64),
    columns: usize,
) -> Vec<[f64; 2]> {
    let n = xs.len().min(ys.len());
    let (lo, hi) = (x_range.0.min(x_range.1), x_range.0.max(x_range.1));
    let columns = columns.max(1);
    let start = xs[..n].partition_point(|&v| v < lo).saturating_sub(1);
    let end = (xs[..n].partition_point(|&v| v <= hi) + 1).min(n);
    if start >= end {
        return Vec::new();
    }
    if end - start <= 2 * columns {
        return (start..end).map(|i| [xs[i], ys[i]]).collect();
    }
    let width = (hi - lo) / columns as f64;
    let mut out = Vec::with_capacity(2 * columns + 2);
    let mut i = start;
    while i < end {
        let column = if width > 0.0 {
            ((xs[i] - lo) / width).floor()
        } else {
            0.0
        };
        let mut min_i = i;
        let mut max_i = i;
        let mut j = i;
        while j < end {
            let c = if width > 0.0 {
                ((xs[j] - lo) / width).floor()
            } else {
                0.0
            };
            if c != column {
                break;
            }
            if ys[j] < ys[min_i] {
                min_i = j;
            }
            if ys[j] > ys[max_i] {
                max_i = j;
            }
            j += 1;
        }
        let (a, b) = if min_i <= max_i {
            (min_i, max_i)
        } else {
            (max_i, min_i)
        };
        out.push([xs[a], ys[a]]);
        if b != a {
            out.push([xs[b], ys[b]]);
        }
        i = j;
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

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

    #[test]
    fn decimation_keeps_extrema() {
        let n = 1_000_000;
        let xs: Vec<f64> = (0..n).map(|i| i as f64).collect();
        let mut ys: Vec<f64> = xs.iter().map(|x| x / n as f64).collect();
        ys[123_457] = 50.0;
        ys[777_777] = -50.0;
        let columns = 1000;
        let out = decimate_min_max(&xs, &ys, (0.0, (n - 1) as f64), columns);
        assert!(out.len() <= 2 * columns + 2, "{}", out.len());
        let max = out.iter().map(|p| p[1]).fold(f64::MIN, f64::max);
        let min = out.iter().map(|p| p[1]).fold(f64::MAX, f64::min);
        assert_eq!(max, 50.0);
        assert_eq!(min, -50.0);
        assert!(out.iter().any(|p| p[0] == 123_457.0));
        // Already small data is returned as is.
        let small = decimate_min_max(&[0.0, 1.0, 2.0], &[1.0, 2.0, 3.0], (0.0, 2.0), 10);
        assert_eq!(small, vec![[0.0, 1.0], [1.0, 2.0], [2.0, 3.0]]);
    }
}
