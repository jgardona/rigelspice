//! The X and Y cursors: placing, dragging and reading them (FR-038 to FR-040).

use eframe::egui::{Button, Key, Pos2, Response, Ui};
use egui_plot::{PlotPoint, PlotTransform};
use rigelspice_core::measure::{
    AxisScale, Feature, Series, Unavailable, XOrder, deltas, find, interpolate,
};
use rigelspice_core::signal::unit::Unit;
use rigelspice_core::sim::PlotData;
use rigelspice_core::units::format_engineering;

use super::axes::{AxisAssignment, PlotKey, PlotSlot, YCursor};
use super::traces::{Trace, axis_scale};
use super::view::PlotView;

/// The toggle button of a cursor, shown as selected while the cursor is `placed`. Returns whether
/// it was clicked; the caller then adds or removes the cursor.
pub(super) fn cursor_button(ui: &mut Ui, label: &str, placed: bool, hover: &str) -> bool {
    ui.add(Button::new(label).selected(placed))
        .on_hover_text(hover)
        .clicked()
}

/// How an attached X cursor moves.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Snap {
    /// Anywhere.
    #[default]
    Free,
    /// Only onto the samples of its signal.
    Samples,
}

/// The signal that an X cursor is attached to.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Attach {
    /// Name of the trace.
    pub signal: String,
    /// Whether the cursor rests on samples.
    pub snap: Snap,
}

/// A vertical cursor.
#[derive(Clone, Debug, PartialEq)]
pub struct XCursor {
    /// Position in plot coordinates (log10 of the frequency for AC).
    pub x: f64,
    /// The signal it is attached to, if any.
    pub attach: Option<Attach>,
}

/// Share of a signal's span in view that it must move away from a peak or valley on both sides
/// for a cursor to jump to it (spec 003, FR-013).
const SIGNIFICANCE: f64 = 0.01;

/// The trace of that name, when a cursor can attach to it: one whose X runs in one direction.
fn attachable<'a>(traces: &'a [Trace], name: &str) -> Option<&'a Trace> {
    traces
        .iter()
        .find(|t| t.name == name && t.order != XOrder::Unordered)
}

/// The sample position nearest to `x`.
fn nearest_sample(trace: &Trace, x: f64) -> Option<f64> {
    let after = trace.xs.partition_point(|&v| v < x);
    [after.checked_sub(1), Some(after)]
        .into_iter()
        .flatten()
        .filter_map(|i| trace.xs.get(i).copied())
        .min_by(|a, b| (a - x).abs().total_cmp(&(b - x).abs()))
}

/// Frees the cursors whose signal is no longer shown, and puts those that snap back onto samples
/// (spec 003, FR-036).
pub(super) fn settle_attachments(cursors: &mut [Option<XCursor>; 2], traces: &[Trace]) {
    for cursor in cursors.iter_mut().flatten() {
        let Some(attach) = &cursor.attach else {
            continue;
        };
        match attachable(traces, &attach.signal) {
            None => cursor.attach = None,
            Some(trace) if attach.snap == Snap::Samples => {
                cursor.x = nearest_sample(trace, cursor.x).unwrap_or(cursor.x);
            }
            Some(_) => {}
        }
    }
}

/// Text of a slope that cannot be given because the X cursors are at the same place.
const NO_SLOPE: &str = "not available";

/// What a slope is taken over: the distance between the X cursors, in decades on a logarithmic
/// axis, and the unit text that follows the signal's unit.
struct Span {
    width: f64,
    per: String,
}

impl Span {
    fn new(x1: f64, x2: f64, scale: AxisScale, x_unit: &str) -> Self {
        let (width, per) = match scale {
            // The plot coordinate of a logarithmic axis counts decades.
            AxisScale::Log10 => (x2 - x1, "/dec".to_owned()),
            AxisScale::Linear if x_unit.is_empty() => (x2 - x1, String::new()),
            AxisScale::Linear => (x2 - x1, format!("/{x_unit}")),
        };
        Self { width, per }
    }

