//! Building the traces of the selected signals and reducing them to what can be drawn. Both are
//! cached, so that large results are not copied on every frame.

use std::borrow::Cow;
use std::ops::Range;
use std::sync::Arc;

use rigelspice_core::measure::{AxisScale, XOrder, decimate, monotonic_runs, to_db, to_phase_deg};
use rigelspice_core::signal::math::Expression;
use rigelspice_core::signal::unit::Unit;
use rigelspice_core::sim::{AnalysisKind, PlotData, VectorData};

use super::axes::{AxisAssignment, RightView, secondary_axis};
use super::cursors::settle_attachments;
use super::math::MathSignal;
use super::view::{AcMode, PlotView};

/// Inputs that determine the traces.
#[derive(Clone, Debug, PartialEq)]
struct TraceKey {
    generation: u64,
    plot_index: usize,
    selected: Vec<String>,
    ac_mode: AcMode,
    math: Vec<MathSignal>,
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
    /// Per trace: a reduced overview (x, y) for traces of one run larger than
    /// [`OVERVIEW_THRESHOLD`], else empty.
    overviews: Vec<(Vec<f64>, Vec<f64>)>,
    /// Units of the Y axes and the map onto the right one.
    pub axes: AxisAssignment,
}

/// What is drawn of one trace: one line per run of its X values.
pub(super) type TraceLines = Vec<Vec<[f64; 2]>>;

/// Decimated points for the visible range, rebuilt only when the range or width changes.
#[derive(Debug)]
pub(super) struct PointsCache {
    traces: u64,
    range: Option<[u64; 2]>,
    columns: usize,
    points: Vec<TraceLines>,
}

/// X values of a plot in plot coordinates, shared by all its traces.
#[derive(Debug)]
pub struct PlotX {
    /// X values that have a plot coordinate, ascending within each of the runs.
    pub xs: Arc<Vec<f64>>,
    /// Which original points were kept; `None` when all were (the common case).
    pub keep: Option<Vec<bool>>,
    /// The direction of the X values as simulated.
    pub order: XOrder,
    /// The ascending stretches of `xs`: one, unless the order is [`XOrder::Unordered`].
    pub runs: Arc<Vec<Range<usize>>>,
    /// Stretches that were reversed to make them ascend. Y values are reversed alike.
    reversed: Vec<Range<usize>>,
}

impl PlotX {
    /// Brings the X values into ascending runs, so that searching and drawing can rely on it.
    fn new(mut xs: Vec<f64>, keep: Option<Vec<bool>>) -> Self {
        let order = XOrder::of(&xs);
        let runs: Vec<Range<usize>> = if order == XOrder::Unordered {
            monotonic_runs(&xs)
        } else {
            std::iter::once(0..xs.len()).collect()
        };
        let reversed: Vec<Range<usize>> = runs
            .iter()
            .filter(|r| XOrder::of(&xs[(*r).clone()]) == XOrder::Descending)
            .cloned()
            .collect();
        for run in &reversed {
            xs[run.clone()].reverse();
        }
        Self {
            xs: Arc::new(xs),
            keep,
            order,
            runs: Arc::new(runs),
            reversed,
        }
    }

    /// Puts Y values, given in simulation order, into the order of `xs`.
    fn arrange(&self, mut ys: Vec<f64>) -> Vec<f64> {
        for run in &self.reversed {
            ys[run.clone()].reverse();
        }
        ys
    }
}

/// Computes the X values of a plot: the scale itself on a linear axis; log10 of the positive
/// values on a log axis.
pub fn plot_x(plot: &PlotData) -> PlotX {
    let raw = plot.scale.data.real_parts();
    match axis_scale(plot) {
        AxisScale::Linear => PlotX::new(raw, None),
        scale @ AxisScale::Log10 => {
            let keep: Vec<bool> = raw.iter().map(|&x| scale.to_plot(x).is_some()).collect();
            let xs = raw.iter().filter_map(|&x| scale.to_plot(x)).collect();
            PlotX::new(xs, (!keep.iter().all(|k| *k)).then_some(keep))
        }
    }
}

/// Traces with more points than this get a reduced overview for fast redrawing.
pub const OVERVIEW_THRESHOLD: usize = 200_000;
/// Number of overview columns (each keeps up to four samples).
const OVERVIEW_COLUMNS: usize = 50_000;

/// Decimates one run of a trace for `range`, using the overview when it still has enough detail.
fn decimate_run(
    t: &Trace,
    run: Range<usize>,
    overview: &(Vec<f64>, Vec<f64>),
    range: (f64, f64),
    columns: usize,
) -> Vec<[f64; 2]> {
    let (ox, oy) = overview;
    if !ox.is_empty() {
        let (lo, hi) = (range.0.min(range.1), range.0.max(range.1));
        let visible = ox.partition_point(|&v| v <= hi) - ox.partition_point(|&v| v < lo);
        // At least two overview columns of up to four points in every screen column, so that
        // no detail moves by more than half a column.
        if visible >= 8 * columns {
            return decimate(ox, oy, range, columns);
        }
    }
    decimate(&t.xs[run.clone()], &t.ys[run], range, columns)
}

