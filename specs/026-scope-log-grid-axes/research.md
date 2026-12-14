# Research: Oscilloscope Log Grid, Signal Axis Choice, Stable Cursors

## R1: Why the view changes while a cursor is used (spec item 3)

- **Finding**: `draw.rs` adds each cursor as a `VLine` or `HLine` plot item. In `egui_plot` 0.38 the bounds of an item (`PlotItem::bounds`) are merged into the auto bounds; a `VLine` reports its X as a bound and an `HLine` its Y (`items/line.rs`). With auto bounds on (after a reset, or whenever a signal is shown or hidden), the view is refitted to include the cursor, so an X cursor changes the X range and a Y cursor the Y range, depending on the kind.
- **Decision**: paint the cursor lines directly with the painter, clipped to the plot area, after `Plot::show`, as `paint_cursor_labels` already does for the labels. They then never take part in the bounds.
- **Alternatives**: switch auto bounds off after the first frame (rejected: it breaks the refit after signals change, which users rely on); clamp the bounds back each frame (rejected: it fights the library and flickers).

## R2: Logarithmic grid (item 1)

- **Qucs-S rule**: `Diagram::calcAxisLogScale` starts at the first multiple of the power of ten at or above the low limit, and the loop steps through 1..9 × 10ⁿ, drawing a grid line at each, with labels on the decades (`zD < 1.5 * zDstep`). Source: `qucs/diagrams/diagram.cpp`, `rectdiagram.cpp`.
- **Decision**: `egui_plot` has `x_grid_spacer` taking `GridInput` and returning `GridMark`s, and weights lines by `step_size`. Its stock `log_grid_spacer` subdivides evenly (powers of the base), which is the defect in the screenshot. A custom spacer returns marks at `n + log10(k)`.
- **Density rule**: drop minor marks when closer than about 6 points on screen; if decades themselves are too close, thin them by a whole number of decades.
- **Alternatives**: draw the grid by hand with the painter (rejected: loses the library's fading and label placement).

## R3: Axis and plot controls (items 2 and the stacked view)

- **Decision**: at the right end of a checked row, between the name and **Only**: a plot selector (*Main*, *Plot 2*, ..., *New plot*) and an `[L|R]` toggle. They show the current placement and need one or two clicks.
- **Alternatives**: right-click menu (hides the current choice, hard to discover); a single combo with entries like "Plot 2 – Right" (fewer controls but harder to read). Both are in [mockups.md](mockups.md).
- **Width**: `row_overhead` in `signal_list.rs` grows by the control widths so long names still truncate with a tip.

## R4: One unit per axis, stacked plots with two axes

- **User decision (2026-12-08)**: an axis must not mix units; to show another unit the user stacks the signal. Stacked plots must accept left and right axes, as other simulators do, and a signal must be able to go there and come back.
- **Finding**: `PaneSpec` and `Pane` carry a unit and stacked plots have a left axis only (`AxisAssignment { left: unit, ..default }`); the plot ids, the right-axis zoom (`view.right_view`) and `YCursor.pane` are keyed by unit. Stacked plots hold all signals of one unit.
- **Decision**: key plots by `PlotId`, give each plot a full `AxisAssignment`, and build plots from per-signal placements. Plots with no members are not built. `right_view` becomes per plot.
- **Alternatives**: keep one plot per unit and only add sides (rejected: the user wants to stack a signal and return it, and to put two voltages in separate plots); allow mixed units with an unlabeled axis (rejected by the user).
- **Open point**: 003 FR-007a lets several units share the right axis when signals are not placed. It is kept for unplaced signals; the user's rule is applied to choices. See Assumptions in the spec.

## R5: Performance

Per-frame cost is one spacer call (under a few hundred marks) and two line paints. The existing perf tests are extended (see plan, Principle X).
