//! The spectrum view: the amplitude spectrum of the displayed transient signals over the
//! measurement window, with its own cursors (spec 003, FR-030 to FR-032). The waveform view stays
//! as it was while the spectrum is shown.

use std::sync::Arc;

use eframe::egui::{self, TextStyle, Ui};
use egui_plot::PlotTransform;
use rigelspice_core::measure::{Series, Window, XOrder, interpolate};
use rigelspice_core::signal::selection::ColorSlot;
use rigelspice_core::signal::unit::Unit;
use rigelspice_core::sim::PlotData;
use rigelspice_core::spectrum::{Spectrum, SpectrumError, WindowFunction, spectrum};
use rigelspice_core::units::format_engineering;

use super::cursors::{CursorRef, cursor_button};
use super::spectrum_plot::draw;
use super::traces::{Trace, TraceCache};
use super::view::PlotView;

/// How much of the range below the highest amplitude is shown at first, in decibels.
pub(super) const SHOWN_DEPTH: f64 = 140.0;
/// Room in points that the plot keeps beside the readout.
const MIN_PLOT: f32 = 400.0;
/// The least width of the readout.
const READOUT_WIDTH: f32 = 345.0;

/// The state of the spectrum view.
#[derive(Clone, Debug, Default)]
pub struct SpectrumView {
    /// The weighting of the samples.
    pub window: WindowFunction,
    /// Whether the frequency axis is logarithmic.
    pub log_frequency: bool,
    /// Frequency cursors, in hertz.
    pub x_cursors: [Option<f64>; 2],
    /// Amplitude cursors, in decibels.
    pub y_cursors: [Option<f64>; 2],
    /// Set to show the whole spectrum again.
    pub(super) reset: bool,
    pub(super) dragging: Option<CursorRef>,
    pub(super) last_transform: Option<PlotTransform>,
    /// X window to apply on the next draw; taken when applied.
    pub(super) zoom_request: Option<(f64, f64)>,
    cache: Vec<(SpectrumKey, Arc<Computed>)>,
}

impl SpectrumView {
    /// Shows the X range from `lo` to `hi`, in plot coordinates (powers of ten on a logarithmic
    /// axis), from the next frame on. A range that is empty or not finite is ignored.
    pub fn zoom_x(&mut self, lo: f64, hi: f64) {
        if lo.is_finite() && hi.is_finite() && lo < hi {
            self.zoom_request = Some((lo, hi));
        }
    }

    /// How the spectrum was drawn in the last frame, if it was.
    pub fn transform(&self) -> Option<PlotTransform> {
        self.last_transform
    }
}

/// What the spectrum of a signal depends on.
#[derive(Clone, Debug, PartialEq)]
struct SpectrumKey {
    traces: u64,
    signal: String,
    range: [u64; 2],
    window: WindowFunction,
}

/// The spectrum of one signal, ready to be drawn.
#[derive(Debug)]
pub(super) struct Computed {
    spectrum: Spectrum,
    /// Amplitudes in decibels relative to one unit of the signal.
    decibels: Vec<f64>,
    /// The base-10 logarithm of the frequencies above zero, for a logarithmic axis.
    logarithms: Vec<f64>,
}

impl Computed {
    fn new(spectrum: Spectrum) -> Self {
        let decibels = spectrum
            .amplitudes
            .iter()
            .map(|a| 20.0 * a.log10())
            .collect();
        let logarithms = spectrum
            .frequencies
            .iter()
            .skip(1)
            .map(|f| f.log10())
            .collect();
        Self {
            spectrum,
            decibels,
            logarithms,
        }
    }

    /// X and Y values to draw on an axis of this scale.
    pub(super) fn points(&self, logarithmic: bool) -> (&[f64], &[f64]) {
        if logarithmic {
            (&self.logarithms, &self.decibels[1..])
        } else {
            (&self.spectrum.frequencies, &self.decibels)
        }
    }
}

/// One signal in the spectrum view.
pub(super) struct Shown {
    pub(super) name: String,
    unit: Unit,
    pub(super) color: ColorSlot,
    pub(super) computed: Result<Arc<Computed>, SpectrumError>,
}

