//! The oscilloscope-style plot pane with X and Y cursors (FR-034 to FR-040).

use std::sync::Arc;

use eframe::egui::{self, Color32, Key, RichText, Ui};
use egui_plot::{
    AxisHints, HLine, HPlacement, Legend, Line, Plot, PlotPoints, PlotTransform, VLine,
};
use rigelspice_core::measure::{
    AxisScale, decimate_min_max, deltas, interpolate, to_db, to_phase_deg,
};
use rigelspice_core::sim::{AnalysisKind, PlotData, Quantity, ResultSet, VectorData};
use rigelspice_core::units::format_engineering;

/// How AC data is shown.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum AcMode {
    /// Magnitude in dB.
    #[default]
    MagDb,
    /// Phase in degrees.
    Phase,
    /// Both.
    Both,
}

/// Which cursor is being dragged.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum CursorRef {
    X(usize),
    Y(usize),
}

/// Plot pane state kept across frames and runs.
#[derive(Clone, Debug, Default)]
pub struct PlotView {
    /// Index of the plot shown (for multi-plot results).
    pub plot_index: usize,
    /// Selected vector names.
    pub selected: Vec<String>,
    /// AC display mode.
    pub ac_mode: AcMode,
    /// X cursor positions in plot coordinates.
    pub x_cursors: [Option<f64>; 2],
    /// Y cursor positions.
    pub y_cursors: [Option<f64>; 2],
    reset: bool,
    dragging: Option<CursorRef>,
    last_transform: Option<PlotTransform>,
    last_x_range: Option<(f64, f64)>,
    generation: u64,
    builds: u64,
    x_cache: Option<((u64, usize), Arc<PlotX>)>,
    trace_cache: Option<Arc<TraceCache>>,
    points_cache: Option<Arc<PointsCache>>,
}

/// Inputs that determine the traces.
#[derive(Clone, Debug, PartialEq)]
struct TraceKey {
    generation: u64,
    plot_index: usize,
    selected: Vec<String>,
    ac_mode: AcMode,
}

/// Traces, their overviews and axis assignment, rebuilt only when the [`TraceKey`] changes, so
/// that large results (millions of points) are not copied on every frame.
#[derive(Debug)]
pub struct TraceCache {
    key: TraceKey,
    /// Distinct for every rebuild; keys the decimated points.
    id: u64,
    /// The traces.
    pub traces: Vec<Trace>,
    /// Per trace: a min/max overview (x, y) for traces larger than [`OVERVIEW_THRESHOLD`], else
    /// empty.
    overviews: Vec<(Vec<f64>, Vec<f64>)>,
    /// Primary unit and optional secondary axis.
    pub axes: (&'static str, Option<(&'static str, AxisMap)>),
}

/// Decimated points for the visible range, rebuilt only when the range or width changes.
#[derive(Debug)]
struct PointsCache {
    traces: u64,
    range: Option<[u64; 2]>,
    columns: usize,
    points: Vec<Vec<[f64; 2]>>,
}

/// X values of a plot in plot coordinates, shared by all its traces.
#[derive(Debug)]
pub struct PlotX {
    /// X values that have a plot coordinate.
    pub xs: Arc<Vec<f64>>,
    /// Which original points were kept; `None` when all were (the common case).
    pub keep: Option<Vec<bool>>,
}

/// Computes the X values of a plot: the scale itself on a linear axis; log10 of the positive
/// values on a log axis.
pub fn plot_x(plot: &PlotData) -> PlotX {
    let raw = plot.scale.data.real_parts();
    match axis_scale(plot) {
        AxisScale::Linear => PlotX {
            xs: Arc::new(raw),
            keep: None,
        },
        scale @ AxisScale::Log10 => {
            let keep: Vec<bool> = raw.iter().map(|&x| scale.to_plot(x).is_some()).collect();
            let xs = raw.iter().filter_map(|&x| scale.to_plot(x)).collect();
            PlotX {
                xs: Arc::new(xs),
                keep: (!keep.iter().all(|k| *k)).then_some(keep),
            }
        }
    }
}

/// Traces with more points than this get a min/max overview for fast redrawing.
pub const OVERVIEW_THRESHOLD: usize = 200_000;
/// Number of overview columns (each keeps a minimum and a maximum).
const OVERVIEW_COLUMNS: usize = 50_000;