/// A signal of a plot: one of the results, or a calculated one.
struct Signal<'a> {
    /// Its place among all signals, result signals first.
    index: usize,
    name: &'a str,
    unit: Unit,
    data: Cow<'a, VectorData>,
}

/// The parts of a line between values that are not finite: those are gaps (spec 003, edge
/// cases).
fn unbroken(points: Vec<[f64; 2]>) -> TraceLines {
    if points.iter().all(|p| p[1].is_finite()) {
        return vec![points];
    }
    points
        .split(|p| !p[1].is_finite())
        .filter(|part| !part.is_empty())
        .map(<[_]>::to_vec)
        .collect()
}

/// A plotted series in plot coordinates.
#[derive(Clone, Debug, PartialEq)]
pub struct Trace {
    /// Legend name.
    pub name: String,
    /// The place of its signal among all signals, result signals first; it gives the color.
    pub signal: usize,
    /// Unit of the y values.
    pub unit: Unit,
    /// X values in plot coordinates (log10 for AC), shared by every trace of a plot and
    /// ascending within each of the runs.
    pub xs: Arc<Vec<f64>>,
    /// Y values.
    pub ys: Vec<f64>,
    /// The direction of the X values as simulated.
    pub order: XOrder,
    /// The ascending stretches of the samples.
    pub runs: Arc<Vec<Range<usize>>>,
}

