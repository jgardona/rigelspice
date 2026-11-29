//! The Y axes: which unit goes where, the map onto the right axis, and the cursors that belong to
//! an axis.

use rigelspice_core::signal::unit::Unit;

use super::traces::Trace;

/// A horizontal cursor, placed in a plot on its left Y axis.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct YCursor {
    /// Position in left-axis coordinates.
    pub y: f64,
    /// The plot it belongs to, named by the unit of its left axis when the cursor was placed.
    /// The cursor is removed when no plot has that unit any more, so that its position is never
    /// read in another one.
    pub pane: Unit,
}

/// Removes the cursors whose plot is gone: those placed on a left axis of a unit that is not
/// among `panes` (spec 003, FR-007b).
pub(super) fn retain_on_panes(cursors: &mut [Option<YCursor>; 2], panes: &[Unit]) {
    for cursor in cursors {
        *cursor = cursor.filter(|c| panes.contains(&c.pane));
    }
}

/// Zoom and shift of the right axis, applied on top of the map that fits its signals to the plot
/// (spec 003, FR-025).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct RightView {
    /// Magnification in plot coordinates.
    pub scale: f64,
    /// Shift in plot coordinates, after magnifying.
    pub offset: f64,
}

impl Default for RightView {
    fn default() -> Self {
        Self {
            scale: 1.0,
            offset: 0.0,
        }
    }
}

/// Bounds of the magnification, far beyond use, at which the map still works.
const SCALE_LIMIT: f64 = 1e12;

impl RightView {
    /// The map as seen through this view.
    pub fn apply(self, map: AxisMap) -> AxisMap {
        AxisMap {
            gain: map.gain * self.scale,
            offset: map.offset * self.scale + self.offset,
        }
    }

    /// Magnified by `factor` around the plot coordinate `pivot`, whose value stays where it is.
    /// A factor that is not a positive number changes nothing.
    #[must_use]
    pub fn zoomed(self, factor: f64, pivot: f64) -> Self {
        if !(factor.is_finite() && factor > 0.0 && pivot.is_finite()) {
            return self;
        }
        let scale = (self.scale * factor).clamp(1.0 / SCALE_LIMIT, SCALE_LIMIT);
        let factor = scale / self.scale;
        Self {
            scale,
            offset: self.offset * factor + pivot * (1.0 - factor),
        }
    }
}

/// The magnification for a drag of `points` downward over an axis: dragging up magnifies.
pub(super) fn drag_zoom(points: f32) -> f64 {
    (-f64::from(points) * 0.01).exp()
}

/// The magnification for a scroll of `points` over an axis: scrolling up magnifies.
pub(super) fn scroll_zoom(points: f32) -> f64 {
    (f64::from(points) * 0.005).exp()
}

/// The range after magnifying by `factor` around `pivot`.
pub(super) fn zoomed_range((lo, hi): (f64, f64), factor: f64, pivot: f64) -> (f64, f64) {
    (pivot + (lo - pivot) / factor, pivot + (hi - pivot) / factor)
}

/// Linear map from a secondary unit (for example amperes) onto the primary Y axis (for example
/// volts), so that signals of both units fill the plot, as with LTspice's second axis.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct AxisMap {
    gain: f64,
    offset: f64,
}

impl AxisMap {
    /// Maps the secondary range `[s0, s1]` onto the primary range `[p0, p1]`. Degenerate
    /// (flat) ranges are widened so the map stays invertible.
    pub fn new(primary: (f64, f64), secondary: (f64, f64)) -> Self {
        let widen = |(lo, hi): (f64, f64)| {
            if (hi - lo).abs() > f64::EPSILON * lo.abs().max(hi.abs()).max(1e-300) {
                (lo, hi)
            } else {
                let pad = if lo == 0.0 { 1.0 } else { lo.abs() * 0.5 };
                (lo - pad, hi + pad)
            }
        };
        let (p0, p1) = widen(primary);
        let (s0, s1) = widen(secondary);
        let gain = (p1 - p0) / (s1 - s0);
        Self {
            gain,
            offset: p0 - s0 * gain,
        }
    }