/// Decimates one trace for `range`, using the overview when it still has enough detail.
fn decimate_trace(
    t: &Trace,
    overview: &(Vec<f64>, Vec<f64>),
    range: (f64, f64),
    columns: usize,
) -> Vec<[f64; 2]> {
    let (ox, oy) = overview;
    if !ox.is_empty() {
        let (lo, hi) = (range.0.min(range.1), range.0.max(range.1));
        let visible = ox.partition_point(|&v| v <= hi) - ox.partition_point(|&v| v < lo);
        if visible >= 2 * columns {
            return decimate_min_max(ox, oy, range, columns);
        }
    }
    decimate_min_max(&t.xs, &t.ys, range, columns)
}

/// A plotted series in plot coordinates.
#[derive(Clone, Debug, PartialEq)]
pub struct Trace {
    /// Legend name.
    pub name: String,
    /// Unit of the y values.
    pub unit: &'static str,
    /// X values in plot coordinates (log10 for AC), shared by every trace of a plot.
    pub xs: Arc<Vec<f64>>,
    /// Y values.
    pub ys: Vec<f64>,
}

const COLORS: [Color32; 8] = [
    Color32::from_rgb(80, 200, 120),
    Color32::from_rgb(240, 200, 60),
    Color32::from_rgb(90, 160, 255),
    Color32::from_rgb(240, 90, 90),
    Color32::from_rgb(200, 120, 255),
    Color32::from_rgb(60, 220, 220),
    Color32::from_rgb(255, 150, 60),
    Color32::from_rgb(200, 200, 200),
];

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

/// The primary unit, and for traces of another unit, the secondary unit and its map onto the
/// primary axis. Voltages always take the left (primary) axis when present, as in LTspice, so
/// currents go to the right; otherwise the first trace's unit is primary. Traces of a third unit
/// share the secondary axis.
pub fn secondary_axis(traces: &[Trace]) -> (&'static str, Option<(&'static str, AxisMap)>) {
    let Some(first) = traces.first().map(|t| t.unit) else {
        return ("", None);
    };
    let primary = if traces.iter().any(|t| t.unit == "V") {
        "V"
    } else {
        first
    };
    let (p, s): (Vec<&Trace>, Vec<&Trace>) = traces.iter().partition(|t| t.unit == primary);
    let Some(secondary_unit) = s.first().map(|t| t.unit) else {
        return (primary, None);
    };
    match (value_range(&p), value_range(&s)) {
        (Some(pr), Some(sr)) => (primary, Some((secondary_unit, AxisMap::new(pr, sr)))),
        _ => (primary, None),
    }
}

/// Returns the X axis scale of a plot.
pub fn axis_scale(plot: &PlotData) -> AxisScale {
    if plot.analysis == AnalysisKind::Ac {
        AxisScale::Log10
    } else {
        AxisScale::Linear
    }
}

impl PlotView {
    /// Updates the state for new results: keeps the selection of names that still exist (spec
    /// scenario 4.6) and selects the first voltage when nothing remains selected.
    pub fn on_new_results(&mut self, results: &ResultSet) {
        self.generation += 1;
        self.x_cache = None;
        self.trace_cache = None;
        self.points_cache = None;
        if self.plot_index >= results.plots.len() {
            self.plot_index = 0;
        }
        let names: Vec<&str> = results
            .plots
            .iter()
            .flat_map(|p| p.vectors.iter().map(|v| v.name.as_str()))
            .collect();
        self.selected
            .retain(|s| names.iter().any(|n| n.eq_ignore_ascii_case(s)));
        if self.selected.is_empty()
            && let Some(plot) = results.plots.get(self.plot_index)
        {
            let first = plot
                .vectors
                .iter()
                .find(|v| v.quantity == Quantity::Voltage)
                .or(plot.vectors.first());
            if let Some(v) = first {
                self.selected.push(v.name.clone());
            }
        }
        self.reset = true;
        self.last_x_range = None;
    }

