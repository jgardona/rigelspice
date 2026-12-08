# Implementation Plan: Oscilloscope Log Grid, Signal Axis Choice, Stable Cursors

**Branch**: `enhancement/making-oscope-better` | **Date**: 2026-12-08 | **Spec**: [spec.md](spec.md)

**Input**: Feature specification from `/specs/026-scope-log-grid-axes/spec.md`

## Summary

Three changes to the plot pane (`src/ui/plot_pane/`):

1. **Log grid**: a custom X grid for logarithmic axes with lines at 1–9 × 10ⁿ, decade lines strongest, as in Qucs-S (`diagrams/diagram.cpp`, `calcAxisLogScale`, `rectdiagram.cpp`).
2. **Axis choice and stacked plots**: a per-signal placement (plot and side), stored in the plot view and shown on checked rows of the signal list as a plot selector and an `[L|R]` toggle. Each plot, main or stacked, gets a left and a right axis; an axis holds one unit when the user places signals, so a signal of another unit is stacked in a plot of its own and can be sent back.
3. **Stable cursors**: the cursors are drawn as `VLine`/`HLine` plot items, and `egui_plot` includes the bounds of every item when it fits the view automatically. A `VLine` extends the X range, an `HLine` the Y range, which is the "zoom depends on the cursor kind" the user sees. The fix is to paint the cursor lines outside the plot items (as the labels already are), so they never take part in the bounds. Details in [research.md](research.md).

## Technical Context

**Language/Version**: Rust, edition 2024, stable toolchain (workspace version 0.6.1 → 0.6.2: before 1.0.0 a backward-compatible change is a PATCH, Constitution VII)

**Primary Dependencies**: existing only (`eframe`/`egui` 0.37, `egui_plot` 0.38); no new dependency

**Storage**: none new; the axis choice lives in the view state and is not saved in circuit files

**Testing**: `cargo test` — unit tests beside the code in `plot_pane/*`, integration tests in `tests/` with `egui_kittest`, release-only frame-time tests in `tests/plot_perf.rs`

**Target Platform**: Linux desktop (as the app)

**Project Type**: desktop application with a core library crate; this feature touches the UI crate only

**Performance Goals**: 60 fps (95th percentile ≤ 16.7 ms) while zooming, dragging cursors and opening the signal list (Principle X)

**Constraints**: the grid code runs every frame, so it must allocate little and produce at most a few hundred marks

**Scale/Scope**: about 8 source files in `plot_pane`, one manual page, no data format change

## Constitution Check

| Principle | Status |
|-----------|--------|
| I English | Pass |
| II Rust | Pass: no `unsafe`, no new dependency |
| III Idiomatic | Pass: a `Side` enum instead of flags; docs on new public items; clippy clean |
| IV SOLID | Pass: grid marks come from one pure function; axis assignment keeps one responsibility; no new trait |
| V Tests | Pass: unit tests for marks and assignment, integration tests for the three behaviours; grid expected values come from the Qucs-S rule (recorded in the tests); cursor regression test fails without the fix |
| VI Modular | Pass: new `log_grid.rs` module inside `plot_pane`, small public API |
| VII Versioning | Pass: bump to 0.6.2 with `Cargo.lock` in the commit |
| VIII Manual | Planned: `plot-pane.md` and `measurements.md` updated, with new or refreshed screenshots and text alternatives |
| IX Identity | Review planned: the icon and thumbnail show a generic waveform theme; expected no change, outcome recorded in tasks |
| X 60 fps | Planned: extend `tests/plot_perf.rs` with a log-axis plot, a stacked plot with both axes and cursor drags, and the signal list with the toggles, checking 16.7 ms |
| Qucs-S reference | Cited above and in research; the rule is re-expressed, no code copied |

No violations; Complexity Tracking is empty. Post-design re-check: unchanged.

## Project Structure

### Documentation (this feature)

