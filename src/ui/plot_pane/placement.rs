//! Where the user puts a signal: the plot and the axis (spec 026, FR-006 to FR-011d).
//!
//! The choices are kept by signal name in the [`PlotView`], so that they outlive hiding a signal
//! and running the simulation again. The rule behind them is that an axis holds one unit: a
//! choice that would put a second unit on an axis is refused, and the user stacks the signal in a
//! plot of its own instead.
//!
//! Math signals are traces like the others and are placed in the same way. The spectrum view
//! (`spectrum_view`) draws one plot with one level axis in decibels, so it has no placements: its
//! signals are always in that plot (spec 026, FR-015).

use std::collections::{BTreeMap, HashMap};
use std::sync::Arc;

use rigelspice_core::signal::unit::Unit;

use super::ac::AcQuantity;
use super::axes::{Placement, PlotSlot, Side, side_options};
use super::traces::TraceCache;
use super::view::{Layout, PlotView};

/// The most plots that the user can stack, the main plot included.
const MAX_SLOTS: u8 = 8;

/// What the signal list needs to show about a displayed signal.
#[derive(Clone, Debug, PartialEq)]
pub(super) struct SignalPlacement {
    /// The plot that the signal is in.
    pub slot: PlotSlot,
    /// The axis that it is drawn against now.
    pub side: Side,
    /// Whether the axis can be chosen: not in the layout of one plot per unit.
    pub side_editable: bool,
    /// For each side, whether the signal may go there, or the unit that is in the way.
    pub sides: [(Side, Result<(), Unit>); 2],
    /// The plots that the signal may go to, with the unit in the way for those it may not.
    pub plots: Vec<(PlotSlot, Result<(), Unit>)>,
    /// The number that a new plot would get, when there is room for one.
    pub new_slot: Option<PlotSlot>,
}

impl PlotView {
    /// Where the signal is: the plot and the axis the user chose, if any.
    pub fn placement(&self, signal: &str) -> Placement {
        self.placements.get(signal).copied().unwrap_or_default()
    }

    /// The lowest number of a stacked plot that no signal is placed in, or `None` when there are
    /// as many plots as the pane keeps.
    pub fn free_slot(&self) -> Option<PlotSlot> {
        (2..=MAX_SLOTS)
            .filter_map(PlotSlot::stacked)
            .find(|slot| self.placements.values().all(|p| p.slot != *slot))
    }

    fn store(&mut self, signal: &str, placement: Placement) {
        if placement == Placement::default() {
            self.placements.remove(signal);
        } else {
            self.placements.insert(signal.to_owned(), placement);
        }
        // The axes fit the new arrangement, and the X range on screen stays.
        self.zoom_request = self.last_x_range;
        self.refit_y = true;
        self.y_request = None;
        self.reset_right_views();
    }

    /// What the signal list shows for `signal`; `None` when the signal has no trace on show.
    pub(super) fn signal_placement(&self, signal: &str) -> Option<SignalPlacement> {
        self.signal_placement_in(&self.placement_index()?, signal)
    }

    /// Indexes the traces on show, so that the rows of a long signal list are answered without
    /// searching them all.
    pub(super) fn placement_index(&self) -> Option<PlacementIndex> {
        let cache = Arc::clone(self.trace_cache.as_ref()?);
        let mut by_signal: HashMap<String, Vec<usize>> = HashMap::new();
        for (i, t) in cache.traces.iter().enumerate() {
            by_signal.entry(t.name.clone()).or_default().push(i);
            if let Some(signal) = AcQuantity::strip(&t.name) {
                by_signal.entry(signal.to_owned()).or_default().push(i);
            }
        }
        let mut place = vec![None; cache.traces.len()];
        let mut counts: HashMap<(PlotSlot, Side), BTreeMap<Unit, usize>> = HashMap::new();
        for plot in &cache.plots {
            for (&m, &side) in plot.members.iter().zip(&plot.sides) {
                place[m] = Some((plot.slot, side));
                *counts
                    .entry((plot.slot, side))
                    .or_default()
                    .entry(cache.traces[m].unit)
                    .or_default() += 1;
            }
        }
        Some(PlacementIndex {
            cache,
            by_signal,
            place,
            counts,
        })
    }