    /// Returns the traces of the selected vectors, rebuilding them only when the results,
    /// selection, plot or AC mode changed.
    pub fn cached_traces(&mut self, plot: &PlotData) -> Arc<TraceCache> {
        let key = TraceKey {
            generation: self.generation,
            plot_index: self.plot_index,
            selected: self.selected.clone(),
            ac_mode: self.ac_mode,
        };
        if let Some(cache) = &self.trace_cache
            && cache.key == key
        {
            return Arc::clone(cache);
        }
        let x_key = (self.generation, self.plot_index);
        let x = match &self.x_cache {
            Some((k, x)) if *k == x_key => Arc::clone(x),
            _ => {
                let x = Arc::new(plot_x(plot));
                self.x_cache = Some((x_key, Arc::clone(&x)));
                x
            }
        };
        let traces = self.build_traces(plot, &x);
        let overviews = traces
            .iter()
            .map(|t| {
                if t.xs.len() > OVERVIEW_THRESHOLD {
                    let range = (t.xs[0], t.xs[t.xs.len() - 1]);
                    decimate_min_max(&t.xs, &t.ys, range, OVERVIEW_COLUMNS)
                        .into_iter()
                        .map(|[x, y]| (x, y))
                        .unzip()
                } else {
                    (Vec::new(), Vec::new())
                }
            })
            .collect();
        let axes = secondary_axis(&traces);
        self.builds += 1;
        let cache = Arc::new(TraceCache {
            key,
            id: self.builds,
            traces,
            overviews,
            axes,
        });
        self.trace_cache = Some(Arc::clone(&cache));
        self.points_cache = None;
        cache
    }

    /// Decimated points of every trace for the visible range and width, cached between frames.
    fn decimated(&mut self, cache: &TraceCache, columns: usize) -> Vec<Vec<[f64; 2]>> {
        let range_bits = self.last_x_range.map(|(a, b)| [a.to_bits(), b.to_bits()]);
        let id = cache.id;
        if let Some(p) = &self.points_cache
            && p.traces == id
            && p.range == range_bits
            && p.columns == columns
        {
            return p.points.clone();
        }
        let points: Vec<Vec<[f64; 2]>> = cache
            .traces
            .iter()
            .zip(&cache.overviews)
            .map(|(t, overview)| {
                let range = self.last_x_range.unwrap_or((
                    t.xs.first().copied().unwrap_or(0.0),
                    t.xs.last().copied().unwrap_or(0.0),
                ));
                decimate_trace(t, overview, range, columns)
            })
            .collect();
        self.points_cache = Some(Arc::new(PointsCache {
            traces: id,
            range: range_bits,
            columns,
            points: points.clone(),
        }));
        points
    }

    /// Computes the traces of the selected vectors.
    pub fn traces(&self, plot: &PlotData) -> Vec<Trace> {
        self.build_traces(plot, &plot_x(plot))
    }

    fn build_traces(&self, plot: &PlotData, x: &PlotX) -> Vec<Trace> {
        let (xs, mask) = (&x.xs, x.keep.as_deref());
        let keep = |i: usize| mask.is_none_or(|m| m[i]);
        let select = |values: &[f64]| -> Vec<f64> {
            match mask {
                None => values.to_vec(),
                Some(_) => values
                    .iter()
                    .enumerate()
                    .filter(|(i, _)| keep(*i))
                    .map(|(_, v)| *v)
                    .collect(),
            }
        };
        let mut out = Vec::new();
        for v in &plot.vectors {
            if !self
                .selected
                .iter()
                .any(|s| s.eq_ignore_ascii_case(&v.name))
            {
                continue;
            }
            match &v.data {
                VectorData::Real(ys) => out.push(Trace {
                    name: v.name.clone(),
                    unit: v.quantity.unit(),
                    xs: Arc::clone(xs),
                    ys: select(ys),
                }),
                VectorData::Complex(values) => {
                    let kept: Vec<_> = values
                        .iter()
                        .enumerate()
                        .filter(|(i, _)| keep(*i))
                        .map(|(_, c)| *c)
                        .collect();
                    if matches!(self.ac_mode, AcMode::MagDb | AcMode::Both) {
                        out.push(Trace {
                            name: format!("{} dB", v.name),
                            unit: "dB",
                            xs: Arc::clone(xs),
                            ys: kept.iter().map(|&c| to_db(c)).collect(),
                        });
                    }
                    if matches!(self.ac_mode, AcMode::Phase | AcMode::Both) {
                        out.push(Trace {
                            name: format!("{} phase", v.name),
                            unit: "°",
                            xs: Arc::clone(xs),
                            ys: kept.iter().map(|&c| to_phase_deg(c)).collect(),
                        });
                    }
                }
            }
        }
        out
    }

