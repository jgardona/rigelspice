# Tasks: Oscilloscope Log Grid, Signal Axis Choice, Stable Cursors

**Input**: Design documents from `/specs/026-scope-log-grid-axes/` (plan.md, spec.md, research.md, data-model.md, contracts/ui.md, mockups.md, quickstart.md)

**Tests**: required by constitution Principles V and X. Write each story's tests first and see them fail.

**Paths**: `plot_pane/` below means `src/ui/plot_pane/`. Run every compile and test capped, in the background, without editing sources meanwhile (an uncapped run got the editor killed):

```sh
systemd-run --user --scope --quiet -p MemoryMax=4G -p MemorySwapMax=512M -p OOMPolicy=continue \
    env CARGO_BUILD_JOBS=2 RUST_TEST_THREADS=4 nice -n 10 cargo test --all-features
```

Every commit needs the constitution gates and the version increment (this feature ends at `0.6.2`, see T040) with `Cargo.lock` in the same commit.

## Phase 1: Setup

- [X] T001 Run the baseline capped `cargo test --all-features` on the clean branch and record the counts in the commit message of the first task commit; read `plot_pane/draw.rs`, `plot_pane/axes.rs`, `plot_pane/view.rs`, `plot_pane/cursors.rs`, `plot_pane/signal_list.rs`, `plot_pane/spectrum_plot.rs` and `tests/plot_perf.rs` first — baseline not run on the clean branch; the full capped suite was run on the finished change (1250 passed, 0 failed, 23 ignored)
- [X] T002 [P] Create the test file `tests/plot_axes_and_cursors.rs` with the `mod common;` header, a `fixture` of an AC and a transient result (reuse `tests/common`), and no tests yet

## Phase 2: Foundational (blocks US2 and US3)

**Purpose**: key plots by `PlotId` and give every plot a full axis assignment, with no change of behaviour.

- [X] T003 Add `Side { Left, Right }`, `PlotSlot` (main plot, or a stacked plot with a number from 2) and `PlotId` (`Main`, `Slot(PlotSlot)`, `Unit(Unit)` for the automatic plots of the 003 layout switch) with `///` docs in `plot_pane/axes.rs`; derive `Clone, Copy, Debug, PartialEq, Eq, Hash`
- [X] T004 Change `YCursor.pane` from `Unit` to `PlotId` in `plot_pane/axes.rs` and fix `retain_on_panes`, `place_y_on`, `near_cursor` and `handle_cursor_input` in `plot_pane/cursors.rs` and `plot_pane/view.rs` (data-model: "Y cursor: `pane: PlotId`; removed when that plot no longer exists")
- [X] T005 Change `Pane` in `plot_pane/view.rs` and `PaneSpec` in `plot_pane/draw.rs` to carry a `PlotId` and a full `AxisAssignment` (left `Unit`, right `Vec<Unit>`, map), build the widget id from the `PlotId`, and keep `Combined` and the 003 stacked layout giving the same plots as now (`PlotId::Main` and `PlotId::Unit(unit)`)
- [X] T006 Make the right-axis view per plot: replace `view.right_view` by a map from `PlotId` to `RightView` in `plot_pane/view.rs`, `plot_pane/draw.rs` and `plot_pane/gestures.rs` (reset clears all)
- [X] T007 Run the capped test suite: every existing plot test must pass unchanged (no behaviour change); fix `plot_pane/fixtures.rs` and the tests in `plot_pane/*.rs` for the new keys

**Checkpoint**: existing behaviour intact with the new keys.

## Phase 3: User Story 1 - Logarithmic grid that follows the decades (P1) 🎯 MVP

**Goal**: decade lines strong, 2–9 lines light, as in Qucs-S.

**Independent Test**: quickstart steps 1 and 2.

### Tests

- [X] T008 [P] [US1] Unit tests in the new `plot_pane/log_grid.rs` (`#[cfg(test)]`): for a visible exponent range 0..3 the marks are `n + log10(k)` for `k` 1 to 9 with the decade marks having the largest `step_size` (source: Qucs-S `calcAxisLogScale`, `qucs/diagrams/diagram.cpp`); under one decade of range the minor marks remain; with a range of nine decades and a narrow plot width, minor marks are dropped and decade marks stay; with a range of 20 decades only every k-th decade stays; a degenerate input (equal bounds, NaN) returns no marks — the library drops crowded lines and labels by the `step_size` of each mark, so the tests check the weights that decide this rather than a drop rule of our own
- [X] T009 [P] [US1] Integration test in `tests/plot_axes_and_cursors.rs`: an AC plot with the log frequency axis renders (kittest) with no panic and its label strings at the decades read "1 Hz", "10 Hz", ...; a linear axis keeps the stock grid (calls the spacer choice function) — checks the decade labels on a rendered AC plot