    /// The text of `change` divided by the span, for a change in `unit`.
    fn slope(&self, change: f64, unit: &str) -> String {
        if self.width == 0.0 {
            NO_SLOPE.to_owned()
        } else {
            format_engineering(change / self.width, &format!("{unit}{}", self.per))
        }
    }
}

/// Each trace's change from X cursor 1 to X cursor 2 and its slope between them (spec 003,
/// FR-009).
fn change_lines(traces: &[Trace], x1: f64, x2: f64, span: &Span) -> Vec<(String, String)> {
    let mut lines = Vec::new();
    for t in traces {
        let change = if t.order == XOrder::Unordered {
            Err(Unavailable::UnorderedX)
        } else {
            interpolate(&t.xs, &t.ys, x1)
                .zip(interpolate(&t.xs, &t.ys, x2))
                .map(|(a, b)| b - a)
                .filter(|change| change.is_finite())
                .ok_or(Unavailable::NoData)
        };
        let unit = t.unit.symbol();
        let (change, slope) = match change {
            Ok(c) => (format_engineering(c, unit), span.slope(c, unit)),
            Err(reason) => (reason.to_string(), reason.to_string()),
        };
        lines.push((format!("Δ {}", t.name), change));
        lines.push((format!("slope {}", t.name), slope));
    }
    lines
}

/// ΔY/ΔX of the four cursors, for each vertical axis (spec 003, FR-010).
fn y_over_x_lines(y1: f64, y2: f64, axes: &AxisAssignment, span: &Span) -> Vec<(String, String)> {
    let mut lines = vec![("ΔY/ΔX".to_owned(), span.slope(y2 - y1, axes.left.symbol()))];
    if let Some(map) = axes.map {
        let change = map.to_secondary(y2) - map.to_secondary(y1);
        lines.push((
            "ΔY/ΔX right".to_owned(),
            span.slope(change, axes.right_unit().symbol()),
        ));
    }
    lines
}

/// Which cursor is being dragged.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum CursorRef {
    X(usize),
    Y(usize),
}