    /// Readout lines for the current cursors: X1, X2, ΔX, 1/ΔX, each trace at X1/X2, Y1, Y2, ΔY.
    pub fn readout(&self, plot: &PlotData, traces: &[Trace]) -> Vec<(String, String)> {
        let scale = axis_scale(plot);
        let x_unit = plot.scale.quantity.unit();
        let fmt = |v: Option<f64>, unit: &str| {
            v.map_or_else(|| "no data".to_owned(), |v| format_engineering(v, unit))
        };
        let real_x: Vec<Option<f64>> = self
            .x_cursors
            .iter()
            .map(|c| c.map(|x| scale.to_real(x)))
            .collect();
        let d = deltas(real_x[0], real_x[1], self.y_cursors[0], self.y_cursors[1]);
        let y_unit = traces.first().map_or("", |t| t.unit);
        let mut lines = Vec::new();
        for (i, (cursor, real)) in self.x_cursors.iter().zip(&real_x).enumerate() {
            if cursor.is_none() {
                continue;
            }
            lines.push((format!("X{}", i + 1), fmt(*real, x_unit)));
            for t in traces {
                let value = cursor.and_then(|x| interpolate(&t.xs, &t.ys, x));
                lines.push((format!("  {} @X{}", t.name, i + 1), fmt(value, t.unit)));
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
        for (i, y) in self.y_cursors.iter().enumerate() {
            if y.is_some() {
                lines.push((format!("Y{}", i + 1), fmt(*y, y_unit)));
            }
        }
        if self.y_cursors.iter().all(Option::is_some) {
            lines.push(("ΔY".to_owned(), fmt(d.delta_y, y_unit)));
        }
        lines
    }

    /// Places a cursor at a plot coordinate.
    pub fn place_x(&mut self, index: usize, x: f64) {
        self.x_cursors[index] = Some(x);
    }

    /// Places a Y cursor.
    pub fn place_y(&mut self, index: usize, y: f64) {
        self.y_cursors[index] = Some(y);
    }

    fn near_cursor(&self, pointer: egui::Pos2) -> Option<CursorRef> {
        let t = self.last_transform?;
        for (i, c) in self.x_cursors.iter().enumerate() {
            if let Some(x) = c
                && (t.position_from_point_x(*x) - pointer.x).abs() < 6.0
            {
                return Some(CursorRef::X(i));
            }
        }
        for (i, c) in self.y_cursors.iter().enumerate() {
            if let Some(y) = c
                && (t.position_from_point_y(*y) - pointer.y).abs() < 6.0
            {
                return Some(CursorRef::Y(i));
            }
        }
        None
    }
}

fn x_label(plot: &PlotData) -> String {
    match plot.scale.quantity {
        Quantity::Time => "time (s)".to_owned(),
        Quantity::Frequency => "frequency (Hz)".to_owned(),
        _ => format!("{} ({})", plot.scale.name, plot.scale.quantity.unit()),
    }
}

/// Shows the plot pane.
pub fn show(ui: &mut Ui, results: Option<&ResultSet>, view: &mut PlotView) {
    let Some(results) = results.filter(|r| !r.plots.is_empty()) else {
        ui.centered_and_justified(|ui| {
            ui.label("Run a simulation to see results.");
        });
        return;
    };
    if view.plot_index >= results.plots.len() {
        view.plot_index = 0;
    }

    // Header.
    ui.horizontal_wrapped(|ui| {
        if results.plots.len() > 1 {
            egui::ComboBox::from_id_salt("plot_select")
                .selected_text(&results.plots[view.plot_index].name)
                .show_ui(ui, |ui| {
                    for (i, p) in results.plots.iter().enumerate() {
                        if ui
                            .selectable_value(&mut view.plot_index, i, &p.name)
                            .changed()
                        {
                            view.reset = true;
                            view.last_x_range = None;
                        }
                    }
                });
        }
        let plot = &results.plots[view.plot_index];
        if is_operating_point(plot) {
            // A single point per signal: no signal selection, view or cursors (FR-036).
            return;
        }
        for (i, v) in plot.vectors.iter().enumerate() {
            let mut on = view
                .selected
                .iter()
                .any(|s| s.eq_ignore_ascii_case(&v.name));
            let color = COLORS[i % COLORS.len()];
            if ui
                .checkbox(&mut on, RichText::new(&v.name).color(color))
                .changed()
            {
                if on {
                    view.selected.push(v.name.clone());
                } else {
                    view.selected.retain(|s| !s.eq_ignore_ascii_case(&v.name));
                }
                view.reset = true;
            }
        }
        if plot.analysis == AnalysisKind::Ac {
            ui.separator();
            ui.selectable_value(&mut view.ac_mode, AcMode::MagDb, "dB");
            ui.selectable_value(&mut view.ac_mode, AcMode::Phase, "Phase");
            ui.selectable_value(&mut view.ac_mode, AcMode::Both, "Both");
        }
        ui.separator();
        if ui.button("Reset view").clicked() {
            view.reset = true;
            view.last_x_range = None;
        }
        if ui.button("Clear cursors").clicked() {
            view.x_cursors = [None; 2];
            view.y_cursors = [None; 2];
        }
        if let Some(t) = view.last_transform {
            let b = t.bounds();
            let cx = (b.min()[0] + b.max()[0]) / 2.0;
            let cy = (b.min()[1] + b.max()[1]) / 2.0;
            let w = b.max()[0] - b.min()[0];
            let h = b.max()[1] - b.min()[1];
            if ui
                .button("X1")
                .on_hover_text("Place X cursor 1 (key 1)")
                .clicked()
            {
                view.place_x(0, cx - w / 6.0);
            }
            if ui
                .button("X2")
                .on_hover_text("Place X cursor 2 (key 2)")
                .clicked()
            {
                view.place_x(1, cx + w / 6.0);
            }
            if ui
                .button("Y1")
                .on_hover_text("Place Y cursor 1 (Shift+1)")
                .clicked()
            {
                view.place_y(0, cy - h / 6.0);
            }
            if ui
                .button("Y2")
                .on_hover_text("Place Y cursor 2 (Shift+2)")
                .clicked()
            {
                view.place_y(1, cy + h / 6.0);
            }
        }
    });

    let plot = &results.plots[view.plot_index];
    if is_operating_point(plot) {
        show_operating_point(ui, plot);
        return;
    }
    let cache = view.cached_traces(plot);
    let traces = &cache.traces;
    let readout = view.readout(plot, traces);
    let readout_width = readout_width(&readout);
    let side_by_side = !readout.is_empty() && ui.available_width() > 2.5 * readout_width;
    if side_by_side {
        let height = ui.available_height().max(80.0);
        ui.horizontal_top(|ui| {
            let width = (ui.available_width() - readout_width - 8.0).max(100.0);
            ui.vertical(|ui| {
                ui.set_width(width);
                draw_plot(ui, view, plot, &cache, width, height);
            });
            ui.vertical(|ui| show_readout(ui, &readout, height));
        });
    } else {
        let readout_height = if readout.is_empty() {
            0.0
        } else {
            (ui.available_height() * 0.35).min(readout.len() as f32 * 18.0 + 8.0)
        };
        let height = (ui.available_height() - readout_height).max(80.0);
        let width = ui.available_width().max(100.0);
        draw_plot(ui, view, plot, &cache, width, height);
        if !readout.is_empty() {
            show_readout(ui, &readout, readout_height);
        }
    }
}

/// Draws the traces and cursors and handles cursor placement and dragging.
fn draw_plot(
    ui: &mut Ui,
    view: &mut PlotView,
    plot: &PlotData,
    cache: &TraceCache,
    width: f32,
    height: f32,
) {
    let traces = &cache.traces;
    let scale = axis_scale(plot);
    let columns = width as usize;
    let pointer = ui.ctx().pointer_hover_pos();
    let near = pointer.and_then(|p| view.near_cursor(p));
    let allow_drag = near.is_none() && view.dragging.is_none();
    let (y_unit, secondary) = cache.axes;
    let mut plot_widget = Plot::new("results_plot")
        .legend(Legend::default())
        .height(height)
        .width(width)
        .x_axis_label(x_label(plot))
        .allow_drag(allow_drag)
        .allow_double_click_reset(true);
    plot_widget = match secondary {
        None => plot_widget.y_axis_label(y_unit),
        Some((unit, map)) => plot_widget.custom_y_axes(vec![
            AxisHints::new_y().label(y_unit),
            AxisHints::new_y()
                .label(format!("{unit} (right axis)"))
                .placement(HPlacement::Right)
                .min_thickness(72.0)
                .formatter(move |mark, range| {
                    format_engineering(map.tick_value(mark.value, range), "")
                }),
        ]),
    };
    if scale == AxisScale::Log10 {
        plot_widget = plot_widget
            .x_axis_formatter(|mark, _| format_engineering(10f64.powf(mark.value), "Hz"));
    }
    let reset = std::mem::take(&mut view.reset);
    let decimated = view.decimated(cache, columns);
    let cursors_x = view.x_cursors;
    let cursors_y = view.y_cursors;
    let plotted: Vec<(String, Vec<[f64; 2]>, Color32)> = traces
        .iter()
        .zip(decimated)
        .enumerate()
        .map(|(i, (t, mut points))| {
            let color = plot
                .vectors
                .iter()
                .position(|v| t.name.starts_with(&v.name))
                .map_or(COLORS[i % COLORS.len()], |k| COLORS[k % COLORS.len()]);
            let mut name = t.name.clone();
            if let Some((_, map)) = secondary.filter(|_| t.unit != y_unit) {
                for p in &mut points {
                    p[1] = map.to_primary(p[1]);
                }
                name.push_str(" (right)");
            }
            (name, points, color)
        })
        .collect();
    let response = plot_widget.show(ui, move |pui| {
        if reset {
            pui.set_auto_bounds(true);
        }
        for (name, points, color) in plotted {
            pui.line(
                Line::new(name, PlotPoints::new(points))
                    .color(color)
                    .width(1.5),
            );
        }
        let cursor_color = Color32::from_rgb(255, 255, 255).gamma_multiply(0.8);
        for (i, x) in cursors_x.iter().enumerate() {
            if let Some(x) = x {
                pui.add(
                    VLine::new(format!("X{}", i + 1), *x)
                        .color(cursor_color)
                        .allow_hover(false),
                );
            }
        }
        for (i, y) in cursors_y.iter().enumerate() {
            if let Some(y) = y {
                pui.add(
                    HLine::new(format!("Y{}", i + 1), *y)
                        .color(cursor_color)
                        .allow_hover(false),
                );
            }
        }
        (pui.pointer_coordinate(), pui.plot_bounds())
    });
    let (pointer_coord, bounds) = response.inner;
    view.last_transform = Some(response.transform);
    view.last_x_range = Some((bounds.min()[0], bounds.max()[0]));

    // Cursor placement with keys 1/2 and Shift+1/2.
    if response.response.hovered()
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
                    view.place_y(index, pc.y);
                } else {
                    view.place_x(index, pc.x);
                }
            }
        }
    }
    // Cursor dragging.
    let r = &response.response;
    if r.drag_started() {
        view.dragging = pointer.and_then(|p| view.near_cursor(p));
    }
    if let (Some(which), Some(p)) = (view.dragging, r.interact_pointer_pos()) {
        let v = response.transform.value_from_position(p);
        match which {
            CursorRef::X(i) => view.x_cursors[i] = Some(v.x),
            CursorRef::Y(i) => view.y_cursors[i] = Some(v.y),
        }
    }
    if r.drag_stopped() {
        view.dragging = None;
    }
}

