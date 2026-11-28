//! Reduction of long traces to what the plot can show (SC-006).

/// Reduces a trace to what a plot of `columns` pixel columns over `x_range` can show: the first,
/// minimum, maximum and last sample of every column, in x order and each only once. A column then
/// covers the same vertical extent as all its samples, and the line enters and leaves it where it
/// would (spec 003, FR-003), while drawing cost depends on the plot width rather than the number
/// of samples (SC-006). No value is changed. `xs` must ascend.
///
/// The neighbors just outside the range are kept so that lines reach the edges. When there are no
/// more than four samples per column, all samples in range are returned.
pub fn decimate(xs: &[f64], ys: &[f64], x_range: (f64, f64), columns: usize) -> Vec<[f64; 2]> {
    let n = xs.len().min(ys.len());
    let (lo, hi) = (x_range.0.min(x_range.1), x_range.0.max(x_range.1));
    let columns = columns.max(1);
    let start = xs[..n].partition_point(|&v| v < lo).saturating_sub(1);
    let end = (xs[..n].partition_point(|&v| v <= hi) + 1).min(n);
    if start >= end {
        return Vec::new();
    }
    if end - start <= 4 * columns {
        return (start..end).map(|i| [xs[i], ys[i]]).collect();
    }
    let width = (hi - lo) / columns as f64;
    let column = |x: f64| {
        if width > 0.0 {
            ((x - lo) / width).floor()
        } else {
            0.0
        }
    };
    let mut out = Vec::with_capacity(4 * columns + 4);
    let mut first = start;
    while first < end {
        let current = column(xs[first]);
        // The extremes among the finite values: a value that is not finite compares with
        // nothing and would otherwise keep the column from finding them.
        let (mut min, mut max) = (None, None);
        let mut next = first;
        while next < end && column(xs[next]) == current {
            let y = ys[next];
            if y.is_finite() {
                if min.is_none_or(|i: usize| y < ys[i]) {
                    min = Some(next);
                }
                if max.is_none_or(|i: usize| y > ys[i]) {
                    max = Some(next);
                }
            }
            next += 1;
        }
        let mut kept = [first, min.unwrap_or(first), max.unwrap_or(first), next - 1];
        kept.sort_unstable();
        for (k, &i) in kept.iter().enumerate() {
            if k == 0 || i != kept[k - 1] {
                out.push([xs[i], ys[i]]);
            }
        }
        first = next;
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    fn x_of(points: &[[f64; 2]]) -> Vec<f64> {
        points.iter().map(|p| p[0]).collect()
    }

    #[test]
    fn each_column_keeps_its_first_minimum_maximum_and_last_sample_in_order() {
        let xs: Vec<f64> = (0..10).map(f64::from).collect();
        let ys = [3.0, 1.0, 4.0, 0.0, 2.0, 7.0, 9.0, 5.0, 8.0, 6.0];
        // Two columns of five samples: indices 0..5 and 5..10.
        let out = decimate(&xs, &ys, (0.0, 10.0), 2);
        assert_eq!(x_of(&out), [0.0, 2.0, 3.0, 4.0, 5.0, 6.0, 7.0, 9.0]);
        assert!(
            out.iter().all(|p| p[1] == ys[p[0] as usize]),
            "true samples"
        );
    }

    #[test]
    fn a_sample_that_is_both_end_and_extreme_appears_once() {
        let xs: Vec<f64> = (0..20).map(f64::from).collect();
        let out = decimate(&xs, &xs, (0.0, 20.0), 2);
        assert_eq!(x_of(&out), [0.0, 9.0, 10.0, 19.0]);
    }

    #[test]
    fn values_that_are_not_finite_do_not_hide_the_extremes() {
        let xs: Vec<f64> = (0..10).map(f64::from).collect();
        let ys = [
            f64::NAN,
            1.0,
            9.0,
            -9.0,
            2.0,
            f64::NEG_INFINITY,
            7.0,
            -7.0,
            3.0,
            4.0,
        ];
        let out = decimate(&xs, &ys, (0.0, 10.0), 2);
        for extreme in [9.0, -9.0, 7.0, -7.0] {
            assert!(out.iter().any(|p| p[1] == extreme), "{extreme}: {out:?}");
        }
        // The first sample of a column is kept even so, and the line breaks there.
        assert!(out.iter().any(|p| p[1].is_nan()));
    }

    #[test]
    fn a_million_points_become_at_most_four_per_column() {
        let n = 1_000_000;
        let xs: Vec<f64> = (0..n).map(|i| i as f64).collect();
        let mut ys: Vec<f64> = xs.iter().map(|x| (x * 0.01).sin()).collect();
        ys[123_457] = 50.0;
        ys[777_777] = -50.0;
        let columns = 1000;
        for range in [(0.0, 999_999.0), (100_000.5, 800_000.5)] {
            let out = decimate(&xs, &ys, range, columns);
            assert!(out.len() <= 4 * columns + 4, "{}", out.len());
            assert!(out.contains(&[123_457.0, 50.0]), "spike kept");
            assert!(out.contains(&[777_777.0, -50.0]), "spike kept");
            assert!(out.windows(2).all(|w| w[0][0] < w[1][0]), "in order");
            // The neighbors outside the range stay, so that the line reaches the edges.
            assert!(out[0][0] <= range.0 && out[out.len() - 1][0] >= range.1);
        }
        let small = decimate(&[0.0, 1.0, 2.0], &[1.0, 2.0, 3.0], (0.0, 2.0), 10);
        assert_eq!(small, vec![[0.0, 1.0], [1.0, 2.0], [2.0, 3.0]]);
    }
}