impl PlotView {
    /// Readout lines for the current cursors: X1 and X2 with each trace's value there, ΔX and
    /// 1/ΔX, each trace's change and slope between them; then Y1, Y2 and ΔY on the left axis,
    /// each followed by its right-axis value when there is one; and ΔY/ΔX with all four.
    pub fn readout(&self, plot: &PlotData, traces: &[Trace]) -> Vec<(String, String)> {
        let scale = axis_scale(plot, self.log_frequency);
        let x_unit = plot.scale.quantity.unit();
        let fmt = |v: Option<f64>, unit: &str| {
            v.map_or_else(|| "no data".to_owned(), |v| format_engineering(v, unit))
        };
        let x_positions = self.x_positions();
        let real_x: Vec<Option<f64>> = x_positions
            .iter()
            .map(|c| c.map(|x| scale.to_real(x)))
            .collect();
        let ys = self.y_cursors.map(|c| c.map(|c| c.y));
        let d = deltas(real_x[0], real_x[1], ys[0], ys[1]);
        // Each Y cursor is read on the axes of its own plot (spec 026, FR-009).
        let plans = self.plot_plans(traces, &self.plots_for(traces));
        let axes_of = |key: PlotKey| {
            plans
                .iter()
                .find(|p| p.key == key)
                .map_or_else(AxisAssignment::default, |p| {
                    p.axes.clone().viewed(self.right_view_of(key.slot))
                })
        };
        let mut lines = Vec::new();
        for (i, (cursor, real)) in x_positions.iter().zip(&real_x).enumerate() {
            if cursor.is_none() {
                continue;
            }
            lines.push((format!("X{}", i + 1), fmt(*real, x_unit)));
            for t in traces {
                if t.order == XOrder::Unordered {
                    // Several values belong to one X, so none of them is the value there.
                    lines.push((
                        format!("  {} @X{}", t.name, i + 1),
                        Unavailable::UnorderedX.to_string(),
                    ));
                    continue;
                }
                // A value that is not finite, such as a division by zero, is none.
                let value = cursor
                    .and_then(|x| interpolate(&t.xs, &t.ys, x))
                    .filter(|v| v.is_finite());
                lines.push((
                    format!("  {} @X{}", t.name, i + 1),
                    fmt(value, t.unit.symbol()),
                ));
            }
        }
        if real_x.iter().all(Option::is_some) {
            lines.push(("ΔX".to_owned(), fmt(d.delta_x, x_unit)));
            let inv_unit = if x_unit == "s" {
                "Hz"
            } else if x_unit.is_empty() {
                ""
            } else {
                "1/"
            };
            let inv = if inv_unit == "1/" {
                d.inv_delta_x.map_or_else(
                    || "no data".to_owned(),
                    |v| format!("{} 1/{x_unit}", format_engineering(v, "")),
                )
            } else {
                fmt(d.inv_delta_x, inv_unit)
            };
            lines.push(("1/ΔX".to_owned(), inv));
        }
        let span = match x_positions {
            [Some(a), Some(b)] => Some((a, b, Span::new(a, b, scale, x_unit))),
            _ => None,
        };
        // On a logarithmic axis the span is in decades; ΔX above is in real values.
        if let Some((a, b, span)) = &span {
            lines.extend(change_lines(traces, *a, *b, span));
        }
        for (i, cursor) in self.y_cursors.iter().enumerate() {
            if let Some(c) = cursor {
                let axes = axes_of(c.key());
                lines.push((format!("Y{}", i + 1), fmt(Some(c.y), c.pane.symbol())));
                if let Some(map) = axes.map {
                    let value = map.to_secondary(c.y);
                    lines.push((
                        format!("Y{} right", i + 1),
                        fmt(Some(value), axes.right_unit().symbol()),
                    ));
                }
            }
        }
        // Cursors in different plots have no difference: their values are in different units.
        if let [Some(a), Some(b)] = self.y_cursors
            && a.key() == b.key()
        {
            let axes = AxisAssignment {
                left: a.pane,
                ..axes_of(a.key())
            };
            lines.push(("ΔY".to_owned(), fmt(d.delta_y, a.pane.symbol())));
            if let Some(map) = axes.map {
                let delta = map.to_secondary(b.y) - map.to_secondary(a.y);
                lines.push((
                    "ΔY right".to_owned(),
                    fmt(Some(delta), axes.right_unit().symbol()),
                ));
            }
            if let Some((_, _, span)) = &span {
                // The span is in seconds, volts and so on, or in decades: as for the signals.
                lines.extend(y_over_x_lines(a.y, b.y, &axes, span));
            }
        }
        lines
    }

    /// The positions of the X cursors in plot coordinates.
    pub(super) fn x_positions(&self) -> [Option<f64>; 2] {
        [0, 1].map(|i| self.x_cursors[i].as_ref().map(|c| c.x))
    }

    /// Removes one cursor, with its attachment, and ends a drag of it.
    pub(super) fn remove_cursor(&mut self, which: CursorRef) {
        match which {
            CursorRef::X(i) => self.x_cursors[i] = None,
            CursorRef::Y(i) => self.y_cursors[i] = None,
        }
        if self.dragging == Some(which) {
            self.dragging = None;
        }
    }

    /// Places an X cursor at a plot coordinate. A cursor that is attached stays attached, and
    /// rests on the nearest sample when it snaps.
    pub fn place_x(&mut self, index: usize, x: f64) {
        let attach = self.x_cursors[index].take().and_then(|c| c.attach);
        let x = match (&attach, &self.trace_cache) {
            (Some(a), Some(cache)) if a.snap == Snap::Samples => {
                attachable(&cache.traces, &a.signal)
                    .and_then(|t| nearest_sample(t, x))
                    .unwrap_or(x)
            }
            _ => x,
        };
        self.x_cursors[index] = Some(XCursor { x, attach });
    }

