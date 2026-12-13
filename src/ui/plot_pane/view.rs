//! The state of the plot pane and the rules by which it changes.

use std::collections::{BTreeMap, HashMap};
use std::sync::Arc;

use eframe::egui::{Color32, Rect};
use egui_plot::PlotTransform;
use rigelspice_core::measure::{Feature, Unavailable};
use rigelspice_core::signal::selection::Selection;
use rigelspice_core::signal::unit::Unit;
use rigelspice_core::signal::unlabeled::HiddenSignals;
use rigelspice_core::sim::{AnalysisKind, PlotData, Quantity, ResultSet};

use super::ac::{AcMode, AcQuantity, PhaseUnit};
use super::axes::{
    AxisAssignment, Placement, PlotBuild, PlotKey, PlotSlot, RightView, Side, YCursor, build_plots,
    retain_on_panes,
};
use super::cursors::{CursorRef, XCursor};
use super::export::ExportRequest;
use super::math::MathSignal;
use super::math_dialog::MathDialog;
use super::measurements::{MeasureKey, MeasuredSignal, Measurements};
use super::plot_names::Renaming;
use super::spectrum_view::SpectrumView;
use super::traces::{PlotX, PointsCache, Trace, TraceCache, axis_scale};

/// How the signals of different units are arranged.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Layout {
    /// One plot with a left and a right axis.
    #[default]
    Combined,
    /// A plot for each unit, one above the other, sharing the X axis.
    Stacked,
}

/// What the pane shows of a transient result.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Mode {
    /// The signals against time.
    #[default]
    Waveform,
    /// Their amplitude spectrum.
    Spectrum,
}

/// One plot of the pane as last drawn.
#[derive(Clone, Copy, Debug)]
pub struct Pane {
    /// Unit of its left axis.
    pub unit: Unit,
    /// Its slot: [`PlotSlot::MAIN`] for the main plot and the plots of the units (spec 026).
    pub slot: PlotSlot,
    /// The mapping between its plot coordinates and screen points.
    pub transform: PlotTransform,
}

/// One plot to draw: its key, traces and axes (spec 026).
#[derive(Clone, Debug, Default)]
pub(super) struct PlotPlan {
    /// How the plot is told apart from the others.
    pub key: PlotKey,
    /// Its traces, as indices into the traces of the cache.
    pub members: Vec<usize>,
    /// The axis of each member.
    pub sides: Vec<Side>,
    /// Its axes.
    pub axes: AxisAssignment,
}