```text
specs/026-scope-log-grid-axes/
├── plan.md
├── spec.md
├── mockups.md
├── research.md
├── data-model.md
├── quickstart.md
├── contracts/
│   └── ui.md
└── checklists/requirements.md
```

### Source Code (repository root)

```text
src/ui/plot_pane/
├── log_grid.rs      # NEW: marks and labels of a logarithmic axis
├── axes.rs          # Side, Placement, PlotId, side_options, axis assignment from placements
├── draw.rs          # custom x grid, cursors painted outside the plot items, right axis in stacked plots
├── cursors.rs       # cursor lines painter, drag unchanged
├── signal_list.rs   # plot selector and [L|R] toggle on checked rows
├── view.rs          # placement state, pane keys
├── spectrum_plot.rs # same grid and cursor painting for the spectrum plot
└── mod.rs
tests/
├── plot_axes_and_cursors.rs   # NEW integration tests
└── plot_perf.rs               # extended
docs/manual/plot-pane.md, measurements.md   # updated
```

**Structure Decision**: all code stays in the UI crate under `plot_pane`; the one new module holds pure grid logic so that it is testable without a window.

## Design Decisions

- **Grid.** `egui_plot` plots a log axis as `log10(value)`, so the decades fall on integers. The new spacer returns, for the visible range of exponents, marks at `n + log10(k)`, `k = 1..9`: `step_size` large for `k = 1`, small otherwise, so the library paints the decade lines stronger. When the screen distance between neighbouring marks is under a minimum, it keeps only decade marks, then every k-th decade. Below one decade of range the labels move to the minor marks that fit. Labels use the existing engineering formatter.
- **Placement.** `Side { Left, Right }` and `PlotSlot` (the main plot, or a numbered stacked plot). The view keeps `HashMap<String, Placement>` keyed by signal name, with `Placement { plot: Option<PlotSlot>, side: Option<Side> }`; `None` means automatic (today's rule: by unit). Placements stay when a signal is hidden or re-run, and are dropped when the signal no longer exists.
- **One unit per axis.** `AxisAssignment.left` stays a single `Unit` (the research R4 of the first draft, mixed units on the left, is withdrawn). A pure function `side_options(plot, signal)` answers which sides a signal may take, by comparing its unit with those already on each side of the plot; the list disables a side that would mix and gives the unit in the tip. The automatic placement of 003 (several units sharing the right axis) is untouched for unplaced signals.
- **Stacked plots.** `pane_specs` builds the plots from the placements: the main plot for signals with no stacked slot (or all unplaced ones in the combined layout), one plot per numbered slot, and, in the stacked layout of 003, one automatic plot per unit for unplaced signals. Each `PaneSpec` now carries a full `AxisAssignment` (left and right with the map), not a left unit only, so stacked plots draw the right axis and its gestures like the main one. A plot with no members is not built, which removes it; its slot number is reused. Plots share X axis, zoom and cursors through the existing `link_axis`/`link_cursor`.
- **Plot identity.** `PlotId` (an automatic unit plot or a numbered slot, or the main plot) replaces the unit as the key of `Pane`, plot widget ids, the right-axis view, and `YCursor.pane`. Removing the last signal of a plot removes the cursors placed in it (003 FR-024, FR-007b).
- **Signal list.** A checked row gets a plot selector (*Main*, *Plot 2*, ..., *New plot*) and an `[L|R]` toggle before **Only**; `row_overhead` grows by their width and names truncate first. The layout switch of 003 stays.
- **Cursors.** `HLine`/`VLine` items are removed; the cursor lines are painted with the plot painter, clipped to the plot area, in the same colour. Dragging, snapping and keyboard placement are unchanged. A deliberate zoom is held by the explicit bounds the code already sets.
- **Right-axis zoom.** The right-axis map (`AxisMap`, `RightView`) is kept per plot, so each stacked plot with a right axis zooms it alone.

## Complexity Tracking

Empty.