    /// Attaches a placed X cursor to the displayed trace `signal`, or frees it with `None`.
    /// Nothing happens for a signal that cannot be attached to.
    pub fn attach(&mut self, index: usize, signal: Option<&str>) {
        let shown = |name: &str| {
            self.trace_cache
                .as_ref()
                .is_some_and(|c| attachable(&c.traces, name).is_some())
        };
        if signal.is_some_and(|name| !shown(name)) {
            return;
        }
        let Some(cursor) = self.x_cursors[index].as_mut() else {
            return;
        };
        let snap = cursor.attach.as_ref().map_or(Snap::Free, |a| a.snap);
        cursor.attach = signal.map(|name| Attach {
            signal: name.to_owned(),
            snap,
        });
        let x = cursor.x;
        self.place_x(index, x);
    }

    /// Chooses how an attached X cursor moves, moving it onto a sample at once when it snaps.
    pub fn set_snap(&mut self, index: usize, snap: Snap) {
        let Some(cursor) = self.x_cursors[index].as_mut() else {
            return;
        };
        if let Some(attach) = cursor.attach.as_mut() {
            attach.snap = snap;
        }
        let x = cursor.x;
        self.place_x(index, x);
    }

    /// Chooses what the previous and next buttons of an X cursor look for.
    pub fn set_feature(&mut self, index: usize, feature: Feature) {
        self.features[index] = feature;
    }

    /// Moves an attached X cursor to the next (`forward`) or previous feature of its signal,
    /// bringing it into view. When there is none, the cursor stays and [`PlotView::message`]
    /// says so.
    pub fn jump(&mut self, index: usize, forward: bool) {
        let (Some(cursor), Some(cache)) = (&self.x_cursors[index], self.trace_cache.clone()) else {
            return;
        };
        let Some(trace) = cursor
            .attach
            .as_ref()
            .and_then(|a| attachable(&cache.traces, &a.signal))
        else {
            return;
        };
        let Some(series) = Series::new(&trace.xs, &trace.ys) else {
            return;
        };
        let visible = self.last_x_range;
        let in_view = trace.xs.iter().zip(&trace.ys).filter(|(x, y)| {
            y.is_finite() && visible.is_none_or(|(lo, hi)| (lo..=hi).contains(*x))
        });
        let (low, high) = in_view.fold((f64::MAX, f64::MIN), |(lo, hi), (_, y)| {
            (lo.min(*y), hi.max(*y))
        });
        let feature = self.features[index];
        let found = find(&series, feature, SIGNIFICANCE * (high - low).max(0.0));
        // Further than rounding from where the cursor is.
        let x = cursor.x;
        let margin = 1e-9 * visible.map_or(0.0, |(lo, hi)| hi - lo);
        let target = if forward {
            found.into_iter().find(|&f| f > x + margin)
        } else {
            found.into_iter().rev().find(|&f| f < x - margin)
        };
        let Some(target) = target else {
            let name = match feature {
                Feature::Peak => "peak",
                Feature::Valley => "valley",
                Feature::ZeroCrossing => "zero crossing",
            };
            self.message = Some(format!("No further {name} in this direction"));
            return;
        };
        // Set directly: a zero crossing lies between samples even when the cursor snaps.
        if let Some(cursor) = self.x_cursors[index].as_mut() {
            cursor.x = target;
        }
        if let Some((lo, hi)) = visible
            && !(lo..=hi).contains(&target)
        {
            let half = (hi - lo) / 2.0;
            self.zoom_x(target - half, target + half);
        }
    }

    /// Places a Y cursor at a left-axis coordinate of the selected plot, the top one when none
    /// is. It belongs to the unit of that axis, so nothing happens while no trace has been built
    /// and there is no axis.
    pub fn place_y(&mut self, index: usize, y: f64) {
        let top = self.trace_cache.as_ref().and_then(|c| {
            (!c.traces.is_empty())
                .then(|| self.selected_key(&self.plot_keys(&c.traces, &c.plots)))
                .flatten()
        });
        if let Some(key) = top {
            self.place_y_in(index, y, key);
        }
    }

