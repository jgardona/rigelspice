//! Which signals are measured, and their values over the measurement window, computed again only
//! when the results, the window or the choice change (spec 003, FR-014 and FR-015).

use std::borrow::Cow;

use rigelspice_core::measure::{
    AxisScale, Kind, Reading, Series, Unavailable, Window, XOrder, evaluate, evaluate_pair,
};
use rigelspice_core::signal::unit::Unit;
use rigelspice_core::sim::{AnalysisKind, PlotData};
use rigelspice_core::units::format_engineering;

use super::traces::{Trace, TraceCache, axis_scale};
use super::view::PlotView;

/// A signal whose measurements are shown.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct MeasuredSignal {
    /// Name of the trace, for example `v(out)` or `v(out) dB`.
    pub signal: String,
    /// The measurements to show, in listing order.
    pub kinds: Vec<Kind>,
}

/// The measurements of one signal, as text.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(super) struct Measurements {
    /// The signal and the window the values describe.
    pub heading: String,
    /// Per measurement its name and its value, or why there is none.
    pub rows: Vec<(String, String)>,
    /// Number of samples left out because they are not finite.
    pub skipped: usize,
}

impl Measurements {
    /// The block as text for the clipboard (FR-023).
    pub fn text(&self) -> String {
        let rows = self.rows.iter().map(|(k, v)| format!("{k}\t{v}"));
        std::iter::once(self.heading.clone())
            .chain(rows)
            .collect::<Vec<_>>()
            .join("\n")
    }
}

/// What a block of measurements is about.
#[derive(Clone, Debug, PartialEq)]
enum Subject {
    /// The chosen measurements of one signal.
    Signal(MeasuredSignal),
    /// Delay and phase of the second signal against the first.
    Pair(String, String),
}

/// What a computed block depends on.
#[derive(Clone, Debug, PartialEq)]
pub(super) struct MeasureKey {
    traces: u64,
    window: Result<[u64; 2], Unavailable>,
    between_cursors: bool,
    subject: Subject,
}

impl PlotView {
    /// Whether the measurements of the trace `signal` are shown.
    pub fn is_measured(&self, signal: &str) -> bool {
        self.measured.iter().any(|m| m.signal == signal)
    }

    /// Shows the default measurements of a trace of a result of `analysis`, or hides them.
    pub fn set_measured(&mut self, signal: &str, on: bool, analysis: &AnalysisKind) {
        if !on {
            self.measured.retain(|m| m.signal != signal);
        } else if !self.is_measured(signal) {
            self.measured.push(MeasuredSignal {
                signal: signal.to_owned(),
                // None of the defaults depends on the unit of the signal.
                kinds: Kind::DEFAULT
                    .into_iter()
                    .filter(|k| k.applies_to(analysis, Unit::None))
                    .collect(),
            });
        }
    }

    /// Adds or removes one measurement of a measured signal.
    pub fn choose_measurement(&mut self, signal: &str, kind: Kind, on: bool) {
        if let Some(m) = self.measured.iter_mut().find(|m| m.signal == signal) {
            m.kinds.retain(|k| *k != kind);
            if on {
                m.kinds.push(kind);
                m.kinds.sort();
            }
        }
    }

    /// The measurements of every displayed signal that is measured, in trace order, followed by
    /// the comparison of two signals of a transient result when both are chosen and displayed.
    pub(super) fn measurements(
        &mut self,
        plot: &PlotData,
        cache: &TraceCache,
    ) -> Vec<Measurements> {
        let between_cursors = self.x_cursors.iter().all(Option::is_some);
        let window = self.measurement_window(plot);
        let shown = |name: &str| cache.traces.iter().any(|t| t.name == name);
        let mut subjects: Vec<Subject> = cache
            .traces
            .iter()
            .filter_map(|t| self.measured.iter().find(|m| m.signal == t.name))
            .map(|m| Subject::Signal(m.clone()))
            .collect();
        if plot.analysis == AnalysisKind::Transient
            && let [Some(a), Some(b)] = &self.compare
            && shown(a)
            && shown(b)
        {
            subjects.push(Subject::Pair(a.clone(), b.clone()));
        }
        let computed: Vec<(MeasureKey, Measurements)> = subjects
            .into_iter()
            .map(|subject| {
                let key = MeasureKey {
                    traces: cache.id(),
                    window: window.map(|(a, b)| [a.to_bits(), b.to_bits()]),
                    between_cursors,
                    subject,
                };
                let block = match self.measure_cache.iter().find(|(k, _)| *k == key) {
                    Some((_, block)) => block.clone(),
                    None => measure(plot, cache, &key, window, self.log_frequency),
                };
                (key, block)
            })
            .collect();
        let blocks = computed.iter().map(|(_, block)| block.clone()).collect();
        self.measure_cache = computed;
        blocks
    }
}