/// Plot pane state kept across frames and runs.
#[derive(Clone, Debug)]
pub struct PlotView {
    /// Index of the plot shown (for multi-plot results).
    pub plot_index: usize,
    /// The displayed signals and their color slots.
    pub selected: Selection,
    /// Whether the signal list is on show. The application clears it before each frame and,
    /// while it is set, keeps the keyboard from the schematic (spec 004, research R3).
    pub signal_list_open: bool,
    /// The text that narrows the signal list; empty each time the list opens.
    pub filter: String,
    /// Set when the signal list has been opened and nothing in it has the focus yet.
    pub(super) list_needs_focus: bool,
    /// AC display mode. [`PlotView::set_ac_mode`] changes it for a plot that is on screen.
    pub ac_mode: AcMode,
    /// The unit of the phases that the AC and spectrum views show.
    pub phase_unit: PhaseUnit,
    /// Whether a spectrum plot (ngspice `fft`/`spec`) has a logarithmic frequency axis, as it
    /// has at first. An AC analysis always has one.
    pub log_frequency: bool,
    /// Set by a change of the AC view: the next drawing fits the Y axes to the new values.
    pub(super) refit_y: bool,
    /// X cursors.
    pub x_cursors: [Option<XCursor>; 2],
    /// Per X cursor, the feature that its previous and next buttons look for.
    pub features: [Feature; 2],
    /// A message for the status bar, to be taken by the application.
    pub message: Option<String>,
    /// Whether the snapping controls are unfolded, to size the readout area.
    pub(super) snap_controls_open: bool,
    /// Y cursors.
    pub y_cursors: [Option<YCursor>; 2],
    /// The plot that the Y cursor buttons act on; the top one until the user chooses another.
    pub(super) selected_plot: Option<PlotKey>,
    /// The names that the user gave to plots.
    pub(super) plot_names: HashMap<PlotKey, String>,
    /// The plot whose name is being edited.
    pub(super) renaming: Option<Renaming>,
    /// What the user asked to export, to be taken by the application.
    pub export_request: Option<ExportRequest>,
    /// Set while a picture of the plot is being taken: what follows the pointer is left out.
    pub(crate) capturing: bool,
    /// The part of the screen that the plots took.
    pub(super) plot_area: Option<Rect>,
    /// What is shown of a transient result (spec 003, FR-030).
    pub mode: Mode,
    /// Settings and cursors of the spectrum view.
    pub spectrum: SpectrumView,
    /// Signals defined by expressions (spec 003, FR-026).
    pub math: Vec<MathSignal>,
    /// The **Math…** dialog, when open.
    pub math_dialog: Option<MathDialog>,
    /// The signals that were taken out of the shown results: voltages of unlabeled nodes and
    /// currents inside subcircuits (spec 011).
    pub(super) hidden: HiddenSignals,
    /// The signals whose traces stand out and are drawn in front: that of the selected meter
    /// and the one pointed at (spec 018).
    pub emphasized: Vec<String>,
    /// The signal whose legend entry the pointer is over; the application reads it every frame.
    pub legend_hover: Option<String>,
    /// The signals of the meters, which are displayed only when the user asks (spec 018).
    pub meter_signals: Vec<String>,
    /// How many times the user changed the displayed signals in the signal list. A probe reads
    /// it to tell a trace it added from one the user chose (spec 028).
    pub hand_edits: u64,
    /// The signal whose row of the signal list the pointer is over; the application reads it
    /// every frame, to show where that signal sits on the drawing (spec 015).
    pub list_hover: Option<String>,
    /// Per plot of the results, what its DC sweep sweeps, when known.
    pub(super) sweep_sources: Vec<Option<String>>,
    /// How signals of different units are arranged (spec 003, FR-024).
    pub layout: Layout,
    /// Zoom of the right axis (spec 003, FR-025).
    pub right_view: RightView,
    /// Zoom of the right axis of each stacked plot (spec 026, FR-011b); the main plot's is
    /// [`PlotView::right_view`].
    pub(super) slot_right_views: BTreeMap<PlotSlot, RightView>,
    /// The units on the right axis of each plot, to forget its zoom when they change.
    pub(super) right_units: BTreeMap<PlotSlot, Vec<Unit>>,
    /// Where the user put signals: the plot and the axis, by signal name (spec 026, FR-010).
    pub(super) placements: BTreeMap<String, Placement>,
    /// The stacked slot of an empty plot made by **New plot**, waiting for a signal (spec 033);
    /// at most one.
    pub(super) pending_slot: Option<PlotSlot>,
    /// The plots of the last frame, from top to bottom.
    pub(super) panes: Vec<Pane>,
    /// A Y range to show in the plot of a unit from the next frame on.
    pub(super) y_request: Option<(PlotKey, (f64, f64))>,
    /// Whether samples are marked when they are far enough apart (spec 003, FR-005).
    pub markers: bool,
    /// The signals whose measurements are shown (spec 003, FR-014).
    pub measured: Vec<MeasuredSignal>,
    /// The two traces whose delay and phase are shown (spec 003, FR-020).
    pub compare: [Option<String>; 2],
    /// The blocks of the last frame, kept while their inputs stay the same.
    pub(super) measure_cache: Vec<(MeasureKey, Measurements)>,
    /// An X range to show from the next frame on.
    pub(super) zoom_request: Option<(f64, f64)>,
    pub(super) reset: bool,
    pub(super) dragging: Option<CursorRef>,
    pub(super) last_transform: Option<PlotTransform>,
    pub(super) last_x_range: Option<(f64, f64)>,
    pub(super) generation: u64,
    pub(super) builds: u64,
    pub(super) x_cache: Option<((u64, usize, bool), Arc<PlotX>)>,
    pub(super) trace_cache: Option<Arc<TraceCache>>,
    pub(super) points_cache: Option<Arc<PointsCache>>,
}