impl Trace {
    /// Smallest and largest X value.
    pub(super) fn x_extent(&self) -> Option<(f64, f64)> {
        self.runs
            .iter()
            .filter(|r| !r.is_empty())
            .map(|r| (self.xs[r.start], self.xs[r.end - 1]))
            .reduce(|a, b| (a.0.min(b.0), a.1.max(b.1)))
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

impl TraceCache {
    /// Distinct for every rebuild of the traces.
    pub(super) fn id(&self) -> u64 {
        self.id
    }
}

impl PlotView {
    /// Returns the traces of the selected vectors, rebuilding them only when the results,
    /// selection, plot or AC mode changed.
    pub fn cached_traces(&mut self, plot: &PlotData) -> Arc<TraceCache> {
        let key = TraceKey {
            generation: self.generation,
            plot_index: self.plot_index,
            selected: self.selected.clone(),
            ac_mode: self.ac_mode,
            math: self.math.clone(),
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
                if t.runs.len() == 1 && t.xs.len() > OVERVIEW_THRESHOLD {
                    let range = (t.xs[0], t.xs[t.xs.len() - 1]);
                    decimate(&t.xs, &t.ys, range, OVERVIEW_COLUMNS)
                        .into_iter()
                        .map(|[x, y]| (x, y))
                        .unzip()
                } else {
                    (Vec::new(), Vec::new())
                }
            })
            .collect();
        let axes = secondary_axis(&traces);
        self.retain_y_cursors(&traces);
        if axes.right != self.right_units {
            self.right_units.clone_from(&axes.right);
            self.right_view = RightView::default();
        }
        settle_attachments(&mut self.x_cursors, &traces);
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
    pub(super) fn decimated(&mut self, cache: &TraceCache, columns: usize) -> Vec<TraceLines> {
        let range_bits = self.last_x_range.map(|(a, b)| [a.to_bits(), b.to_bits()]);
        let id = cache.id;
        if let Some(p) = &self.points_cache
            && p.traces == id
            && p.range == range_bits
            && p.columns == columns
        {
            return p.points.clone();
        }
        let points: Vec<TraceLines> = cache
            .traces
            .iter()
            .zip(&cache.overviews)
            .map(|(t, overview)| {
                let range = self
                    .last_x_range
                    .or_else(|| t.x_extent())
                    .unwrap_or_default();
                t.runs
                    .iter()
                    .flat_map(|run| {
                        unbroken(decimate_run(t, run.clone(), overview, range, columns))
                    })
                    .collect()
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
        let shown = |name: &str| self.selected.iter().any(|s| s.eq_ignore_ascii_case(name));
        let results = plot
            .vectors
            .iter()
            .enumerate()
            .filter(|(_, v)| shown(&v.name))
            .map(|(index, v)| Signal {
                index,
                name: &v.name,
                unit: Unit::from(&v.quantity),
                data: Cow::Borrowed(&v.data),
            });
        // Math signals are calculated only when shown; one that cannot be has no trace.
        let calculated = self
            .math
            .iter()
            .enumerate()
            .filter(|(_, m)| shown(&m.name))
            .filter_map(|(k, m)| {
                let (data, unit) = Expression::parse(&m.expression).ok()?.evaluate(plot).ok()?;
                Some(Signal {
                    index: plot.vectors.len() + k,
                    name: &m.name,
                    unit,
                    data: Cow::Owned(data),
                })
            });
        let mut out = Vec::new();
        for signal in results.chain(calculated) {
            let trace = |name: String, unit: Unit, ys: Vec<f64>| Trace {
                name,
                signal: signal.index,
                unit,
                xs: Arc::clone(xs),
                ys: x.arrange(ys),
                order: x.order,
                runs: Arc::clone(&x.runs),
            };
            match signal.data.as_ref() {
                VectorData::Real(ys) => {
                    out.push(trace(signal.name.to_owned(), signal.unit, select(ys)));
                }
                VectorData::Complex(values) => {
                    let kept: Vec<_> = values
                        .iter()
                        .enumerate()
                        .filter(|(i, _)| keep(*i))
                        .map(|(_, c)| *c)
                        .collect();
                    if matches!(self.ac_mode, AcMode::MagDb | AcMode::Both) {
                        out.push(trace(
                            format!("{} dB", signal.name),
                            Unit::Decibel,
                            kept.iter().map(|&c| to_db(c)).collect(),
                        ));
                    }
                    if matches!(self.ac_mode, AcMode::Phase | AcMode::Both) {
                        out.push(trace(
                            format!("{} phase", signal.name),
                            Unit::Degree,
                            kept.iter().map(|&c| to_phase_deg(c)).collect(),
                        ));
                    }
                }
            }
        }
        out
    }
}

#[cfg(test)]
mod tests {
    use super::super::fixtures::*;
    use super::*;
    use rigelspice_core::measure::XOrder;
    use rigelspice_core::sim::{Complex64, Quantity, ResultSet, Vector};

    #[test]
    fn a_descending_sweep_stays_complete_when_zoomed() {
        // Regression: decimation searched the X values as if they ascended.
        let n = 100_000;
        let xs: Vec<f64> = (0..n)
            .map(|i| 5.0 - 5.0 * i as f64 / (n - 1) as f64)
            .collect();
        let plot = sweep(xs.clone(), xs);
        let mut view = view_of(&plot);
        let cache = view.cached_traces(&plot);
        let columns = 300;
        for (lo, hi) in [(3.0, 4.0), (1.0, 4.0), (1.0, 2.0)] {
            view.last_x_range = Some((lo, hi));
            let points = view.decimated(&cache, columns);
            assert_eq!(points[0].len(), 1);
            let mut x: Vec<f64> = points[0][0].iter().map(|p| p[0]).collect();
            x.sort_by(f64::total_cmp);
            let column = (hi - lo) / columns as f64;
            let (first, last) = (x[0], x[x.len() - 1]);
            assert!(
                (lo - column..=lo + column).contains(&first)
                    && (hi - column..=hi + column).contains(&last),
                "zoom {lo}..{hi}: {} points from {first} to {last}",
                x.len()
            );
            let gap = x.windows(2).map(|w| w[1] - w[0]).fold(0.0, f64::max);
            assert!(gap <= 2.0 * column, "zoom {lo}..{hi}: gap of {gap}");
        }
        view.place_x(0, 3.5);
        let r = view.readout(&plot, &cache.traces);
        assert_eq!(value_of(&r, "  v(out) @X1"), "3.5 V");
    }

    #[test]
    fn a_sweep_that_restarts_is_drawn_run_by_run() {
        // Two sweeps of the same source, as a DC sweep over two sources returns them, upward
        // and downward.
        let upward: Vec<f64> = (0..=50).map(|i| f64::from(i) * 0.1).collect();
        let downward: Vec<f64> = upward.iter().rev().copied().collect();
        for one in [upward, downward] {
            let xs: Vec<f64> = one.iter().chain(&one).copied().collect();
            let second = one.iter().map(|x| x + 10.0);
            let ys: Vec<f64> = one.iter().copied().chain(second).collect();
            let plot = sweep(xs, ys);
            let mut view = view_of(&plot);
            let cache = view.cached_traces(&plot);
            assert_eq!(cache.traces[0].order, XOrder::Unordered);
            let lines = view.decimated(&cache, 1000);
            assert_eq!(lines[0].len(), 2, "one line per sweep");
            for (line, offset) in lines[0].iter().zip([0.0, 10.0]) {
                assert_eq!(line.len(), 51);
                assert!(line.windows(2).all(|w| w[0][0] < w[1][0]), "ascending");
                assert!(line.iter().all(|p| (p[1] - p[0] - offset).abs() < 1e-9));
            }
            view.place_x(0, 2.5);
            view.place_x(1, 3.5);
            let r = view.readout(&plot, &cache.traces);
            for key in ["  v(out) @X1", "  v(out) @X2"] {
                assert_eq!(
                    value_of(&r, key),
                    "not available: X is not in one direction"
                );
            }
            assert_eq!(
                value_of(&r, "ΔX"),
                "1 V",
                "the cursors themselves still read"
            );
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
        assert!(points[0][0].len() <= 4 * 1000 + 4);
        assert!(points[0][0].iter().any(|p| p[1] == 50.0), "spike kept");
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