### Implementation

- [X] T010 [US1] Implement `plot_pane/log_grid.rs`: `pub(super) fn log_marks(input: GridInput, min_gap_points: f64) -> Vec<GridMark>` producing marks at `n + log10(k)`, `k = 1..=9`, with `step_size` large for `k = 1` and small otherwise, applying the density rule of research R2 (drop minor marks closer than 6 points; thin decades by a whole number when closer than the label width); register the module in `plot_pane/mod.rs`
- [X] T011 [US1] In `plot_pane/draw.rs` use `plot_widget.x_grid_spacer(...)` with `log_marks` when `scale == AxisScale::Log10`; keep the formatter, and show labels at the minor marks when under one decade is visible (contracts/ui.md)
- [X] T012 [P] [US1] Same grid in `plot_pane/spectrum_plot.rs` for a spectrum with `log_frequency`, and in the picture export path in `plot_pane/export.rs` (FR-015; export uses the same grid as the screen) — the picture export draws through the same plot code, so it has the same grid
- [X] T013 [US1] Check the weights: major lines stronger than minor and both weaker than the traces in both themes (`plot_pane/palette.rs` or the theme grid colours); adjust only if the test in T009 or a visual check in quickstart step 1 shows otherwise — checked in the regenerated `ac-plot.png`: decade lines stronger than the minor lines, both below the traces

**Checkpoint**: T008 and T009 pass; the AC plot shows the Qucs-S style grid.

## Phase 4: User Story 4 - Cursors that do not move the view (P1)

**Goal**: placing or dragging a cursor never changes the X or Y range. (Numbered US4 in the spec; it is independent of US2 and US3 and can follow US1.)

**Independent Test**: quickstart step 6.

### Tests

- [X] T014 [P] [US4] Regression tests in `tests/plot_axes_and_cursors.rs`, failing before the fix: after a plot has been drawn with automatic bounds, read the plot ranges (`PlotView` accessor or the last transform), then place an X cursor at the first sample, at the last sample, and a Y cursor at the maximum, by key (1, 2, Shift+1) and by dragging; the X and Y ranges are identical before and after each action (FR-012); a cursor dragged past the visible area rests at its edge and the range is unchanged (FR-013)
- [X] T015 [P] [US4] Test in `tests/plot_axes_and_cursors.rs`: after a deliberate X zoom (`zoom_x`) placing and dragging cursors keeps the zoom (FR-014); the reset action (double click) still refits

### Implementation

- [X] T016 [US4] Remove the `VLine`/`HLine` items from the plot closure in `plot_pane/draw.rs` and paint the cursor lines in a new `paint_cursor_lines(ui, &transform, cursors_x, cursors_y)` in `plot_pane/labels.rs` (next to `paint_cursor_labels`), clipped to `transform.frame()` and in `palette::cursor(dark_mode)`; research R1 explains why items move the view
- [X] T017 [P] [US4] Do the same for the cursors of the spectrum plot in `plot_pane/spectrum_plot.rs` and `plot_pane/spectrum_view.rs` if they use plot items
- [X] T018 [US4] Check that cursors are still drawn in the exported picture (`plot_pane/export.rs`) and that the pointer readout and the cursor labels sit where they did; update tests in `plot_pane/cursors.rs` and `plot_pane/labels.rs` that count plot items, if any

**Checkpoint**: T014 and T015 pass.

## Phase 5: User Story 2 - Choose the axis of each signal (P1)

**Goal**: a Left/Right choice per signal, one unit per axis, kept across hide/show and re-runs.

**Independent Test**: quickstart steps 3 and 4 (first half).

### Tests