impl Default for PlotView {
    fn default() -> Self {
        Self {
            plot_index: 0,
            selected: Selection::default(),
            signal_list_open: false,
            filter: String::new(),
            list_needs_focus: false,
            ac_mode: AcMode::default(),
            phase_unit: PhaseUnit::default(),
            log_frequency: true,
            refit_y: false,
            x_cursors: [None, None],
            features: [Feature::default(); 2],
            message: None,
            snap_controls_open: false,
            y_cursors: [None; 2],
            selected_plot: None,
            plot_names: HashMap::new(),
            renaming: None,
            export_request: None,
            capturing: false,
            plot_area: None,
            mode: Mode::default(),
            spectrum: SpectrumView::default(),
            math: Vec::new(),
            math_dialog: None,
            hidden: HiddenSignals::default(),
            emphasized: Vec::new(),
            legend_hover: None,
            meter_signals: Vec::new(),
            hand_edits: 0,
            list_hover: None,
            sweep_sources: Vec::new(),
            layout: Layout::default(),
            right_view: RightView::default(),
            slot_right_views: BTreeMap::new(),
            right_units: BTreeMap::new(),
            placements: BTreeMap::new(),
            pending_slot: None,
            panes: Vec::new(),
            y_request: None,
            markers: true,
            measured: Vec::new(),
            compare: [None, None],
            measure_cache: Vec::new(),
            zoom_request: None,
            reset: false,
            dragging: None,
            last_transform: None,
            last_x_range: None,
            generation: 0,
            builds: 0,
            x_cache: None,
            trace_cache: None,
            points_cache: None,
        }
    }
}

impl PlotView {
    /// Updates the state for new results: keeps the selection of names that still exist (spec
    /// scenario 4.6) and selects the first voltage when nothing remains selected.
    pub fn on_new_results(&mut self, results: &ResultSet) {
        self.generation += 1;
        self.sweep_sources.clear();
        self.hidden = HiddenSignals::default();
        self.math_dialog = None;
        self.x_cache = None;
        self.trace_cache = None;
        self.points_cache = None;
        if self.plot_index >= results.plots.len() {
            self.plot_index = 0;
        }
        // The signals that exist: those of the results, and the math signals, which are kept
        // even while they cannot be calculated.
        let names: Vec<String> = results
            .plots
            .iter()
            .flat_map(|p| p.vectors.iter().map(|v| v.name.clone()))
            .chain(self.math.iter().map(|m| m.name.clone()))
            .collect();
        self.selected
            .retain(|s| names.iter().any(|n| n.eq_ignore_ascii_case(s)));
        // The choices of signals that are gone go with them; the others are kept (spec 026, FR-010).
        self.placements
            .retain(|s, _| names.iter().any(|n| n.eq_ignore_ascii_case(s)));
        // Measurements of signals that are gone are dropped (FR-036), and a comparison that
        // loses either of its signals.
        // A trace is named after its signal, with or without the suffix of an AC quantity. A
        // signal may itself be named like such a trace, so the whole name counts too.
        let is_signal = |name: &str| names.iter().any(|n| n.eq_ignore_ascii_case(name));
        let exists =
            |trace: &str| is_signal(trace) || AcQuantity::strip(trace).is_some_and(is_signal);
        self.measured.retain(|m| exists(&m.signal));
        if self.compare.iter().flatten().any(|trace| !exists(trace)) {
            self.compare = [None, None];
        }
        self.measure_cache.clear();
        if self.selected.is_empty()
            && let Some(plot) = results.plots.get(self.plot_index)
        {
            let meters = &self.meter_signals;
            let offered = || {
                plot.vectors
                    .iter()
                    .filter(|v| !meters.iter().any(|m| m.eq_ignore_ascii_case(&v.name)))
            };
            let first = offered()
                .find(|v| v.quantity == Quantity::Voltage)
                .or_else(|| offered().next());
            if let Some(v) = first {
                self.selected.show(v.name.clone());
            }
        }
        self.reset = true;
        self.zoom_request = None;
        self.last_x_range = None;
    }