    /// What the signal list shows for `signal`, looked up in `index`.
    pub(super) fn signal_placement_in(
        &self,
        index: &PlacementIndex,
        signal: &str,
    ) -> Option<SignalPlacement> {
        let mine = index.by_signal.get(signal)?;
        let first = *mine.first()?;
        let own: Vec<Unit> = mine.iter().map(|&i| index.cache.traces[i].unit).collect();
        let slot = self.placement(signal).slot;
        let (here, side) = index.place[first]?;
        let options = |plot: PlotSlot| {
            side_options(
                &index.others(plot, Side::Left, mine),
                &index.others(plot, Side::Right, mine),
                &own,
            )
        };
        let sides = options(here);
        let mut slots: Vec<PlotSlot> = index
            .cache
            .plots
            .iter()
            .filter(|p| !p.members.is_empty())
            .map(|p| p.slot)
            .collect();
        slots.push(PlotSlot::MAIN);
        slots.push(slot);
        slots.sort();
        slots.dedup();
        let plots = slots
            .into_iter()
            .map(|s| {
                let exists = index.cache.plots.iter().any(|p| p.slot == s);
                let verdict = match options(s) {
                    // The main plot of the layout by unit takes any signal.
                    _ if s == PlotSlot::MAIN && self.layout == Layout::Stacked => Ok(()),
                    _ if !exists => Ok(()),
                    [(_, Ok(())), _] | [_, (_, Ok(()))] => Ok(()),
                    [(_, Err(unit)), _] => Err(unit),
                };
                (s, verdict)
            })
            .collect();
        Some(SignalPlacement {
            slot,
            side,
            side_editable: !(slot == PlotSlot::MAIN && self.layout == Layout::Stacked),
            sides,
            plots,
            new_slot: self.free_slot(),
        })
    }

    /// Puts `signal` on `side` of its plot. Nothing happens, and `false` is returned, when the side
    /// holds another unit.
    pub fn set_side(&mut self, signal: &str, side: Side) -> bool {
        let Some(state) = self.signal_placement(signal) else {
            return false;
        };
        if !state.side_editable || state.sides.iter().any(|(s, ok)| *s == side && ok.is_err()) {
            return false;
        }
        let mut placement = self.placement(signal);
        placement.side = Some(side);
        self.store(signal, placement);
        true
    }

    /// Sends `signal` to the plot in `slot`, which is made when there is none. It takes the left
    /// axis of a stacked plot, or the right one when the left holds another unit. Back in the main
    /// plot it takes the axis it had there, if that is still free of other units. Nothing happens,
    /// and `false` is returned, when no axis of the plot is free of other units.
    pub fn send_to_plot(&mut self, signal: &str, slot: PlotSlot) -> bool {
        let Some(state) = self.signal_placement(signal) else {
            return false;
        };
        let old = self.placement(signal);
        if old.slot == slot {
            return true;
        }
        if state.plots.iter().any(|(s, ok)| *s == slot && ok.is_err()) {
            return false;
        }
        let mut placement = Placement { slot, ..old };
        if old.slot == PlotSlot::MAIN {
            placement.main_side = old.side;
        }
        placement.side = if slot == PlotSlot::MAIN {
            old.main_side
        } else {
            self.first_free_side(signal, slot)
        };
        self.store(signal, placement);
        true
    }