/// The X range analyzed: that of the waveform view, and all of the data before it was drawn.
fn analyzed(view: &PlotView, plot: &PlotData, trace: &Trace) -> (f64, f64) {
    view.measurement_window(plot).unwrap_or_else(|_| {
        let ends = (trace.xs.first(), trace.xs.last());
        (
            ends.0.copied().unwrap_or(0.0),
            ends.1.copied().unwrap_or(0.0),
        )
    })
}

/// The spectra of the displayed signals, computed again only when their inputs change.
fn spectra(view: &mut PlotView, plot: &PlotData, cache: &TraceCache) -> Vec<Shown> {
    let mut kept = Vec::new();
    let shown = cache
        .traces
        .iter()
        .map(|trace| {
            let (start, end) = analyzed(view, plot, trace);
            let key = SpectrumKey {
                traces: cache.id(),
                signal: trace.name.clone(),
                range: [start.to_bits(), end.to_bits()],
                window: view.spectrum.window,
            };
            let computed = match view.spectrum.cache.iter().find(|(k, _)| *k == key) {
                Some((_, computed)) => Ok(Arc::clone(computed)),
                None => compute(trace, start, end, view.spectrum.window).map(Arc::new),
            };
            if let Ok(computed) = &computed {
                kept.push((key, Arc::clone(computed)));
            }
            Shown {
                name: trace.name.clone(),
                unit: trace.unit,
                color: trace.color,
                computed,
            }
        })
        .collect();
    view.spectrum.cache = kept;
    shown
}

fn compute(
    trace: &Trace,
    start: f64,
    end: f64,
    function: WindowFunction,
) -> Result<Computed, SpectrumError> {
    // A range that holds no data holds too few samples.
    let none = SpectrumError::TooFewSamples;
    if trace.order == XOrder::Unordered {
        return Err(none);
    }
    let series = Series::new(&trace.xs, &trace.ys).ok_or(none)?;
    let window = Window::new(start, end, &series).map_err(|_| none)?;
    spectrum(&series, window, function).map(Computed::new)
}

/// The amplitude axis label, naming the units that the decibels are relative to.
pub(super) fn level_label(shown: &[Shown]) -> String {
    let mut units: Vec<Unit> = shown.iter().map(|s| s.unit).collect();
    units.sort();
    units.dedup();
    let units: Vec<String> = units
        .iter()
        .map(|u| match u {
            Unit::None => "1".to_owned(),
            u => format!("1 {}", u.symbol()),
        })
        .collect();
    format!("dB re {}", units.join(", "))
}

/// A level in decibels as text.
pub(super) fn decibels(value: f64) -> String {
    // Rounding residue would otherwise read "-0.00 dB".
    let value = if value.abs() < 0.005 { 0.0 } else { value };
    format!("{value:.2} dB")
}

/// The lines of the readout: what the spectrum can tell apart, then the cursors.
fn readout(state: &SpectrumView, shown: &[Shown]) -> Vec<(String, String)> {
    let hertz = |f: f64| format_engineering(f, "Hz");
    let mut lines = Vec::new();
    if let Some(first) = shown.iter().find_map(|s| s.computed.as_ref().ok()) {
        lines.push(("Resolution".into(), hertz(first.spectrum.resolution)));
        lines.push((
            "Maximum frequency".into(),
            hertz(first.spectrum.max_frequency),
        ));
    }
    for (i, cursor) in state.x_cursors.iter().enumerate() {
        let Some(f) = *cursor else {
            continue;
        };
        lines.push((format!("X{}", i + 1), hertz(f)));
        for s in shown {
            let level = s.computed.as_ref().ok().and_then(|c| {
                interpolate(&c.spectrum.frequencies, &c.decibels, f).filter(|v| v.is_finite())
            });
            lines.push((
                format!("  {} @X{}", s.name, i + 1),
                level.map_or_else(|| "no data".to_owned(), decibels),
            ));
        }
    }
    if let [Some(a), Some(b)] = state.x_cursors {
        lines.push(("ΔX".into(), hertz(b - a)));
    }
    for (i, cursor) in state.y_cursors.iter().enumerate() {
        if let Some(y) = *cursor {
            lines.push((format!("Y{}", i + 1), decibels(y)));
        }
    }
    if let [Some(a), Some(b)] = state.y_cursors {
        lines.push(("ΔY".into(), decibels(b - a)));
    }
    lines
}