    /// Shows the plot of the results at `index`, as the results list of the bottom panel asks.
    /// Choosing the plot already shown changes nothing; another one starts with a fresh view.
    pub fn select_plot(&mut self, index: usize) {
        if self.plot_index == index {
            return;
        }
        self.plot_index = index;
        self.reset = true;
        self.last_x_range = None;
    }

    /// Changes what is shown of AC data. From the next frame on, the Y axes fit the new values,
    /// while the X range on screen stays. Nothing happens when `mode` is already on show.
    pub fn set_ac_mode(&mut self, mode: AcMode) {
        if self.ac_mode == mode {
            return;
        }
        self.ac_mode = mode;
        // Fitting resets both axes, so the X range is asked for again, as `set_layout` does.
        self.zoom_request = self.last_x_range;
        self.refit_y = true;
        self.y_request = None;
        self.reset_right_views();
    }

    /// Changes the unit of the phases. The Y axes fit the new values, as with a new AC view.
    pub fn set_phase_unit(&mut self, unit: PhaseUnit) {
        if self.phase_unit == unit {
            return;
        }
        self.phase_unit = unit;
        self.zoom_request = self.last_x_range;
        self.refit_y = true;
        self.y_request = None;
        self.reset_right_views();
    }

    /// Chooses a logarithmic or a linear frequency axis for a spectrum plot. The X range on
    /// screen is dropped, as it is in the other axis' coordinates.
    pub fn set_log_frequency(&mut self, log: bool) {
        if self.log_frequency == log {
            return;
        }
        self.log_frequency = log;
        self.x_cursors = [None, None];
        self.last_x_range = None;
        self.zoom_request = None;
        self.refit_y = true;
        self.y_request = None;
    }

    /// How many times new results have come; a cache of something built from them is stale when
    /// this changes.
    pub fn generation(&self) -> u64 {
        self.generation
    }

    /// The signals that are taken out of the results and not offered.
    pub fn hidden(&self) -> &HiddenSignals {
        &self.hidden
    }

    /// Tells which signals were taken out of the results, so that math can say why it refuses
    /// them and the operating-point table leaves them out. Call after
    /// [`PlotView::on_new_results`].
    pub fn set_hidden(&mut self, hidden: HiddenSignals) {
        self.hidden = hidden;
    }

    /// Fits the plot again from the next frame on, as after a change of the displayed signals.
    pub(crate) fn refit(&mut self) {
        self.reset = true;
    }

    /// The color of the trace of `signal` in the theme in use, when it is displayed.
    pub fn trace_color(&self, signal: &str, dark_mode: bool) -> Option<Color32> {
        self.selected
            .slot(signal)
            .map(|slot| super::palette::color(slot, dark_mode))
    }

    /// Shows the X range from `lo` to `hi`, in plot coordinates, from the next frame on. Nothing
    /// happens unless both are finite and `lo` is below `hi`.
    pub fn zoom_x(&mut self, lo: f64, hi: f64) {
        if lo.is_finite() && hi.is_finite() && lo < hi {
            self.zoom_request = Some((lo, hi));
        }
    }

    /// The range that measurements apply to, in real X values: between the two X cursors when
    /// both are placed, otherwise the visible X range.
    ///
    /// # Errors
    ///
    /// [`Unavailable::NoData`] when a cursor is missing and no plot has been drawn yet.
    pub fn measurement_window(&self, plot: &PlotData) -> Result<(f64, f64), Unavailable> {
        let (a, b) = match &self.x_cursors {
            [Some(a), Some(b)] => (a.x, b.x),
            _ => self.last_x_range.ok_or(Unavailable::NoData)?,
        };
        let scale = axis_scale(plot, self.log_frequency);
        Ok((scale.to_real(a.min(b)), scale.to_real(a.max(b))))
    }