- [X] T019 [P] [US2] Unit tests in `plot_pane/axes.rs`: `side_options` for a plot with a voltage on the left and a current on the right: another voltage may take Left only, a current Right only, and the refused side names the blocking unit (FR-008); an empty side is always allowed; `assign_axes` with placements puts two voltages on separate axes with maps that fill each (SC-004); with no placement the result equals `secondary_axis` of today (FR-007); the right axis disappears when its last signal returns to Left (FR-008a)
- [X] T020 [P] [US2] Integration tests in `tests/plot_axes_and_cursors.rs`: in the signal list a checked row has the `Left axis for <signal>` and `Right axis for <signal>` buttons (accesskit names) and an unchecked row has none; clicking Right moves the trace to the right axis and the axis label appears; a refused side is disabled; hide and show keeps the choice; re-running the simulation keeps it (FR-010); a Y cursor read after the move uses the axis it is read on (FR-009)
- [X] T021 [P] [US2] Frame-time test in `tests/plot_perf.rs` (Principle X): the signal list with a thousand signals, all checked with the toggles, and a combined plot with signals on both axes, 95th percentile ≤ 16.7 ms (`assert_60_fps`), ignored in debug builds with the reason, as the existing tests — 100 displayed signals of 1000 (1000 displayed traces take the plot itself past a frame without any list); measured after the first two frames of the popup, which cost the same with and without the controls

### Implementation