    /// Secondary value → primary axis coordinate.
    pub fn to_primary(self, y: f64) -> f64 {
        self.gain * y + self.offset
    }

    /// Primary axis coordinate → secondary value (for the right axis labels).
    pub fn to_secondary(self, p: f64) -> f64 {
        (p - self.offset) / self.gain
    }

    /// Secondary value for a tick label at primary coordinate `p`, with rounding residue around
    /// zero snapped to exactly zero (otherwise a 0 tick could read "35.4 a").
    pub fn tick_value(self, p: f64, visible: &std::ops::RangeInclusive<f64>) -> f64 {
        let v = self.to_secondary(p);
        let span = (self.to_secondary(*visible.end()) - self.to_secondary(*visible.start())).abs();
        if v.abs() <= span * 1e-9 { 0.0 } else { v }
    }
}

fn value_range(traces: &[&Trace]) -> Option<(f64, f64)> {
    let mut values = traces
        .iter()
        .flat_map(|t| t.ys.iter().copied())
        .filter(|v| v.is_finite());
    let first = values.next()?;
    Some(values.fold((first, first), |(lo, hi), v| (lo.min(v), hi.max(v))))
}

/// Which unit the left Y axis shows, which units share the right one, and how right-axis values
/// are placed on the plot.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct AxisAssignment {
    /// Unit of the left (primary) axis.
    pub left: Unit,
    /// Units on the right axis, in priority order; empty when there is no right axis.
    pub right: Vec<Unit>,
    /// Map from right-axis values to plot coordinates, when there is a right axis.
    pub map: Option<AxisMap>,
}

impl AxisAssignment {
    /// Label of the right axis, naming every unit on it (FR-007a).
    pub fn right_label(&self) -> Option<String> {
        if self.right.is_empty() {
            return None;
        }
        let units: Vec<&str> = self
            .right
            .iter()
            .map(|u| match u {
                Unit::None => "no unit",
                u => u.symbol(),
            })
            .collect();
        Some(format!("{} (right axis)", units.join(", ")))
    }

    /// The assignment with the right axis seen through `view`.
    #[must_use]
    pub(super) fn viewed(mut self, view: RightView) -> Self {
        self.map = self.map.map(|map| view.apply(map));
        self
    }

    /// Unit of a value read on the right axis: none when different units share it (FR-007a).
    pub fn right_unit(&self) -> Unit {
        match self.right[..] {
            [unit] => unit,
            _ => Unit::None,
        }
    }
}

/// Assigns the traces to the Y axes. The unit that comes first in the priority order (volts, then
/// amperes and so on) takes the left axis, as voltages do in LTspice; all other units share the
/// right axis. The result depends only on which units are present, never on the order of the
/// traces (FR-007).
pub fn secondary_axis(traces: &[Trace]) -> AxisAssignment {
    let mut units: Vec<Unit> = traces.iter().map(|t| t.unit).collect();
    units.sort();
    units.dedup();
    let mut units = units.into_iter();
    let left = units.next().unwrap_or_default();
    let (p, s): (Vec<&Trace>, Vec<&Trace>) = traces.iter().partition(|t| t.unit == left);
    match (value_range(&p), value_range(&s)) {
        (Some(pr), Some(sr)) => AxisAssignment {
            left,
            right: units.collect(),
            map: Some(AxisMap::new(pr, sr)),
        },
        _ => AxisAssignment {
            left,
            ..AxisAssignment::default()
        },
    }
}

#[cfg(test)]
mod tests {
    use super::super::fixtures::*;
    use super::super::view::PlotView;
    use super::*;

