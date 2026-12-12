# Research: Simulation List in the Bottom Panel

## R1. Where the list goes

**Decision**: a new **Results** tab, placed after Simulation in the strip (maintainer's decision, 2026-12-12, after seeing the first version).

**Rationale**: the first version put the list between the status line and the log of the Simulation tab and it took too much room from the log. A tab of its own gives each its full space and matches how Operating Point already works. With four tabs the strip can exceed a small panel's width, so the retract arrow is laid out first and stays in view.

**Alternatives considered**: the list inside the Simulation tab (rejected by the maintainer: too much space together with the log); a Results toggle beside Stop (swaps the log and the list in one tab, unlike every other tab).

## R2. Shape of the list

**Decision**: a table in the manner of the Operating Point tab (maintainer's request, 2026-12-12: "a list similar to the operating point"): heads Name and Kind, full-width rows painted with the selection fill, drawn with `show_rows`. The full name is on hover.

**Rationale**: satisfies "a list" ("simple lists" in the maintainer's words) and needs no cap now that the list has the whole tab.

**Alternatives considered**: a row of chips (not a list, wraps unpredictably); the drop-down again (what the request moves away from).

## R3. Choosing a plot while the plot pane is hidden

**Decision**: choosing a plot result turns `plot_visible` on.

**Rationale**: the designer chose to see that result; showing nothing would look like a failed click. `plot_visible` is a user setting, so this only reverses a hide the designer made earlier, and F6 hides it again.

**Alternatives considered**: leave it hidden and say so on the status bar (an extra step for the common case).

## R4. The pane while an operating point is shown

**Decision**: not drawn. `show_plot_panel` takes `hide` instead of `fit`; the size in `settings.plot_size` is neither read nor written, as in spec 029.

**Rationale**: without the selector the retracted row would be an empty strip.

**Alternatives considered**: keep the row with a label "Operating Point" (duplicates the list and the tab name).

## R5. How the result shown changes

**Decision**: a new `PlotView::select_plot(index)` that sets `plot_index` and, only when it changed, sets `reset = true` and `last_x_range = None` (the two effects of the old drop-down). The list raises `Command::ShowResult(index)`; the application calls the method, then switches `bottom.tab` to the Operating Point tab for an operating point when the panel is open, and applies R3 for a plot.

**Rationale**: `plot_index` is already the single source for probes, meters, export and the plot; one method keeps the old effects in one place.

**Alternatives considered**: let the list write `plot_index` through a `&mut` (the bottom panel would depend on the plot view, against the existing split where it gets plain data).

## R6. Spec 029 tests

**Decision**: tests that counted selectors or measured the selector-only pane are rewritten for the new behavior (no selector; pane absent for an operating point; pane at its former size after choosing a plot). Their intent (SC-003, FR-004) is kept.

## R7. Manual and pictures

**Decision**: update `simulation.md` (the list) and `plot-pane.md` (no selector; the pane gone while an operating point is shown); regenerate the affected images with `tests/manual_screenshots.rs`, each with a text alternative.