/// Width of the readout column, estimated from its longest key and value so that no value is
/// cut off.
fn readout_width(readout: &[(String, String)]) -> f32 {
    const CHAR_WIDTH: f32 = 8.0;
    let key = readout
        .iter()
        .map(|(k, _)| k.chars().count())
        .max()
        .unwrap_or(0);
    let value = readout
        .iter()
        .map(|(_, v)| v.chars().count())
        .max()
        .unwrap_or(0);
    ((key + value) as f32 * CHAR_WIDTH + 40.0).clamp(200.0, 480.0)
}

fn show_readout(ui: &mut Ui, readout: &[(String, String)], max_height: f32) {
    egui::ScrollArea::both()
        .id_salt("readout")
        .max_height(max_height)
        .show(ui, |ui| {
            egui::Grid::new("readout_grid")
                .num_columns(2)
                .striped(true)
                .show(ui, |ui| {
                    for (k, v) in readout {
                        ui.monospace(k);
                        ui.monospace(v);
                        ui.end_row();
                    }
                });
        });
}

/// An operating-point result: one value per signal, shown as a table.
pub fn is_operating_point(plot: &PlotData) -> bool {
    plot.analysis == AnalysisKind::Op || plot.scale.data.len() <= 1
}

/// Every vector of an operating-point plot, including the first one, which ngspice stores as the
/// plot's scale.
pub fn operating_point_rows(plot: &PlotData) -> Vec<(String, String)> {
    std::iter::once(&plot.scale)
        .chain(&plot.vectors)
        .map(|v| {
            let value = match &v.data {
                VectorData::Real(d) => d.first().map(|x| format_engineering(*x, v.quantity.unit())),
                VectorData::Complex(d) => d
                    .first()
                    .map(|c| format_engineering(c.abs(), v.quantity.unit())),
            };
            (
                v.name.clone(),
                value.unwrap_or_else(|| "no data".to_owned()),
            )
        })
        .collect()
}