    /// Names the DC sweeps of the results after `sources`, what the `.dc` lines of the netlist
    /// sweep, in their order. When their number differs from that of the sweeps, as it can with
    /// commands in a `.control` section, none is claimed. Call after
    /// [`PlotView::on_new_results`].
    pub fn name_sweeps(&mut self, results: &ResultSet, sources: &[String]) {
        let is_sweep = |p: &PlotData| p.analysis == AnalysisKind::DcSweep;
        if results.plots.iter().filter(|p| is_sweep(p)).count() != sources.len() {
            self.sweep_sources.clear();
            return;
        }
        let mut next = sources.iter();
        self.sweep_sources = results
            .plots
            .iter()
            .map(|p| is_sweep(p).then(|| next.next().cloned()).flatten())
            .collect();
    }

    /// What the DC sweep of the plot on show sweeps, when known.
    pub(super) fn sweep_source(&self) -> Option<&str> {
        self.sweep_sources.get(self.plot_index)?.as_deref()
    }

    /// The plots of the last frame, from top to bottom: one, or one for each unit.
    pub fn panes(&self) -> &[Pane] {
        &self.panes
    }

    /// Switches the arrangement of the plots, keeping the X range on screen.
    pub fn set_layout(&mut self, layout: Layout) {
        if self.layout != layout {
            self.layout = layout;
            self.zoom_request = self.last_x_range;
        }
    }

    /// The value that the right axis reads at a plot coordinate of the combined plot; `None`
    /// without a right axis.
    pub fn right_axis_value(&self, coordinate: f64) -> Option<f64> {
        let cache = self.trace_cache.as_ref()?;
        let map = self.axes_of(&cache.traces).map?;
        Some(map.to_secondary(coordinate))
    }

    /// The axes of the main plot as they are seen now. In the stacked layout they are those of the
    /// plot of the top unit, which has a left axis only.
    pub(super) fn axes_of(&self, traces: &[Trace]) -> AxisAssignment {
        let plans = self.plot_plans(traces, &self.plots_for(traces));
        let main = plans.into_iter().next().unwrap_or_default();
        match self.layout {
            Layout::Combined => main.axes.viewed(self.right_view_of(PlotSlot::MAIN)),
            Layout::Stacked => main.axes,
        }
    }

    /// The plots of the traces: those of the cache when `traces` are its own, else built anew.
    pub(super) fn plots_for(&self, traces: &[Trace]) -> Vec<PlotBuild> {
        match &self.trace_cache {
            Some(c) if std::ptr::eq(c.traces.as_ptr(), traces.as_ptr()) => c.plots.clone(),
            _ => build_plots(traces, &self.placements, self.pending_slot),
        }
    }

    /// The plots to draw from top to bottom, with the traces and axes of each (spec 026,
    /// FR-011b, FR-011c, FR-011d).
    ///
    /// The main plot comes first: one plot in the combined layout, one per unit in the stacked
    /// one; then the plots the user stacked, in order of their slots. A plot with no trace is left
    /// out, except the empty plot that the user asked for (spec 033) and that there is always at
    /// least one plot.
    pub(super) fn plot_plans(&self, traces: &[Trace], plots: &[PlotBuild]) -> Vec<PlotPlan> {
        let mut plans = Vec::new();
        for (k, build) in plots.iter().enumerate() {
            if build.members.is_empty() && self.pending_slot != Some(build.slot) {
                continue;
            }
            if k == 0 && self.layout == Layout::Stacked {
                let mut units: Vec<Unit> = build.members.iter().map(|&i| traces[i].unit).collect();
                units.sort();
                units.dedup();
                for unit in units {
                    let members: Vec<usize> = build
                        .members
                        .iter()
                        .copied()
                        .filter(|&i| traces[i].unit == unit)
                        .collect();
                    plans.push(PlotPlan {
                        key: PlotKey {
                            slot: PlotSlot::MAIN,
                            unit,
                        },
                        sides: vec![Side::Left; members.len()],
                        axes: AxisAssignment {
                            left: unit,
                            ..AxisAssignment::default()
                        },
                        members,
                    });
                }
            } else {
                plans.push(PlotPlan {
                    key: PlotKey {
                        slot: build.slot,
                        unit: build.axes.left,
                    },
                    members: build.members.clone(),
                    sides: build.sides.clone(),
                    axes: build.axes.clone(),
                });
            }
        }
        if plans.is_empty() {
            plans.push(PlotPlan {
                key: PlotKey {
                    slot: PlotSlot::MAIN,
                    unit: plots.first().map(|p| p.axes.left).unwrap_or_default(),
                },
                ..PlotPlan::default()
            });
        }
        plans
    }

