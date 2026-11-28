//! Which samples are marked on a trace (spec 003, FR-005).

use eframe::egui::Pos2;
use egui_plot::{PlotPoint, PlotTransform};

use super::axes::AxisMap;
use super::traces::Trace;

/// Samples closer than this on screen, in points, are not marked (spec 003, FR-005).
const MARKER_SPACING: f32 = 8.0;
/// Radius of a sample marker in points.
pub(super) const MARKER_RADIUS: f32 = 2.5;

/// Which of the samples at these screen positions get a marker: those at least
/// [`MARKER_SPACING`] away from both neighbors, or from the only one at an end.
fn marked_samples(positions: &[Pos2]) -> Vec<usize> {
    let apart = |a: usize, b: usize| positions[a].distance(positions[b]) >= MARKER_SPACING;
    (0..positions.len())
        .filter(|&i| {
            positions[i].is_finite()
                && (i == 0 || apart(i - 1, i))
                && (i + 1 == positions.len() || apart(i, i + 1))
        })
        .collect()
}

/// The samples of a trace to mark on a plot seen through `transform`, in plot coordinates: none
/// while more than `limit` of them are in view, which also bounds the work of finding them.
pub(super) fn markers(
    trace: &Trace,
    map: Option<AxisMap>,
    transform: &PlotTransform,
    limit: usize,
) -> Vec<[f64; 2]> {
    let bounds = transform.bounds();
    let (lo, hi) = (bounds.min()[0], bounds.max()[0]);
    // Per run, the samples in view.
    let in_view: Vec<_> = trace
        .runs
        .iter()
        .map(|run| {
            let xs = &trace.xs[run.clone()];
            let first = run.start + xs.partition_point(|&x| x < lo);
            let end = run.start + xs.partition_point(|&x| x <= hi);
            (run.clone(), first..end)
        })
        .collect();
    if in_view.iter().map(|(_, view)| view.len()).sum::<usize>() > limit {
        return Vec::new();
    }
    let mut out = Vec::new();
    for (run, view) in in_view {
        // One more sample on each side, so that those at the edges know their neighbors.
        let first = view.start.saturating_sub(1).max(run.start);
        let end = (view.end + 1).min(run.end);
        let points: Vec<[f64; 2]> = (first..end)
            .map(|i| {
                let y = map.map_or(trace.ys[i], |m| m.to_primary(trace.ys[i]));
                [trace.xs[i], y]
            })
            .collect();
        let positions: Vec<Pos2> = points
            .iter()
            .map(|p| transform.position_from_point(&PlotPoint::new(p[0], p[1])))
            .collect();
        out.extend(
            marked_samples(&positions)
                .into_iter()
                .filter(|i| view.contains(&(first + i)))
                .map(|i| points[i]),
        );
    }
    out
}

#[cfg(test)]
mod tests {
    use eframe::egui::pos2;

    use super::*;

    fn at(xs: &[f32]) -> Vec<Pos2> {
        xs.iter().map(|&x| pos2(x, 0.0)).collect()
    }

    #[test]
    fn samples_are_marked_when_both_neighbors_are_far_enough() {
        assert_eq!(marked_samples(&at(&[0.0, 8.0, 16.0, 24.0])), [0, 1, 2, 3]);
        assert!(marked_samples(&at(&[0.0, 7.9, 15.8])).is_empty());
        // Uneven spacing: only the samples with room on both sides are marked; an end sample
        // has one neighbor.
        assert_eq!(
            marked_samples(&at(&[0.0, 20.0, 40.0, 41.0, 42.0, 60.0, 80.0])),
            [0, 1, 5, 6]
        );
    }

    #[test]
    fn distance_is_measured_on_screen_in_both_directions() {
        // 6 across and 6 up is more than 8 points apart.
        let steep = [pos2(0.0, 0.0), pos2(6.0, 6.0), pos2(12.0, 0.0)];
        assert_eq!(marked_samples(&steep), [0, 1, 2]);
    }

    #[test]
    fn a_lone_sample_is_marked_and_missing_positions_are_not() {
        assert!(marked_samples(&[]).is_empty());
        assert_eq!(marked_samples(&at(&[3.0])), [0]);
        assert_eq!(marked_samples(&at(&[0.0, f32::NAN, 40.0, 80.0])), [3]);
    }
}