fn show_operating_point(ui: &mut Ui, plot: &PlotData) {
    ui.label(RichText::new(&plot.name).strong());
    egui::ScrollArea::vertical()
        .id_salt("op_table")
        .show(ui, |ui| {
            egui::Grid::new("op_grid")
                .num_columns(2)
                .striped(true)
                .show(ui, |ui| {
                    for (name, value) in operating_point_rows(plot) {
                        ui.monospace(name);
                        ui.monospace(value);
                        ui.end_row();
                    }
                });
        });
}

#[cfg(test)]
mod tests {
    use super::*;
    use rigelspice_core::sim::{Complex64, Vector};

    fn tran() -> PlotData {
        PlotData {
            name: "Transient Analysis".into(),
            analysis: AnalysisKind::Transient,
            scale: Vector {
                name: "time".into(),
                quantity: Quantity::Time,
                data: VectorData::Real(vec![0.0, 1e-3, 2e-3]),
            },
            vectors: vec![
                Vector {
                    name: "v(out)".into(),
                    quantity: Quantity::Voltage,
                    data: VectorData::Real(vec![0.0, 0.5, 1.0]),
                },
                Vector {
                    name: "i(v1)".into(),
                    quantity: Quantity::Current,
                    data: VectorData::Real(vec![1.0, 0.5, 0.0]),
                },
            ],
        }
    }

