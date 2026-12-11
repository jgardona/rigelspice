//! Which trace of a plot lies under the pointer (spec 028, phase 3).
//!
//! The plot library does not say: the traces are drawn so that it ignores the pointer, which the
//! readout and the cursors follow instead. The lines as drawn are enough to tell, by how far the
//! pointer is, on the screen, from each trace at its own X.

/// How far, in points, the pointer may be from a trace to count as on it.
pub(super) const REACH: f32 = 8.0;

/// The value at `x` of the lines of a trace, one for each ascending run of its samples, taken as
/// straight lines between points. `None` when `x` falls outside every run or on a gap.
pub(super) fn y_at(lines: &[Vec<[f64; 2]>], x: f64) -> Option<f64> {
    lines.iter().find_map(|line| {
        let (first, last) = (line.first()?, line.last()?);
        if x < first[0] || x > last[0] {
            return None;
        }
        let after = line.partition_point(|p| p[0] < x);
        let (a, b) = match after {
            0 => (line[0], line[0]),
            n if n >= line.len() => (line[n - 1], line[n - 1]),
            n => (line[n - 1], line[n]),
        };
        let y = if b[0] > a[0] {
            a[1] + (b[1] - a[1]) * (x - a[0]) / (b[0] - a[0])
        } else {
            a[1]
        };
        y.is_finite().then_some(y)
    })
}

/// The nearest trace to the pointer so far, among those offered.
#[derive(Debug, Default)]
pub(super) struct Nearest {
    best: Option<(String, f32)>,
}

impl Nearest {
    /// Offers a trace whose line is `distance` points from the pointer.
    pub(super) fn offer(&mut self, name: &str, distance: f32) {
        if distance <= REACH && self.best.as_ref().is_none_or(|(_, d)| distance < *d) {
            self.best = Some((name.to_owned(), distance));
        }
    }

    /// The name of the nearest trace, when one is within reach.
    pub(super) fn name(self) -> Option<String> {
        self.best.map(|(name, _)| name)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn ramp() -> Vec<Vec<[f64; 2]>> {
        vec![vec![[0.0, 0.0], [10.0, 10.0]]]
    }

    #[test]
    fn the_value_between_two_points_is_on_the_line_between_them() {
        assert_eq!(y_at(&ramp(), 5.0), Some(5.0));
        assert_eq!(y_at(&ramp(), 0.0), Some(0.0));
        assert_eq!(y_at(&ramp(), 10.0), Some(10.0));
    }

    #[test]
    fn nothing_is_there_outside_the_trace_or_across_a_gap() {
        assert_eq!(y_at(&ramp(), -1.0), None);
        assert_eq!(y_at(&ramp(), 11.0), None);
        let two_runs = vec![vec![[0.0, 1.0], [1.0, 1.0]], vec![[3.0, 2.0], [4.0, 2.0]]];
        assert_eq!(y_at(&two_runs, 2.0), None, "between the runs");
        assert_eq!(y_at(&two_runs, 3.5), Some(2.0), "in the second run");
        assert_eq!(y_at(&[], 1.0), None);
    }

    #[test]
    fn a_value_that_is_not_finite_is_no_value() {
        let broken = vec![vec![[0.0, 0.0], [1.0, f64::NAN]]];
        assert_eq!(y_at(&broken, 0.5), None);
    }

    #[test]
    fn a_jump_in_x_does_not_divide_by_zero() {
        let jump = vec![vec![[0.0, 0.0], [1.0, 1.0], [1.0, 5.0], [2.0, 5.0]]];
        assert!(y_at(&jump, 1.0).is_some_and(f64::is_finite));
    }

    #[test]
    fn the_nearest_trace_within_reach_is_the_one_pointed_at() {
        let mut nearest = Nearest::default();
        nearest.offer("far", REACH + 1.0);
        nearest.offer("a", 6.0);
        nearest.offer("b", 2.0);
        nearest.offer("c", 4.0);
        assert_eq!(nearest.name().as_deref(), Some("b"));
        let mut none = Nearest::default();
        none.offer("far", REACH + 0.5);
        assert_eq!(none.name(), None);
    }
}