/// The real X values of a trace: measurements do not work on the logarithm that a logarithmic
/// axis holds.
fn real_x<'a>(plot: &PlotData, log_frequency: bool, trace: &'a Trace) -> Cow<'a, [f64]> {
    let scale = axis_scale(plot, log_frequency);
    match scale {
        AxisScale::Linear => Cow::Borrowed(&trace.xs),
        AxisScale::Log10 => Cow::Owned(trace.xs.iter().map(|&x| scale.to_real(x)).collect()),
    }
}

/// The samples of a trace as the input of measurements, with the window inside them.
fn inside<'a>(
    trace: &'a Trace,
    xs: &'a [f64],
    window: Result<(f64, f64), Unavailable>,
) -> Result<(Series<'a>, Window), Unavailable> {
    if trace.order == XOrder::Unordered {
        return Err(Unavailable::UnorderedX);
    }
    let series = Series::new(xs, &trace.ys).ok_or(Unavailable::UnorderedX)?;
    let (a, b) = window?;
    Ok((series, Window::new(a, b, &series)?))
}

fn measure(
    plot: &PlotData,
    cache: &TraceCache,
    key: &MeasureKey,
    window: Result<(f64, f64), Unavailable>,
    log_frequency: bool,
) -> Measurements {
    let range = if key.between_cursors {
        "between X1 and X2"
    } else {
        "visible range"
    };
    let trace = |name: &str| cache.traces.iter().find(|t| t.name == name);
    match &key.subject {
        Subject::Signal(signal) => {
            let heading = format!("{}, {range}", signal.signal);
            let Some(t) = trace(&signal.signal) else {
                return unavailable(heading, &signal.kinds, Unavailable::NoData);
            };
            let xs = real_x(plot, log_frequency, t);
            match inside(t, &xs, window) {
                Ok((series, window)) => block(
                    heading,
                    evaluate(&signal.kinds, &series, window, t.unit, &plot.analysis),
                ),
                Err(reason) => unavailable(heading, &signal.kinds, reason),
            }
        }
        Subject::Pair(a, b) => {
            let heading = format!("{a} → {b}, {range}");
            let kinds = [Kind::Delay, Kind::Phase];
            let (Some(a), Some(b)) = (trace(a), trace(b)) else {
                return unavailable(heading, &kinds, Unavailable::NoData);
            };
            let (xs_a, xs_b) = (
                real_x(plot, log_frequency, a),
                real_x(plot, log_frequency, b),
            );
            let both =
                inside(a, &xs_a, window).and_then(|first| Ok((first, inside(b, &xs_b, window)?)));
            match both {
                Ok(((first, window), (second, _))) => {
                    block(heading, evaluate_pair(&first, &second, window))
                }
                Err(reason) => unavailable(heading, &kinds, reason),
            }
        }
    }
}

/// A block with the text of every reading.
fn block(heading: String, readings: impl IntoIterator<Item = (Kind, Reading)>) -> Measurements {
    let mut skipped = 0;
    let rows = readings
        .into_iter()
        .map(|(kind, reading)| {
            skipped = skipped.max(reading.skipped);
            let value = match reading.result {
                Ok(m) => format_engineering(m.value, m.unit.symbol()),
                Err(reason) => reason.to_string(),
            };
            (kind.label().to_owned(), value)
        })
        .collect();
    Measurements {
        heading,
        rows,
        skipped,
    }
}

/// A block in which no measurement can be given, all for the same reason.
fn unavailable(heading: String, kinds: &[Kind], reason: Unavailable) -> Measurements {
    Measurements {
        heading,
        rows: kinds
            .iter()
            .map(|k| (k.label().to_owned(), reason.to_string()))
            .collect(),
        skipped: 0,
    }
}

