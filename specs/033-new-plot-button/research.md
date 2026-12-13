# Research: New Plot Button

## R1. How an empty plot can exist
**Decision**: `PlotView` keeps `pending_slot: Option<PlotSlot>`, the slot of an empty plot the user asked for. `build_plots` (`axes.rs`) adds a `PlotBuild` with no members for it, and `plot_plans` (`view.rs`) keeps a plot that is the pending slot instead of skipping it. The pending marker is cleared when a signal is placed in that slot.
**Rationale**: Today a plot exists only through the placements of its signals (`free_slot`, `build_plots`, `plot_plans` all derive from `placements`), so an empty plot has nowhere to live. One small piece of state is the least invasive way; placements and their persistence are untouched.
**Alternatives**: a placeholder pseudo-signal (pollutes traces, math, export); a `Vec` of pending slots (the spec allows one empty plot at a time, so an `Option` suffices and encodes the rule in the type).

## R2. Lifetime of the empty plot
**Decision**: it stays until a signal is sent to it. If that signal later leaves, the plot goes away as today (FR-006). Hide all and a new simulation keep it; only filling it clears the marker.
**Rationale**: simplest rule matching the spec; the button is disabled while it waits, so it cannot pile up. No removal control is requested.

## R3. Selector and button state
**Decision**: `free_slot` also skips the pending slot; the button is enabled when `pending_slot` is `None` and `free_slot()` is `Some`. The per-signal `plots` list includes the pending slot, always `Ok`, since an empty plot has free axes. `SignalPlacement::new_slot` and the "New plot" entry in `placement_controls` are removed.
**Hover text**: disabled reasons: "An empty plot is waiting for a signal" / "No room for more plots".

## R4. Drawing an empty plot
**Decision**: reuse the existing empty-plot path (`PlotPlan::default()` with default axes); the plot shows grid and X axis shared with the others, no traces. Verified in implementation by a kittest frame test.
**Risk**: cursor and Y-zoom code that assumes a member per plot; covered by tests with an empty pending plot.

## R5. Versioning, manual, identity
0.6.8 -> 0.6.9 with `Cargo.lock` (VII). `docs/manual/plot-pane.md` (line ~110) rewritten; the stacked-axes screenshot is unchanged in content but a new screenshot of the action row is added (VIII). Icon/thumbnail: no change (IX).