    /// The plots that exist now, for the cursors that belong to them.
    pub(super) fn plot_keys(&self, traces: &[Trace], plots: &[PlotBuild]) -> Vec<PlotKey> {
        self.plot_plans(traces, plots)
            .iter()
            .map(|p| p.key)
            .collect()
    }

    /// Removes the Y cursors whose plot is gone. Without traces there is no plot, so the cursors
    /// wait for the next one.
    pub(super) fn retain_y_cursors(&mut self, traces: &[Trace], plots: &[PlotBuild]) {
        if !traces.is_empty() {
            let keys = self.plot_keys(traces, plots);
            retain_on_panes(&mut self.y_cursors, &keys);
        }
    }

    /// The zoom of the right axis of the plot in `slot`.
    pub(super) fn right_view_of(&self, slot: PlotSlot) -> RightView {
        if slot == PlotSlot::MAIN {
            self.right_view
        } else {
            self.slot_right_views
                .get(&slot)
                .copied()
                .unwrap_or_default()
        }
    }

    /// Sets the zoom of the right axis of the plot in `slot`.
    pub(super) fn set_right_view(&mut self, slot: PlotSlot, view: RightView) {
        if slot == PlotSlot::MAIN {
            self.right_view = view;
        } else {
            self.slot_right_views.insert(slot, view);
        }
    }

    /// Gives every right axis its whole range again.
    pub(super) fn reset_right_views(&mut self) {
        self.right_view = RightView::default();
        self.slot_right_views.clear();
    }

    /// Forgets the zoom of each right axis whose units changed (spec 003, FR-025).
    pub(super) fn forget_changed_right_views(&mut self, plots: &[PlotBuild]) {
        for build in plots {
            let known = self.right_units.get(&build.slot);
            if known != Some(&build.axes.right) && !(known.is_none() && build.axes.right.is_empty())
            {
                self.right_units
                    .insert(build.slot, build.axes.right.clone());
                self.set_right_view(build.slot, RightView::default());
            }
        }
    }

    /// The mapping between plot coordinates and screen points of the last drawn plot.
    pub fn transform(&self) -> Option<PlotTransform> {
        self.last_transform
    }
}

#[cfg(test)]
mod tests {
    use super::super::fixtures::*;
    use super::*;

    #[test]
    fn choosing_another_plot_resets_the_view_and_the_same_one_does_not() {
        let mut view = PlotView {
            last_x_range: Some((0.0, 1.0)),
            ..PlotView::default()
        };
        view.select_plot(0);
        assert!(!view.reset);
        assert_eq!(view.last_x_range, Some((0.0, 1.0)));
        view.select_plot(2);
        assert_eq!(view.plot_index, 2);
        assert!(view.reset);
        assert_eq!(view.last_x_range, None);
    }

    #[test]
    fn selection_kept_across_runs_and_defaults_to_first_voltage() {
        let mut view = PlotView::default();
        let rs = ResultSet {
            plots: vec![tran()],
        };
        view.on_new_results(&rs);
        assert_eq!(view.selected.names().collect::<Vec<_>>(), ["v(out)"]);
        view.selected.show_all(["i(v1)", "v(gone)"]);
        view.on_new_results(&rs);
        assert_eq!(
            view.selected.names().collect::<Vec<_>>(),
            ["v(out)", "i(v1)"]
        );
    }