    /// Places a Y cursor in the main plot of the unit `pane`; nothing happens when there is none.
    pub fn place_y_on(&mut self, index: usize, y: f64, pane: Unit) {
        self.place_y_in(
            index,
            y,
            PlotKey {
                slot: PlotSlot::MAIN,
                unit: pane,
            },
        );
    }

    /// Places a Y cursor in the plot `key`; nothing happens when there is none.
    pub fn place_y_in(&mut self, index: usize, y: f64, key: PlotKey) {
        let exists = self.trace_cache.as_ref().is_some_and(|c| {
            !c.traces.is_empty() && self.plot_keys(&c.traces, &c.plots).contains(&key)
        });
        if exists {
            self.y_cursors[index] = Some(YCursor {
                y,
                pane: key.unit,
                slot: key.slot,
            });
        }
    }

    /// The cursor within reach of a screen position, in the plot under it.
    pub(super) fn near_cursor(&self, pointer: Pos2) -> Option<CursorRef> {
        let pane = self
            .panes
            .iter()
            .find(|p| p.transform.frame().expand(6.0).contains(pointer))?;
        let t = pane.transform;
        for (i, x) in self.x_positions().iter().enumerate() {
            if let Some(x) = x
                && (t.position_from_point_x(*x) - pointer.x).abs() < 6.0
            {
                return Some(CursorRef::X(i));
            }
        }
        for (i, c) in self.y_cursors.iter().enumerate() {
            if let Some(c) = c
                && c.key()
                    == (PlotKey {
                        slot: pane.slot,
                        unit: pane.unit,
                    })
                && (t.position_from_point_y(c.y) - pointer.y).abs() < 6.0
            {
                return Some(CursorRef::Y(i));
            }
        }
        None
    }

    /// Places cursors with the keys 1, 2 and Shift+1, Shift+2, and moves a dragged cursor, for
    /// the plot of the unit `pane`.
    pub(super) fn handle_cursor_input(
        &mut self,
        ui: &Ui,
        response: &Response,
        transform: PlotTransform,
        pointer_coord: Option<PlotPoint>,
        pane: PlotKey,
    ) {
        // Cursor placement with keys 1/2 and Shift+1/2, unless the keys are being typed into
        // a field.
        if response.hovered()
            && !ui.ctx().egui_wants_keyboard_input()
            && let Some(pc) = pointer_coord
        {
            let (k1, k2, shift) = ui.input(|i| {
                (
                    i.key_pressed(Key::Num1),
                    i.key_pressed(Key::Num2),
                    i.modifiers.shift,
                )
            });
            for (pressed, index) in [(k1, 0), (k2, 1)] {
                if pressed {
                    if shift {
                        self.place_y_in(index, pc.y, pane);
                    } else {
                        self.place_x(index, pc.x);
                    }
                }
            }
        }
        // Cursor dragging.
        if response.drag_started() {
            self.dragging = ui
                .input(|i| i.pointer.press_origin())
                .and_then(|p| self.near_cursor(p));
        }
        if let (Some(which), Some(p)) = (self.dragging, response.interact_pointer_pos()) {
            // A cursor dragged past the plot rests at its edge (spec 026, FR-013).
            let v = transform.value_from_position(p);
            let bounds = transform.bounds();
            match which {
                CursorRef::X(i) => self.place_x(i, v.x.clamp(bounds.min()[0], bounds.max()[0])),
                CursorRef::Y(i) => {
                    self.place_y_in(i, v.y.clamp(bounds.min()[1], bounds.max()[1]), pane)
                }
            }
        }
        if response.drag_stopped() {
            self.dragging = None;
        }
    }
}