    /// The first side of the plot in `slot` that `signal` may take: the left one when it is free of
    /// other units, else the right one. `None` when neither is; a plot that does not exist yet is
    /// free on both.
    fn first_free_side(&self, signal: &str, slot: PlotSlot) -> Option<Side> {
        let index = self.placement_index()?;
        let mine = index.by_signal.get(signal)?;
        let own: Vec<Unit> = mine.iter().map(|&i| index.cache.traces[i].unit).collect();
        side_options(
            &index.others(slot, Side::Left, mine),
            &index.others(slot, Side::Right, mine),
            &own,
        )
        .into_iter()
        .find_map(|(side, ok)| ok.is_ok().then_some(side))
    }
}

/// The traces on show by signal, and the units on the sides of each plot (see
/// [`PlotView::placement_index`]).
pub(super) struct PlacementIndex {
    cache: Arc<TraceCache>,
    /// The traces of each signal, by the name of the signal and by the name of the trace.
    by_signal: HashMap<String, Vec<usize>>,
    /// Per trace, the plot and the axis that it is drawn on.
    place: Vec<Option<(PlotSlot, Side)>>,
    /// Per side of a plot, how many traces of each unit are on it.
    counts: HashMap<(PlotSlot, Side), BTreeMap<Unit, usize>>,
}

impl PlacementIndex {
    /// Whether `signal` has a trace on show, and so a place in a plot.
    pub(super) fn shows(&self, signal: &str) -> bool {
        self.by_signal.contains_key(signal)
    }

    /// The units on a side of a plot, without the traces `mine`.
    fn others(&self, slot: PlotSlot, side: Side, mine: &[usize]) -> Vec<Unit> {
        let Some(counts) = self.counts.get(&(slot, side)) else {
            return Vec::new();
        };
        counts
            .iter()
            .filter(|(unit, count)| {
                let own = mine
                    .iter()
                    .filter(|&&i| {
                        self.place[i] == Some((slot, side)) && self.cache.traces[i].unit == **unit
                    })
                    .count();
                **count > own
            })
            .map(|(unit, _)| *unit)
            .collect()
    }
}

#[cfg(test)]
mod tests {
    use super::super::fixtures::*;
    use super::*;

    /// A view of a voltage on the left and a current on the right, and a second voltage.
    fn view() -> PlotView {
        let plot = plot_of(&["v(out)", "i(v1)", "v(in)"]);
        let mut view = view_of(&plot);
        view.cached_traces(&plot);
        view
    }

    #[test]
    fn a_side_that_holds_another_unit_is_refused() {
        let mut view = view();
        // v(out) and v(in) are on the left, i(v1) on the right.
        let state = view.signal_placement("v(in)").expect("displayed");
        assert_eq!(state.side, Side::Left);
        assert_eq!(state.sides[1].1, Err(Unit::Ampere));
        assert!(
            !view.set_side("v(in)", Side::Right),
            "amperes are in the way"
        );
        assert_eq!(view.placement("v(in)"), Placement::default());
        // The current may not take the left axis either.
        assert!(!view.set_side("i(v1)", Side::Left));
    }

    #[test]
    fn a_signal_may_take_the_free_side() {
        let plot = plot_of(&["v(out)", "v(in)"]);
        let mut view = view_of(&plot);
        view.cached_traces(&plot);
        assert!(view.set_side("v(in)", Side::Right));
        let cache = view.cached_traces(&plot);
        assert_eq!(cache.axes.right, [Unit::Volt], "a right axis appears");
        assert!(cache.axes.map.is_some());
        assert!(view.set_side("v(in)", Side::Left));
        let cache = view.cached_traces(&plot);
        assert!(
            cache.axes.right.is_empty() && cache.axes.map.is_none(),
            "and goes again"
        );
    }