    #[test]
    fn selection_kept_across_runs_and_defaults_to_first_voltage() {
        let mut view = PlotView::default();
        let rs = ResultSet {
            plots: vec![tran()],
        };
        view.on_new_results(&rs);
        assert_eq!(view.selected, ["v(out)"]);
        view.selected.push("i(v1)".into());
        view.selected.push("v(gone)".into());
        view.on_new_results(&rs);
        assert_eq!(view.selected, ["v(out)", "i(v1)"]);
    }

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
    fn operating_point_rows_include_the_first_vector() {
        let op = PlotData {
            name: "Operating Point".into(),
            analysis: AnalysisKind::Op,
            scale: Vector {
                name: "v(in)".into(),
                quantity: Quantity::Voltage,
                data: VectorData::Real(vec![1.0]),
            },
            vectors: vec![Vector {
                name: "i(v1)".into(),
                quantity: Quantity::Current,
                data: VectorData::Real(vec![-0.001]),
            }],
        };
        assert!(is_operating_point(&op));
        assert_eq!(
            operating_point_rows(&op),
            vec![
                ("v(in)".to_owned(), "1 V".to_owned()),
                ("i(v1)".to_owned(), "-1 mA".to_owned()),
            ]
        );
    }

    #[test]
    fn readout_column_fits_its_longest_line() {
        let short = vec![("X1".to_owned(), "1 ms".to_owned())];
        assert_eq!(readout_width(&short), 200.0);
        let long = vec![("  v(out) @X1".to_owned(), "-1.333 mA".to_owned())];
        assert!(readout_width(&long) >= 21.0 * 8.0);
    }

    #[test]
    fn currents_get_a_secondary_axis() {
        let view = PlotView {
            selected: vec!["v(out)".into(), "i(v1)".into()],
            ..PlotView::default()
        };
        let traces = view.traces(&tran());
        let (primary, secondary) = secondary_axis(&traces);
        assert_eq!(primary, "V");
        let (unit, map) = secondary.expect("current on its own axis");
        assert_eq!(unit, "A");
        // i(v1) spans 0..1 A here and v(out) 0..1 V; a -1 mA..0 current maps onto 0..1 V.
        let m = AxisMap::new((0.0, 1.0), (-1e-3, 0.0));
        assert!((m.to_primary(-1e-3) - 0.0).abs() < 1e-12);
        assert!((m.to_primary(0.0) - 1.0).abs() < 1e-12);
        assert!((m.to_secondary(0.5) + 0.5e-3).abs() < 1e-15);
        // In tran(), i(v1) spans 0..1 A and v(out) 0..1 V, so the map is the identity.
        assert!((map.to_primary(0.5) - 0.5).abs() < 1e-12);
        // Same unit: no secondary axis.
        let only_v = PlotView {
            selected: vec!["v(out)".into()],
            ..PlotView::default()
        };
        assert!(secondary_axis(&only_v.traces(&tran())).1.is_none());
    }