/// The header controls that take the place of those of the waveform view.
pub(super) fn header(ui: &mut Ui, view: &mut PlotView) {
    let state = &mut view.spectrum;
    let name = |w| match w {
        WindowFunction::Hann => "Hann",
        WindowFunction::Rectangular => "None",
    };
    egui::ComboBox::from_label("Window")
        .selected_text(name(state.window))
        .show_ui(ui, |ui| {
            for w in [WindowFunction::Hann, WindowFunction::Rectangular] {
                ui.selectable_value(&mut state.window, w, name(w));
            }
        });
    if ui
        .checkbox(&mut state.log_frequency, "Log frequency")
        .changed()
    {
        state.reset = true;
    }
    ui.separator();
    if ui.button("Reset view").clicked() {
        state.reset = true;
    }
    if ui.button("Clear cursors").clicked() {
        state.x_cursors = [None; 2];
        state.y_cursors = [None; 2];
    }
    if let Some(t) = state.last_transform {
        let b = t.bounds();
        let (cx, w) = ((b.min()[0] + b.max()[0]) / 2.0, b.max()[0] - b.min()[0]);
        let (cy, h) = ((b.min()[1] + b.max()[1]) / 2.0, b.max()[1] - b.min()[1]);
        let log = state.log_frequency;
        for (i, label, offset, hover) in [
            (0, "X1", -1.0, "Add or remove X cursor 1 (key 1 places it)"),
            (1, "X2", 1.0, "Add or remove X cursor 2 (key 2 places it)"),
        ] {
            let placed = state.x_cursors[i].is_some();
            if cursor_button(ui, label, placed, hover) {
                let x = cx + offset * w / 6.0;
                state.x_cursors[i] = (!placed).then(|| if log { 10f64.powf(x) } else { x });
                state.dragging = state.dragging.filter(|d| *d != CursorRef::X(i));
            }
        }
        for (i, label, offset, hover) in [
            (
                0,
                "Y1",
                -1.0,
                "Add or remove Y cursor 1 (Shift+1 places it)",
            ),
            (1, "Y2", 1.0, "Add or remove Y cursor 2 (Shift+2 places it)"),
        ] {
            let placed = state.y_cursors[i].is_some();
            if cursor_button(ui, label, placed, hover) {
                state.y_cursors[i] = (!placed).then_some(cy + offset * h / 6.0);
                state.dragging = state.dragging.filter(|d| *d != CursorRef::Y(i));
            }
        }
    }
}

/// Shows the spectra with their readout.
pub(super) fn show(ui: &mut Ui, view: &mut PlotView, plot: &PlotData, cache: &TraceCache) {
    let shown = spectra(view, plot, cache);
    // One reason is enough: the signals share their range.
    if !shown.is_empty() && shown.iter().all(|s| s.computed.is_err()) {
        if let Some(Err(reason)) = shown.first().map(|s| &s.computed) {
            ui.label(reason.to_string());
        }
        return;
    }
    let lines = readout(&view.spectrum, &shown);
    let height = ui.available_height().max(80.0);
    let readout_width = READOUT_WIDTH.max(super::readout_width(&lines, super::digit_width(ui)));
    if ui.available_width() - readout_width >= MIN_PLOT {
        ui.horizontal_top(|ui| {
            let width = ui.available_width() - readout_width;
            ui.vertical(|ui| {
                ui.set_width(width);
                draw(ui, view, &shown, width, height);
            });
            ui.vertical(|ui| show_readout(ui, &lines, height));
        });
    } else {
        let below = (height * 0.35).min(lines.len() as f32 * super::row_height(ui) + 8.0);
        let width = ui.available_width().max(100.0);
        draw(ui, view, &shown, width, (height - below).max(80.0));
        show_readout(ui, &lines, below);
    }
}

fn show_readout(ui: &mut Ui, lines: &[(String, String)], max_height: f32) {
    egui::ScrollArea::both()
        .id_salt("spectrum_readout")
        .max_height(max_height)
        .show(ui, |ui| {
            egui::Grid::new("spectrum_grid")
                .min_row_height(ui.text_style_height(&TextStyle::Monospace))
                .num_columns(2)
                .striped(true)
                .show(ui, |ui| {
                    for (k, v) in lines {
                        ui.monospace(k);
                        ui.monospace(v);
                        ui.end_row();
                    }
                });
        });
}