#[cfg(test)]
mod tests {
    use super::super::ac::AcMode;
    use super::super::axes::secondary_axis;
    use super::super::fixtures::*;
    use super::*;
    use rigelspice_core::sim::{AnalysisKind, Complex64, Quantity, ResultSet, Vector, VectorData};

    #[test]
    fn readout_with_both_x_cursors() {
        let mut view = PlotView::default();
        let plot = tran();
        view.on_new_results(&ResultSet {
            plots: vec![plot.clone()],
        });
        view.place_x(0, 0.5e-3);
        view.place_x(1, 1.5e-3);
        let traces = view.traces(&plot);
        let r = view.readout(&plot, &traces);
        let get = |k: &str| {
            r.iter()
                .find(|(key, _)| key == k)
                .map(|(_, v)| v.clone())
                .unwrap()
        };
        assert_eq!(get("X1"), "500 µs");
        assert_eq!(get("ΔX"), "1 ms");
        assert_eq!(get("1/ΔX"), "1 kHz");
        assert_eq!(get("  v(out) @X1"), "250 mV");
        view.place_x(1, 5.0);
        let r = view.readout(&plot, &view.traces(&plot));
        assert!(r.iter().any(|(k, v)| k == "  v(out) @X2" && v == "no data"));
    }

    #[test]
    fn y_cursors_use_the_axis_units_not_the_first_trace_unit() {
        // Regression: with a current listed first, the Y readout gave left-axis volts as amperes.
        let plot = plot_of(&["i(v1)", "v(out)"]);
        let mut view = view_of(&plot);
        view.place_y(0, 0.5);
        view.place_y(1, 0.75);
        let r = view.readout(&plot, &view.traces(&plot));
        assert_eq!(value_of(&r, "Y1"), "500 mV");
        assert_eq!(value_of(&r, "Y2"), "750 mV");
        assert_eq!(value_of(&r, "ΔY"), "250 mV");
        // Analytical: 0..1 mA maps onto 0..1 V, so the right axis reads one thousandth.
        assert_eq!(value_of(&r, "Y1 right"), "500 µA");
        assert_eq!(value_of(&r, "Y2 right"), "750 µA");
        assert_eq!(value_of(&r, "ΔY right"), "250 µA");
    }

    /// A view of `plot` with every vector selected and cursors at the given positions.
    fn with_cursors(plot: &PlotData, xs: [Option<f64>; 2]) -> PlotView {
        let mut view = view_of(plot);
        place(&mut view, xs);
        view
    }

    fn place(view: &mut PlotView, xs: [Option<f64>; 2]) {
        for (i, x) in xs.into_iter().enumerate() {
            if let Some(x) = x {
                view.place_x(i, x);
            }
        }
    }

    fn readout_of(view: &PlotView, plot: &PlotData) -> Vec<(String, String)> {
        view.readout(plot, &view.traces(plot))
    }

    /// `v(out)` rising by 1000 V/s from 0 to 2 V, and `i(v1)` from 0 to 1 mA.
    fn ramps() -> PlotData {
        let mut plot = plot_of(&["v(out)", "i(v1)"]);
        plot.vectors[0].data = VectorData::Real(vec![0.0, 1.0, 2.0]);
        plot.vectors[1].data = VectorData::Real(vec![0.0, 5e-4, 1e-3]);
        plot
    }

    #[test]
    fn change_and_slope_between_the_x_cursors() {
        let plot = ramps();
        let view = with_cursors(&plot, [Some(0.5e-3), Some(1.5e-3)]);
        let r = readout_of(&view, &plot);
        assert_eq!(value_of(&r, "Δ v(out)"), "1 V");
        assert_eq!(value_of(&r, "slope v(out)"), "1 kV/s");
        assert_eq!(value_of(&r, "Δ i(v1)"), "500 µA");
        assert_eq!(value_of(&r, "slope i(v1)"), "500 mA/s");
        // From X1 to X2: swapping the cursors turns the change but not the slope.
        let view = with_cursors(&plot, [Some(1.5e-3), Some(0.5e-3)]);
        let r = readout_of(&view, &plot);
        assert_eq!(value_of(&r, "Δ v(out)"), "-1 V");
        assert_eq!(value_of(&r, "slope v(out)"), "1 kV/s");
        // One cursor alone gives neither.
        let view = with_cursors(&plot, [Some(0.5e-3), None]);
        let r = readout_of(&view, &plot);
        assert!(
            !r.iter()
                .any(|(k, _)| k.starts_with("Δ ") || k.starts_with("slope "))
        );
    }