    #[test]
    fn voltages_take_the_left_axis_even_when_a_current_comes_first() {
        // Regression: with a current first in the list, voltages went to the right axis.
        let view = PlotView {
            selected: vec!["i(v1)".into(), "v(out)".into()],
            ..PlotView::default()
        };
        let mut plot = tran();
        plot.vectors.reverse();
        let traces = view.traces(&plot);
        assert_eq!(traces[0].unit, "A");
        let (primary, secondary) = secondary_axis(&traces);
        assert_eq!(primary, "V");
        assert_eq!(secondary.map(|(u, _)| u), Some("A"));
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

    /// A transient plot with `n` points: a ramp on v(out) and its negative on i(v1).
    fn big(n: usize) -> PlotData {
        let t: Vec<f64> = (0..n).map(|i| i as f64).collect();
        PlotData {
            name: "Transient Analysis".into(),
            analysis: AnalysisKind::Transient,
            scale: Vector {
                name: "time".into(),
                quantity: Quantity::Time,
                data: VectorData::Real(t.clone()),
            },
            vectors: vec![
                Vector {
                    name: "v(out)".into(),
                    quantity: Quantity::Voltage,
                    data: VectorData::Real(t.iter().map(|x| x / n as f64).collect()),
                },
                Vector {
                    name: "i(v1)".into(),
                    quantity: Quantity::Current,
                    data: VectorData::Real(t.iter().map(|x| -x / n as f64).collect()),
                },
            ],
        }
    }

    #[test]
    fn traces_are_rebuilt_only_when_their_inputs_change() {
        // Regression: traces of large results were rebuilt on every frame, which made the UI
        // crawl with a 10 s transient (10 million points).
        let plot = big(1000);
        let mut view = PlotView::default();
        view.on_new_results(&ResultSet {
            plots: vec![plot.clone()],
        });
        let a = view.cached_traces(&plot);
        let b = view.cached_traces(&plot);
        assert!(Arc::ptr_eq(&a, &b), "same inputs reuse the cache");
        view.selected.push("i(v1)".into());
        let c = view.cached_traces(&plot);
        assert!(!Arc::ptr_eq(&a, &c), "selection change rebuilds");
        assert_eq!(c.traces.len(), 2);
        assert!(
            Arc::ptr_eq(&c.traces[0].xs, &c.traces[1].xs),
            "X values are shared"
        );
        view.on_new_results(&ResultSet {
            plots: vec![plot.clone()],
        });
        let d = view.cached_traces(&plot);
        assert!(!Arc::ptr_eq(&c, &d), "new results rebuild");
    }

    #[test]
    fn large_traces_draw_from_the_overview_without_losing_extrema() {
        let mut plot = big(OVERVIEW_THRESHOLD * 2);
        if let VectorData::Real(ys) = &mut plot.vectors[0].data {
            ys[123_457] = 50.0;
        }
        let mut view = PlotView::default();
        view.on_new_results(&ResultSet {
            plots: vec![plot.clone()],
        });
        let cache = view.cached_traces(&plot);
        assert!(
            !cache.overviews[0].0.is_empty(),
            "overview built for a large trace"
        );
        let points = view.decimated(&cache, 1000);
        assert!(points[0].len() <= 2 * 1000 + 2);
        assert!(points[0].iter().any(|p| p[1] == 50.0), "spike kept");
        // Same range and width: served from the points cache.
        assert_eq!(view.decimated(&cache, 1000), points);
    }

    #[test]
    fn ac_traces_use_log_axis_and_modes() {
        let plot = PlotData {
            name: "AC Analysis".into(),
            analysis: AnalysisKind::Ac,
            scale: Vector {
                name: "frequency".into(),
                quantity: Quantity::Frequency,
                data: VectorData::Complex(vec![
                    Complex64::new(10.0, 0.0),
                    Complex64::new(100.0, 0.0),
                ]),
            },
            vectors: vec![Vector {
                name: "v(out)".into(),
                quantity: Quantity::Voltage,
                data: VectorData::Complex(vec![Complex64::new(1.0, 0.0), Complex64::new(0.0, 0.1)]),
            }],
        };
        let mut view = PlotView {
            selected: vec!["v(out)".into()],
            ac_mode: AcMode::Both,
            ..PlotView::default()
        };
        let traces = view.traces(&plot);
        assert_eq!(traces.len(), 2);
        assert_eq!(*traces[0].xs, vec![1.0, 2.0]);
        assert!((traces[0].ys[1] + 20.0).abs() < 1e-9);
        assert!((traces[1].ys[1] - 90.0).abs() < 1e-9);
        view.place_x(0, 2.0);
        view.place_x(1, 3.0);
        let r = view.readout(&plot, &traces);
        assert!(r.iter().any(|(k, v)| k == "ΔX" && v == "900 Hz"));
    }
}