    #[test]
    fn a_signal_whose_name_ends_like_a_trace_keeps_its_measurements() {
        // Regression: the name was taken for a trace of a signal `gain`, which does not exist.
        let mut view = PlotView::default();
        view.math.push(MathSignal {
            name: "gain dB".into(),
            expression: "v(out)".into(),
        });
        view.set_measured("gain dB", true, &AnalysisKind::Transient);
        view.compare = [Some("gain dB".into()), Some("v(out)".into())];
        view.on_new_results(&ResultSet {
            plots: vec![tran()],
        });
        assert!(view.is_measured("gain dB"));
        assert_eq!(view.compare[0].as_deref(), Some("gain dB"));
    }

    #[test]
    fn a_view_change_keeps_the_x_range_and_asks_for_new_y_ranges() {
        let mut view = PlotView {
            last_x_range: Some((1.0, 3.0)),
            y_request: Some((
                PlotKey {
                    slot: PlotSlot::MAIN,
                    unit: Unit::Decibel,
                },
                (-10.0, 0.0),
            )),
            right_view: RightView::default().zoomed(2.0, 0.0),
            ..PlotView::default()
        };
        view.set_ac_mode(AcMode::Linear);
        assert_eq!(view.ac_mode, AcMode::Linear);
        assert!(view.refit_y);
        assert_eq!(view.zoom_request, Some((1.0, 3.0)));
        assert_eq!(view.y_request, None);
        assert_eq!(view.right_view, RightView::default());
    }

    #[test]
    fn choosing_the_view_on_show_changes_nothing() {
        let right = RightView::default().zoomed(2.0, 0.0);
        let mut view = PlotView {
            last_x_range: Some((1.0, 3.0)),
            right_view: right,
            ..PlotView::default()
        };
        view.set_ac_mode(AcMode::MagDb);
        assert!(!view.refit_y);
        assert_eq!(view.zoom_request, None);
        assert_eq!(view.right_view, right);
    }

    #[test]
    fn measurements_of_linear_traces_follow_runs_and_math_signals() {
        let results = ResultSet {
            plots: vec![tran()],
        };
        let mut view = PlotView::default();
        view.save_math(None, "gain", "v(out)", &results.plots[0])
            .expect("a good expression");
        view.set_measured("v(out) mag", true, &AnalysisKind::Ac);
        view.set_measured("gain mag", true, &AnalysisKind::Ac);
        view.on_new_results(&results);
        assert!(view.is_measured("v(out) mag"), "kept on a new run");
        view.save_math(Some(0), "ratio", "v(out)", &results.plots[0])
            .expect("renamed");
        assert!(view.is_measured("ratio mag"), "renamed with its signal");
        view.remove_math(0);
        assert!(!view.is_measured("ratio mag"), "removed with its signal");
        assert!(view.is_measured("v(out) mag"));
    }

    #[test]
    fn measurement_window_follows_both_cursors_or_the_visible_range() {
        let plot = tran();
        let mut view = PlotView::default();
        assert_eq!(view.measurement_window(&plot), Err(Unavailable::NoData));
        view.last_x_range = Some((-1e-4, 2.1e-3));
        view.place_x(0, 1.5e-3);
        assert_eq!(view.measurement_window(&plot), Ok((-1e-4, 2.1e-3)));
        view.place_x(1, 0.5e-3);
        assert_eq!(view.measurement_window(&plot), Ok((0.5e-3, 1.5e-3)));
    }

    #[test]
    fn measurement_window_of_an_ac_result_is_in_hertz() {
        let plot = PlotData {
            analysis: AnalysisKind::Ac,
            ..tran()
        };
        let mut view = PlotView {
            last_x_range: Some((1.0, 3.0)),
            ..PlotView::default()
        };
        assert_eq!(view.measurement_window(&plot), Ok((10.0, 1000.0)));
        view.place_x(0, 2.0);
        view.place_x(1, 3.0);
        assert_eq!(view.measurement_window(&plot), Ok((100.0, 1000.0)));
    }
}