    #[test]
    fn slopes_that_cannot_be_given_say_so() {
        let plot = ramps();
        let view = with_cursors(&plot, [Some(1e-3), Some(1e-3)]);
        let r = readout_of(&view, &plot);
        assert_eq!(value_of(&r, "Δ v(out)"), "0 V");
        assert_eq!(value_of(&r, "slope v(out)"), "not available");
        let view = with_cursors(&plot, [Some(1e-3), Some(5.0)]);
        let r = readout_of(&view, &plot);
        assert_eq!(value_of(&r, "Δ v(out)"), "no data");
        assert_eq!(value_of(&r, "slope v(out)"), "no data");
        let two_sweeps = sweep(vec![0.0, 1.0, 0.0, 1.0], vec![0.0, 1.0, 2.0, 3.0]);
        let view = with_cursors(&two_sweeps, [Some(0.2), Some(0.8)]);
        let r = readout_of(&view, &two_sweeps);
        for key in ["Δ v(out)", "slope v(out)"] {
            assert_eq!(
                value_of(&r, key),
                "not available: X is not in one direction"
            );
        }
    }

    /// An AC result whose `v(out)` falls 20 dB and turns -45 degrees per decade.
    fn ac() -> PlotData {
        let at = |db: f64, degrees: f64| {
            let (magnitude, angle) = (10f64.powf(db / 20.0), degrees.to_radians());
            Complex64::new(magnitude * angle.cos(), magnitude * angle.sin())
        };
        PlotData {
            name: "AC Analysis".into(),
            analysis: AnalysisKind::Ac,
            scale: Vector {
                name: "frequency".into(),
                quantity: Quantity::Frequency,
                data: VectorData::Complex(
                    [10.0, 100.0, 1000.0]
                        .map(|f| Complex64::new(f, 0.0))
                        .to_vec(),
                ),
            },
            vectors: vec![Vector {
                name: "v(out)".into(),
                quantity: Quantity::Voltage,
                data: VectorData::Complex(vec![at(0.0, 0.0), at(-20.0, -45.0), at(-40.0, -90.0)]),
            }],
        }
    }

    #[test]
    fn ac_slopes_are_per_decade() {
        let plot = ac();
        let mut view = with_cursors(&plot, [Some(1.0), Some(3.0)]);
        view.ac_mode = AcMode::DbPhase;
        let r = readout_of(&view, &plot);
        assert_eq!(value_of(&r, "Δ v(out) dB"), "-40 dB");
        assert_eq!(value_of(&r, "slope v(out) dB"), "-20 dB/dec");
        assert_eq!(value_of(&r, "slope v(out) phase"), "-45 °/dec");
        assert_eq!(value_of(&r, "ΔX"), "990 Hz");
    }

    #[test]
    fn four_cursors_give_the_slope_between_them_on_each_axis() {
        let plot = ramps();
        let mut view = with_cursors(&plot, [Some(0.5e-3), Some(1.5e-3)]);
        view.place_y(0, 0.5);
        assert!(
            !readout_of(&view, &plot)
                .iter()
                .any(|(k, _)| k.starts_with("ΔY/ΔX"))
        );
        view.place_y(1, 1.5);
        let r = readout_of(&view, &plot);
        // Left: 1 V over 1 ms. Right: 0..1 mA maps onto 0..2 V, so 0.5 mA over 1 ms.
        assert_eq!(value_of(&r, "ΔY/ΔX"), "1 kV/s");
        assert_eq!(value_of(&r, "ΔY/ΔX right"), "500 mA/s");
        place(&mut view, [Some(1e-3); 2]);
        let r = readout_of(&view, &plot);
        assert_eq!(value_of(&r, "ΔY/ΔX"), "not available");
        assert_eq!(value_of(&r, "ΔY/ΔX right"), "not available");
    }