    #[test]
    fn currents_get_a_secondary_axis() {
        let view = PlotView {
            selected: ["v(out)", "i(v1)"].into_iter().collect(),
            ..PlotView::default()
        };
        let traces = view.traces(&tran());
        let axes = secondary_axis(&traces);
        assert_eq!(axes.left, Unit::Volt);
        assert_eq!(axes.right, [Unit::Ampere], "current on its own axis");
        let map = axes.map.expect("right axis map");
        // i(v1) spans 0..1 A here and v(out) 0..1 V; a -1 mA..0 current maps onto 0..1 V.
        let m = AxisMap::new((0.0, 1.0), (-1e-3, 0.0));
        assert!((m.to_primary(-1e-3) - 0.0).abs() < 1e-12);
        assert!((m.to_primary(0.0) - 1.0).abs() < 1e-12);
        assert!((m.to_secondary(0.5) + 0.5e-3).abs() < 1e-15);
        // In tran(), i(v1) spans 0..1 A and v(out) 0..1 V, so the map is the identity.
        assert!((map.to_primary(0.5) - 0.5).abs() < 1e-12);
        // Same unit: no secondary axis.
        let only_v = PlotView {
            selected: ["v(out)"].into_iter().collect(),
            ..PlotView::default()
        };
        assert!(secondary_axis(&only_v.traces(&tran())).map.is_none());
    }

    #[test]
    fn voltages_take_the_left_axis_even_when_a_current_comes_first() {
        // Regression: with a current first in the list, voltages went to the right axis.
        let view = PlotView {
            selected: ["i(v1)", "v(out)"].into_iter().collect(),
            ..PlotView::default()
        };
        let mut plot = tran();
        plot.vectors.reverse();
        let traces = view.traces(&plot);
        assert_eq!(traces[0].unit, Unit::Ampere);
        let axes = secondary_axis(&traces);
        assert_eq!(axes.left, Unit::Volt);
        assert_eq!(axes.right, [Unit::Ampere]);
    }

    #[test]
    fn a_right_axis_shared_by_two_units_names_both_and_reads_without_unit() {
        let plot = plot_of(&["v(out)", "i(v1)", "temp"]);
        let mut view = view_of(&plot);
        let axes = secondary_axis(&view.traces(&plot));
        assert_eq!(axes.left, Unit::Volt);
        assert_eq!(axes.right, [Unit::Ampere, Unit::None]);
        assert_eq!(
            axes.right_label().as_deref(),
            Some("A, no unit (right axis)")
        );
        view.place_y(0, 0.0);
        view.place_y(1, 1.0);
        let r = view.readout(&plot, &view.traces(&plot));
        assert_eq!(value_of(&r, "Y1"), "0 V");
        // The shared right axis spans 0..40 (currents and temperatures together), mapped onto
        // 0..1 V.
        assert_eq!(value_of(&r, "Y1 right"), "0");
        assert_eq!(value_of(&r, "Y2 right"), "40");
        assert_eq!(value_of(&r, "ΔY right"), "40");
    }

    #[test]
    fn y_cursors_are_removed_when_the_left_unit_changes() {
        let plot = plot_of(&["v(out)", "i(v1)"]);
        let mut view = view_of(&plot);
        view.place_y(0, 0.5);
        // The left axis stays in volts when only the current is hidden.
        view.selected = ["v(out)"].into_iter().collect();
        view.cached_traces(&plot);
        assert!(view.y_cursors[0].is_some());
        // Hiding every voltage turns the left axis into amperes.
        view.selected = ["i(v1)"].into_iter().collect();
        view.cached_traces(&plot);
        assert_eq!(view.y_cursors, [None, None]);
    }

    #[test]
    fn axis_units_do_not_depend_on_the_order_of_signals() {
        for order in [["i(v1)", "temp"], ["temp", "i(v1)"]] {
            let plot = plot_of(&order);
            let axes = secondary_axis(&view_of(&plot).traces(&plot));
            assert_eq!(axes.left, Unit::Ampere, "{order:?}");
            assert_eq!(axes.right, [Unit::None], "{order:?}");
        }
    }