#[cfg(test)]
mod tests {
    use super::super::fixtures::*;
    use super::*;
    use rigelspice_core::sim::ResultSet;

    fn blocks(view: &mut PlotView, plot: &PlotData) -> Vec<Measurements> {
        let cache = view.cached_traces(plot);
        view.measurements(plot, &cache)
    }

    #[test]
    fn values_follow_the_window_and_the_choice() {
        let plot = tran();
        let mut view = view_of(&plot);
        view.set_measured("v(out)", true, &plot.analysis);
        view.place_x(0, 0.0);
        view.place_x(1, 1e-3);
        let first = blocks(&mut view, &plot);
        assert_eq!(first[0].heading, "v(out), between X1 and X2");
        assert_eq!(value_of(&first[0].rows, "Maximum"), "500 mV");
        view.place_x(1, 2e-3);
        assert_eq!(
            value_of(&blocks(&mut view, &plot)[0].rows, "Maximum"),
            "1 V"
        );
        view.choose_measurement("v(out)", Kind::Maximum, false);
        view.choose_measurement("v(out)", Kind::RiseTime, true);
        let rows = &blocks(&mut view, &plot)[0].rows;
        assert!(!rows.iter().any(|(k, _)| k == "Maximum"));
        // Listed in a fixed order, whatever the order of choosing.
        assert_eq!(rows.last().unwrap().0, "Rise time");
    }

    #[test]
    fn reasons_are_shown_for_every_row() {
        let two_sweeps = sweep(vec![0.0, 1.0, 0.0, 1.0], vec![0.0, 1.0, 2.0, 3.0]);
        let mut view = view_of(&two_sweeps);
        view.set_measured("v(out)", true, &two_sweeps.analysis);
        view.place_x(0, 0.0);
        view.place_x(1, 1.0);
        for (_, value) in &blocks(&mut view, &two_sweeps)[0].rows {
            assert_eq!(value, "not available: X is not in one direction");
        }
        let plot = tran();
        let mut view = view_of(&plot);
        view.set_measured("v(out)", true, &plot.analysis);
        view.place_x(0, 5.0);
        view.place_x(1, 6.0);
        for (_, value) in &blocks(&mut view, &plot)[0].rows {
            assert_eq!(value, "no data");
        }
    }

    #[test]
    fn hidden_signals_keep_their_choice_and_vanished_ones_lose_it() {
        let plot = plot_of(&["v(out)", "i(v1)"]);
        let mut view = view_of(&plot);
        view.place_x(0, 0.0);
        view.place_x(1, 1e-3);
        view.set_measured("v(out)", true, &plot.analysis);
        view.set_measured("i(v1)", true, &plot.analysis);
        view.selected = ["v(out)"].into_iter().collect();
        assert_eq!(blocks(&mut view, &plot).len(), 1);
        assert_eq!(view.measured.len(), 2);
        view.on_new_results(&ResultSet {
            plots: vec![plot_of(&["v(out)"])],
        });
        assert_eq!(view.measured.len(), 1);
        assert_eq!(view.measured[0].signal, "v(out)");
    }

    #[test]
    fn a_comparison_needs_two_displayed_signals_and_goes_with_either() {
        let plot = plot_of(&["v(out)", "i(v1)"]);
        let mut view = view_of(&plot);
        view.place_x(0, 0.0);
        view.place_x(1, 2e-3);
        view.compare = [Some("v(out)".into()), None];
        assert!(blocks(&mut view, &plot).is_empty());
        view.compare[1] = Some("i(v1)".into());
        let found = blocks(&mut view, &plot);
        assert_eq!(found[0].heading, "v(out) → i(v1), between X1 and X2");
        // A current that only falls never rises through its middle.
        assert_eq!(
            value_of(&found[0].rows, "Delay"),
            "not available: no complete edge"
        );
        view.selected = ["v(out)"].into_iter().collect();
        assert!(blocks(&mut view, &plot).is_empty(), "one signal hidden");
        view.on_new_results(&ResultSet {
            plots: vec![plot_of(&["v(out)"])],
        });
        assert_eq!(view.compare, [None, None]);
    }
}