    /// Whether `value` is a number followed by `unit`, with at most an SI prefix between.
    fn has_unit(value: &str, unit: &str) -> bool {
        let suffix = value.split_once(' ').map_or("", |(_, s)| s);
        suffix == unit
            || ["T", "G", "M", "k", "m", "µ", "n", "p", "f", "a"]
                .iter()
                .any(|prefix| suffix.strip_prefix(prefix) == Some(unit))
    }

    /// SC-009: no readout shows a value with the unit of another axis or signal.
    #[test]
    fn every_readout_value_has_the_unit_of_its_own_axis_or_signal() {
        let results = [
            (plot_of(&["v(out)"]), AcMode::MagDb),
            (plot_of(&["i(v1)", "v(out)"]), AcMode::MagDb),
            (plot_of(&["i(v1)"]), AcMode::MagDb),
            (plot_of(&["temp", "i(v1)"]), AcMode::MagDb),
            (plot_of(&["temp", "i(v1)", "v(out)"]), AcMode::MagDb),
            (ac(), AcMode::MagDb),
            (ac(), AcMode::Phase),
            (ac(), AcMode::DbPhase),
            (ac(), AcMode::Linear),
            (ac(), AcMode::LinearPhase),
        ];
        for (plot, mode) in results {
            let is_ac = plot.analysis == AnalysisKind::Ac;
            let (low, high) = if is_ac { (1.5, 2.5) } else { (0.5e-3, 1.5e-3) };
            let mut view = with_cursors(&plot, [Some(low), Some(high)]);
            view.ac_mode = mode;
            view.cached_traces(&plot);
            let traces = view.traces(&plot);
            let axes = secondary_axis(&traces);
            view.place_y(0, 0.123);
            view.place_y(1, 0.456);
            let per = |unit: &str| format!("{unit}/{}", if is_ac { "dec" } else { "s" });
            let (left, right) = (axes.left.symbol(), axes.right_unit().symbol());
            let x = if is_ac { "Hz" } else { "s" };
            let mut expected: Vec<(String, String)> = vec![
                ("X1".into(), x.into()),
                ("X2".into(), x.into()),
                ("ΔX".into(), x.into()),
                (
                    "1/ΔX".into(),
                    if is_ac { "1/Hz".into() } else { "Hz".into() },
                ),
                ("Y1".into(), left.into()),
                ("Y2".into(), left.into()),
                ("ΔY".into(), left.into()),
                ("ΔY/ΔX".into(), per(left)),
            ];
            if axes.map.is_some() {
                for key in ["Y1 right", "Y2 right", "ΔY right"] {
                    expected.push((key.into(), right.into()));
                }
                expected.push(("ΔY/ΔX right".into(), per(right)));
            }
            for t in &traces {
                let unit = t.unit.symbol();
                for key in [
                    format!("  {} @X1", t.name),
                    format!("  {} @X2", t.name),
                    format!("Δ {}", t.name),
                ] {
                    expected.push((key, unit.into()));
                }
                expected.push((format!("slope {}", t.name), per(unit)));
            }
            let r = view.readout(&plot, &traces);
            assert_eq!(r.len(), expected.len(), "every line checked: {r:?}");
            for (key, unit) in expected {
                let value = value_of(&r, &key);
                // The inverse of a frequency difference is written as "… 1/Hz".
                let ok = if unit == "1/Hz" {
                    value.ends_with(" 1/Hz")
                } else {
                    has_unit(&value, &unit)
                };
                assert!(ok, "{key}: {value:?} should be in {unit:?}");
            }
        }
    }
}