    #[test]
    fn right_axis_zero_tick_reads_zero() {
        // Regression: the 0 tick of the right axis showed a rounding residue ("35.4 a").
        let m = AxisMap::new((0.0, 1.0), (0.0, 1e-3));
        let zero_tick = m.to_primary(0.0) + 1e-17;
        assert_eq!(m.tick_value(zero_tick, &(0.0..=1.0)), 0.0);
        assert!((m.tick_value(0.5, &(0.0..=1.0)) - 0.5e-3).abs() < 1e-15);
    }

    #[test]
    fn flat_ranges_stay_invertible() {
        let m = AxisMap::new((1.0, 1.0), (0.0, 0.0));
        assert!(m.to_secondary(m.to_primary(0.25)).is_finite());
        assert!((m.to_secondary(m.to_primary(0.25)) - 0.25).abs() < 1e-12);
    }

    #[test]
    fn zooming_the_right_axis_keeps_the_value_under_the_pointer() {
        let base = AxisMap::new((0.0, 5.0), (0.0, 1e-3));
        let pivot = 2.0;
        let under = base.to_secondary(pivot);
        let mut view = RightView::default();
        for factor in [2.0, 3.0, 0.1, 1.7] {
            view = view.zoomed(factor, pivot);
            let map = view.apply(base);
            assert!(
                (map.to_secondary(pivot) - under).abs() < 1e-15,
                "factor {factor}"
            );
            // Still invertible.
            assert!((map.to_secondary(map.to_primary(4e-4)) - 4e-4).abs() < 1e-15);
        }
        // Magnified: a step on the screen now spans fewer amperes.
        let one = RightView::default().zoomed(2.0, pivot).apply(base);
        let step = |m: AxisMap| m.to_secondary(3.0) - m.to_secondary(2.0);
        assert!((step(one) - step(base) / 2.0).abs() < 1e-15);
    }

    #[test]
    fn nonsense_zoom_factors_are_ignored() {
        let view = RightView::default().zoomed(2.0, 1.0);
        for factor in [0.0, -1.0, f64::NAN, f64::INFINITY] {
            assert_eq!(view.zoomed(factor, 1.0), view);
        }
        assert_eq!(view.zoomed(2.0, f64::NAN), view);
        // Endless zooming stops while the map still works.
        let mut far = view;
        for _ in 0..200 {
            far = far.zoomed(10.0, 1.0);
        }
        let map = far.apply(AxisMap::new((0.0, 1.0), (0.0, 1.0)));
        assert!(
            map.to_secondary(1.0).is_finite() && map.to_secondary(1.0) != map.to_secondary(0.0)
        );
    }

    #[test]
    fn dragging_up_and_scrolling_up_magnify() {
        assert!(drag_zoom(-50.0) > 1.0 && drag_zoom(50.0) < 1.0);
        assert!(scroll_zoom(50.0) > 1.0 && scroll_zoom(-50.0) < 1.0);
        assert_eq!(drag_zoom(0.0), 1.0);
        let (lo, hi) = zoomed_range((0.0, 10.0), 2.0, 4.0);
        assert_eq!((lo, hi), (2.0, 7.0));
    }

    #[test]
    fn the_right_zoom_is_reset_when_its_units_change() {
        let plot = plot_of(&["v(out)", "i(v1)", "temp"]);
        let mut view = view_of(&plot);
        view.selected = ["v(out)", "i(v1)"].into_iter().collect();
        view.cached_traces(&plot);
        view.right_view = RightView::default().zoomed(2.0, 0.5);
        // Same units on the right: the zoom stays.
        view.selected = ["i(v1)", "v(out)"].into_iter().collect();
        view.cached_traces(&plot);
        assert_ne!(view.right_view, RightView::default());
        view.selected = ["v(out)", "temp"].into_iter().collect();
        view.cached_traces(&plot);
        assert_eq!(view.right_view, RightView::default());
    }
}