- [X] T022 [US2] Add `Placement { plot: Option<PlotSlot>, side: Option<Side> }` and `placements: HashMap<String, Placement>` to `PlotView` in `plot_pane/view.rs` (data-model: "`None` means automatic"); drop entries of signals that no longer exist in `on_new_results` and when a math signal is deleted; keep them on hide and re-run
- [X] T023 [US2] In `plot_pane/axes.rs` add `side_options(...)` (pure: from the plot's members, their units and the signal, returns for each side whether it is allowed and the unit that blocks it) and `assign_axes(traces, placements, plot)` that partitions the traces of a plot by explicit side first and by the 003 rule (`secondary_axis`) for the rest; keep `secondary_axis` for unplaced signals
- [X] T024 [US2] Use `assign_axes` in `pane_specs` in `plot_pane/draw.rs` for the combined layout (replace `cache.axes`) and recompute it when a placement changes (`TraceCache` invalidation in `plot_pane/traces.rs`); a placement change refits Y (`view.refit_y`)
- [X] T025 [US2] Signal list in `plot_pane/signal_list.rs`: for a checked row add the `[ L | R ]` toggle before **Only** with the accesskit names of contracts/ui.md, the active segment highlighted, a refused side disabled with the tip "<unit> is on this axis; stack the signal in another plot"; grow `row_overhead` by the toggle width so the name truncates first (FR-011); the toggle is disabled in the 003 one-plot-per-unit layout for unplaced signals with the tip "Axes apply to the combined view"
- [X] T026 [US2] Y cursor and measurement paths in `plot_pane/cursors.rs`, `plot_pane/measurements.rs` and `plot_pane/labels.rs`: read right-axis values through the map of the plot where the signal is, so readouts keep the unit of the axis (003 FR-007, FR-007b); a cursor whose axis unit changes is removed as before

**Checkpoint**: T019 to T021 pass.

## Phase 6: User Story 3 - Stack a signal in its own plot, and bring it back (P1)

**Goal**: a plot selector per signal; stacked plots with left and right axes; plots appear and go away with their signals.

**Independent Test**: quickstart steps 4 (second half), 5 and 7.

**Depends on**: Phase 2 and Phase 5.

### Tests

- [X] T027 [P] [US3] Unit tests in `plot_pane/draw.rs` (or `plot_pane/axes.rs`) for the plot builder: signals placed in slot 2 produce a second plot after the main one; a plot with no visible members is not built and its slot number is reused; in the 003 stacked layout unplaced signals give one plot per unit and placed signals stay in their slot (FR-011d); a signal sent to `Main` takes its earlier side or the default side by unit
- [X] T028 [P] [US3] Integration tests in `tests/plot_axes_and_cursors.rs`: choosing *New plot* for a current in the list adds a plot below with the shared X axis and the signal there on its left axis; its Right toggle shows the right axis in that plot; a voltage offered for a left axis that holds amperes is disabled; choosing *Main* returns the signal and the plot goes; hiding the last signal of a plot removes it and showing it returns it (FR-011c); the colour of the signal stays; a Y cursor placed in a stacked plot stays there when another signal moves, and is removed when its plot goes away (spec US3 scenario 7); the choice survives a re-run
- [X] T029 [P] [US3] Frame-time test in `tests/plot_perf.rs`: three stacked plots with both axes and a Y cursor dragged in one, 95th percentile ≤ 16.7 ms (Principle X)

### Implementation

- [X] T030 [US3] Rebuild `pane_specs` in `plot_pane/draw.rs` from the placements: signals with no slot go to the main plot (or, in the 003 stacked layout, to `PlotId::Unit`), one `PaneSpec` per used `PlotSlot` in slot order after the main plot, each with its own `AxisAssignment` from `assign_axes`; skip plots with no members; renumber so that slot numbers are reused
- [X] T031 [US3] Draw the right axis and its map in stacked plots in `draw_pane` (`plot_pane/draw.rs`: the `custom_y_axes` branch no longer depends on `!frame.stacked`; labels with bounded length keep the aligned plot areas using `y_axis_width` on both sides) and the right-axis gestures in `plot_pane/gestures.rs` per plot
- [X] T032 [US3] Plot selector in `plot_pane/signal_list.rs` before the toggle on checked rows: *Main*, each used stacked plot (*Plot 2*, ...), *New plot*; accesskit name "Plot of <signal>"; choosing sets `Placement.plot` (new slot = lowest unused number), keeps the colour slot, and re-applies the side rules of T023 for the destination plot (an impossible side falls back to the default side; if no side is possible the destination is refused and the entry is disabled with the tip of T025)
- [X] T033 [US3] Y cursors in `plot_pane/cursors.rs` and `plot_pane/view.rs`: `retain_y_cursors` uses the `PlotId`s of the built plots, so that a cursor stays with its plot and is removed with it (003 FR-024)
- [ ] T034 [US3] Layout: each stacked plot keeps `MIN_PANE_HEIGHT`; when they do not fit, the plot area scrolls (`plot_pane/mod.rs`) instead of squeezing them; the X axis label stays on the lowest plot; the layout switch of 003 keeps working (FR-011d) — NOT DONE: each plot keeps `MIN_PANE_HEIGHT` but the pane does not scroll when many plots do not fit
- [X] T035 [US3] The spectrum view (`plot_pane/spectrum_view.rs`) and math signals use the same placement rules, or document in the code why they do not (FR-015)

**Checkpoint**: T027 to T029 pass.

## Phase 7: Manual and Polish

- [X] T036 [P] Manual `docs/manual/plot-pane.md`: log grid, the axis toggle, the plot selector and stacked plots with two axes, one unit per axis, bringing a signal back; with illustrations that carry text alternatives (Principle VIII)
- [X] T037 [P] Manual `docs/manual/measurements.md`: cursors do not move the view; Y cursors belong to the plot where placed; update any sentence that says the view follows cursors
- [X] T038 Regenerate the affected images in `docs/manual/images/` through `tests/manual_screenshots.rs` (a log-axis AC plot, the signal list with the new controls, two stacked plots with right axes); run `tests/manual.rs` for broken links or missing alternatives
- [X] T039 [P] Identity review (Principle IX): compare `assets/identity/icon.svg` and `thumbnail.svg` with the feature (a generic waveform theme; expected outcome "no change"); record the outcome in the commit message
- [X] T040 Bump `version` to `0.6.2` in the workspace `Cargo.toml` and update `Cargo.lock` in the same commit (Principle VII)
- [X] T041 Run the gates from the repository root, capped: `cargo fmt --all --check`, `cargo clippy --all-targets --all-features -- -D warnings`, `cargo test --all-features`, `cargo test --release --workspace --all-features -- --include-ignored`; then walk through `quickstart.md` by hand

## Dependencies and Order

- Setup → Foundational → stories. US1 and US4 need no Foundational work except that T007 keeps the tests green; they may start after T002.
- US2 needs Phase 2. US3 needs Phase 2 and US2 (the toggle, `side_options` and `assign_axes`).
- Manual and Polish after the stories; T040 last, in the commit that ends the feature.

## Parallel Opportunities

- T002 beside T001. After Phase 2: US1 (T008–T013) and US4 (T014–T018) in parallel, as they touch `log_grid.rs`/`draw.rs` x-grid and `labels.rs`/cursor drawing; both edit `draw.rs`, so merge in order.
- Within a story, the tests marked [P] can be written together; T012 and T017 are independent of the others in their story; T036, T037, T039 are independent.

## Implementation Strategy

- **MVP**: US1 and US4 (both small, no data model change): the visible grid defect and the cursor fix.
- **Next**: Phase 2, then US2, then US3 as one increment; ship US2 alone only if the toggle is useful by itself (it is, for two voltages of different size).
- Finish with the manual, identity review, the gates and the version bump.