    #[test]
    fn a_signal_sent_to_a_new_plot_returns_to_the_main_plot_with_its_side() {
        let plot = plot_of(&["v(out)", "i(v1)", "v(in)"]);
        let mut view = view_of(&plot);
        view.cached_traces(&plot);
        let slot = view.free_slot().expect("room for a plot");
        assert_eq!(slot, PlotSlot::stacked(2).unwrap());
        assert!(view.send_to_plot("i(v1)", slot));
        let cache = view.cached_traces(&plot);
        assert_eq!(cache.plots.len(), 2, "the main plot and the new one");
        assert_eq!(cache.plots[1].slot, slot);
        assert_eq!(cache.plots[1].axes.left, Unit::Ampere);
        assert!(view.send_to_plot("i(v1)", PlotSlot::MAIN));
        let cache = view.cached_traces(&plot);
        assert_eq!(cache.plots.len(), 1, "the plot has gone");
        assert_eq!(view.placement("i(v1)"), Placement::default());
    }

    #[test]
    fn a_plot_with_other_units_on_both_axes_refuses_a_third() {
        let plot = plot_of(&["v(out)", "i(v1)", "v(in)"]);
        let mut view = view_of(&plot);
        view.cached_traces(&plot);
        // The main plot has volts on the left and amperes on the right; a second current may only
        // go to the right.
        let state = view.signal_placement("v(in)").expect("displayed");
        assert_eq!(state.plots[0], (PlotSlot::MAIN, Ok(())));
    }

    #[test]
    fn placements_of_signals_that_are_gone_are_dropped() {
        let plot = plot_of(&["v(out)", "v(in)"]);
        let mut view = view_of(&plot);
        view.cached_traces(&plot);
        view.set_side("v(in)", Side::Right);
        view.on_new_results(&rigelspice_core::sim::ResultSet {
            plots: vec![plot_of(&["v(out)"])],
        });
        assert!(view.placements.is_empty());
    }

    #[test]
    fn a_stacked_plot_has_a_right_axis_of_its_own() {
        let plot = plot_of(&["v(out)", "i(v1)", "v(in)"]);
        let mut view = view_of(&plot);
        let slot = view.free_slot().expect("room");
        assert!(view.send_to_plot("v(in)", slot));
        assert!(view.send_to_plot("v(out)", slot));
        view.cached_traces(&plot);
        // Both volts are on the left of the new plot; one may go to the right.
        assert!(view.set_side("v(in)", Side::Right));
        let cache = view.cached_traces(&plot);
        let stacked = cache.plots.iter().find(|p| p.slot == slot).expect("plot");
        assert_eq!(stacked.axes.left, Unit::Volt);
        assert_eq!(stacked.axes.right, [Unit::Volt]);
        assert!(stacked.axes.map.is_some());
        // The main plot keeps its current alone.
        assert_eq!(cache.plots[0].axes.left, Unit::Ampere);
        assert!(cache.plots[0].axes.right.is_empty());
        // A Y cursor in the stacked plot is read on that plot's two axes.
        view.place_y_in(
            0,
            0.5,
            super::super::axes::PlotKey {
                slot,
                unit: Unit::Volt,
            },
        );
        let readout = view.readout(&plot, &cache.traces);
        assert!(readout.iter().any(|(k, _)| k == "Y1 right"), "{readout:?}");
    }

    #[test]
    fn the_layout_by_unit_keeps_placed_signals_where_they_are() {
        let plot = plot_of(&["v(out)", "i(v1)", "v(in)"]);
        let mut view = view_of(&plot);
        let slot = view.free_slot().expect("room");
        assert!(view.send_to_plot("v(in)", slot));
        view.set_layout(Layout::Stacked);
        let cache = view.cached_traces(&plot);
        let plans = view.plot_plans(&cache.traces, &cache.plots);
        let keys: Vec<_> = plans.iter().map(|p| (p.key.slot, p.key.unit)).collect();
        assert_eq!(
            keys,
            [
                (PlotSlot::MAIN, Unit::Volt),
                (PlotSlot::MAIN, Unit::Ampere),
                (slot, Unit::Volt)
            ],
            "one plot per unit for the signals not placed, then the stacked plot"
        );
        // The signal in the main plot cannot choose its axis there.
        let state = view.signal_placement("v(out)").expect("displayed");
        assert!(!state.side_editable);
    }
}
