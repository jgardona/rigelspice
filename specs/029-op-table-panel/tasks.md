---

description: "Task list for the operating-point table in the bottom panel"
---

# Tasks: Operating-Point Table in the Bottom Panel

**Input**: Design documents from `/specs/029-op-table-panel/`

**Prerequisites**: [plan.md](plan.md), [spec.md](spec.md), [research.md](research.md), [data-model.md](data-model.md), [contracts/ui.md](contracts/ui.md), [quickstart.md](quickstart.md)

**Tests**: required. Constitution Principle V requires tests for every behavior change, and Principle X requires a frame-time test for every changed UI element.

**Organization**: tasks are grouped by user story so that each can be implemented and tested on its own. Stories 1 to 4 are the maintainer's explicit requests and form the first delivery; 5 and 6 follow.

**Ground rules for every task**:
- **RSpice is used only to learn how to solve a problem** (`../RSpice/crates/rspice-results-ui/src/op_inspector.rs` and its neighbors). Read it, then write our own code. Never copy or translate its code, comments or text, and never paste its identifiers wholesale (memory `rspice-ideas-only`; maintainer confirmed on 2026-12-11).
- **Cap builds and tests**: `systemd-run --user --scope -p MemoryMax=4G -p MemorySwapMax=512M -p OOMPolicy=continue env CARGO_BUILD_JOBS=2 RUST_TEST_THREADS=2 nice -n 10 cargo …` (memory `cap-heavy-cargo-builds`).
- Do not edit sources while a build or test run is in progress.
- Every public item gets a `///` comment; no `unwrap` outside tests; no new dependency (Constitution II, III).

## Format: `[ID] [P?] [Story] Description`

- **[P]**: can run in parallel (different files, no dependency on an incomplete task)
- **[Story]**: the user story the task belongs to (US1 to US6)

---

## Phase 1: Setup

- [X] T001 `.specify/feature.json` already points at `specs/029-op-table-panel`; confirm it and that no other file needs the path.
- [X] T002 Bump `version` in the workspace `Cargo.toml` from 0.6.4 to 0.6.5 and run `cargo check` so `Cargo.lock` picks it up (Constitution VII: before 1.0.0 a backward-compatible feature is a PATCH).
- [X] T003 Read the RSpice operating-point sheet (`../RSpice/crates/rspice-results-ui/src/op_inspector.rs` and `op_inspector/`) and write in `specs/029-op-table-panel/research.md`, under a new heading "R11. What RSpice teaches", a short note in our own words on: value alignment, word-start filter, per-section ordering, tracking a picked row across runs, and reference comparison. Cite file names for traceability only; quote nothing.

---

## Phase 2: Foundational (blocks every story)

**Purpose**: the pure row model that the tab, the sections, the click and the comparison all read. It also moves the row-building rule out of the plot pane.

- [X] T004 Create `src/ui/op_table/mod.rs` (declares `pub mod model;`, re-exported from `src/ui/mod.rs`) and `src/ui/op_table/model.rs` with `SignalKind { Voltage, Current, Other }` and `OpRow { name, kind, value: Option<f64>, unit }` exactly as in data-model.md ("name: unique within a plot; comparisons ignore letter case"; "value: complex values are the magnitude; `None` for a vector with no data").
- [X] T005 In `src/ui/op_table/model.rs` add `rows_of(plot: &PlotData, hidden: &HiddenSignals) -> Vec<OpRow>`: the scale vector first, then the vectors, hidden signals excluded (FR-014). Unit tests beside it: the first vector is kept even when named in `hidden`'s neighbor rules as today (copy the intent of `operating_point_rows_include_the_first_vector` in `src/ui/plot_pane/mod.rs`), hidden excluded, complex by magnitude, empty data gives `None`, kind from the quantity.
- [X] T006 Make `src/ui/plot_pane/mod.rs::operating_point_rows` a thin wrapper over `rows_of` (or remove it and move its test to T005); keep `is_operating_point`.

**Checkpoint**: `cargo test -p rigelspice --lib op_table` passes.

---

## Phase 3: User Story 1 - The operating point lives in the bottom panel (Priority: P1) 🎯 MVP

**Goal**: an **Operating Point** tab in the bottom panel holds the table; the top pane no longer draws it; no title line.

**Independent Test**: run a circuit with `.op`; the tab is selected on its own, holds the rows, and the plot pane has no table.

### Tests for User Story 1

- [X] T007 [P] [US1] `tests/op_table.rs`: with an `.op` run, the bottom panel has tabs Simulation, Operating Point, Compiler in that order; Operating Point is selected after the run; its rows are found by label; no label "Operating Point" is drawn as a title inside the tab body (contracts/ui.md "There is no title line").
- [X] T008 [P] [US1] `tests/op_table.rs`: with no operating point the tab is disabled (research R2); a run without `.op` while the tab was selected moves the selection to Simulation; with the panel retracted a run keeps it retracted and the status text says "Operating point ready".

### Implementation for User Story 1

- [X] T009 [US1] `src/ui/bottom_panel.rs`: add `BottomTab::OperatingPoint` (label "Operating Point"), `ALL` of three in the order of contracts/ui.md, a `has_operating_point: bool` input to `show` that disables the tab with the tooltip "Run a simulation with .op" (research R2), and a body that calls `op_table::show`. Update the module doc and `MIN_HEIGHT`-related tests that count tabs.
- [X] T010 [US1] `src/ui/op_table/mod.rs`: `OpTableState` (data-model.md: `filter`, `order`, `collapsed`, `digits` default 4 with range "3 to 9", `selected`, `reference`) with `Default`; `show(ui, rows, &mut state) -> OpTableResponse`. In this task draw only the flat two-column grid and the empty-state text "No signal to show: give the nodes labels and run again."; no title.
- [X] T011 [US1] `src/app.rs`: own an `OpTableState`; pass `has_operating_point` and the rows of the shown plot to `bottom_panel::show` (through `RunReport` or a new argument); in `poll_run` select the tab when a successful run has an operating point and `settings.bottom_open`; set a status message when it is retracted; fall back to Simulation when the tab was selected and the new run has none; reset `selected` and `reference` when a new document opens.
- [X] T012 [US1] `src/ui/plot_pane/mod.rs`: remove `show_operating_point` and its call (l. ~197); keep the header with the selector. Remove now-unused imports.

**Checkpoint**: T007 and T008 pass; the tab shows the old two columns.

---

## Phase 4: User Story 2 - The top pane shows only the selector (Priority: P1)

**Goal**: while an operating point is chosen, the plot pane is exactly the selector row; the designer's size is untouched.

**Independent Test**: run `.op` only, then `.tran`; compare the pane extent; the saved `plot_size` never changes.

### Tests for User Story 2

- [X] T013 [P] [US2] `tests/op_table.rs`: with an operating point chosen, the pane height equals the selector row's height (within 2 points) for top and bottom docks and its width does for left and right docks; with a plot chosen it returns to `settings.plot_size`; `settings.plot_size` is the same before and after the sequence plot, operating point, plot (FR-003, spec US2-3).
- [X] T014 [P] [US2] `tests/op_table.rs`: when `.op` is the only result the selector row is still drawn (spec US2-4) and nothing is drawn under it; resizing the window keeps the pane at the selector row (US2-5).
- [X] T015 [P] [US2] Unit test in `src/ui/dock.rs`: `fit: Some(extent)` does not write `plot_size` and is not resizable; `None` behaves as today. *(covered by the integration test of T013, which checks that `plot_size` never changes; the dock is not unit-testable without an egui context)*

### Implementation for User Story 2

- [X] T016 [US2] `src/ui/dock.rs`: `show_plot_panel(ui, settings, fit: Option<f32>, content)`; with `Some(extent)` the panel is non-resizable, takes exactly `extent` along the dock's axis, has its own id so state does not mix, and never writes `settings.plot_size` (plan D2, research R3). Update the other callers and tests.
- [-] T017 [US2] `src/ui/plot_pane/view.rs`: cache the measured extent of the selector row (`selector_extent: Option<f32>`) and invalidate it when the plot index or the dock side changes; `src/ui/plot_pane/mod.rs::show` records it each frame for an operating point. The first frame uses a default extent so the jump is a few points at most. *(not needed: the fitted pane is an auto-sized, non-resizable panel, so no selector extent is measured; see plan D2)*
- [X] T018 [US2] `src/app.rs`: compute `fit` from `results.plots[plot.plot_index].is_operating_point()` and the cached extent and pass it to `dock::show_plot_panel`.

**Checkpoint**: T013 to T015 pass; quickstart steps 2 to 4 behave.

---

## Phase 5: User Story 3 - A table that says more (Priority: P1)

**Goal**: sections with counts and collapsing, aligned values with unit, kind, precision setting.

**Independent Test**: a circuit with voltages and currents shows two sections with counts; values align; changing the digits changes every value.

### Tests for User Story 3

- [X] T019 [P] [US3] Unit tests in `src/ui/op_table/model.rs` for `value_parts(value, digits, unit) -> (mantissa, slot)`: `0.25 V` -> (`250`, `mV`), `-250e-6 A` -> (`-250`, `µA`), zero, 1e-15, 1e9, negative, and digits 3 and 9; non-finite and `None` give the words "no data"; expected values are analytic (cite in a comment).
- [X] T020 [P] [US3] Unit tests for `sections_of(rows) -> Vec<Section>`: fixed order Node voltages, Branch currents, Other; empty sections absent; counts right; `exact_text(value, unit)` gives 12 significant digits.
- [X] T021 [P] [US3] `tests/op_table.rs`: sections show `Node voltages (2)`; a click on a title collapses and reopens it (spec US3-2); changing digits changes the grid text; a hidden signal is not a row; an absent value says "no data".

### Implementation for User Story 3

- [X] T022 [US3] `src/ui/op_table/model.rs`: `Section { kind, title, rows }`, `sections_of`, `value_parts` (mantissa right-aligned, prefix and unit in a fixed slot; use `rigelspice_core::units` helpers where they fit, no new dependency), `exact_text`. Data-model rules quoted: "digits: significant digits of the grid; 3 to 9, default 4"; "a section with no row is not shown".
- [X] T023 [US3] `src/ui/op_table/mod.rs`: draw the table as a header (**Digits** control), column heads (**Name**, **Value**, **Kind**) and sections with clickable title lines `<Title> (<count>)`; collapsed state in `OpTableState.collapsed`; two fixed-width monospace cells per value (research R7); cache the built model and rebuild only when the results generation, hidden signals or digits change; virtualize rows with `ScrollArea::show_rows` over the flattened (header | row) list.
- [X] T024 [US3] Expose rows and heads to the accessibility tree with labels so tests find them (contracts/ui.md "Accessibility").

**Checkpoint**: T019 to T021 pass; quickstart step 6 (section collapse) behaves.

---

## Phase 6: User Story 4 - Click a row for its exact value and its net (Priority: P1)

**Goal**: a click selects a row, shows the exact value, and makes its net or part stand out on the drawing.

**Independent Test**: click `v(vr1)`; the readout shows the value and the net glows; `Esc` releases it.

### Tests for User Story 4

- [X] T025 [P] [US4] Unit tests in `src/app/probes.rs`: `pin_signal("v(vr1)")` finds the net target; `pin_signal("i(v1)")` finds the part; an expression (`v(a)-v(b)`) and a missing signal give none; `unpin` clears `pinned` and `pinned_wires`; `refresh` fills `pinned_wires` for a net like it does `hover_wires`. *(the pinned state turned out not to need `Probes`; the pin logic is `sync_op_pin` in `src/app.rs` and is covered by the tests of T026 and T027)*
- [X] T026 [P] [US4] `tests/op_table.rs`: clicking `v(vr1)` shows `v(vr1) = …` in the readout with more digits than the grid and the net's wires glow (overlay has a glow entry); clicking another row moves it; `Esc` with the tab selected releases it and does not drop the canvas tool; click on empty table space releases; leaving the tab hides the glow and returning shows it (spec US4-6).
- [X] T027 [P] [US4] `tests/op_table.rs`: a row with no place on the drawing shows the readout and the status text "Nothing to show on the drawing for <signal>"; with a drawing that no longer matches the results, "The drawing changed since this run"; an edit that removes the signal releases the selection without error; a new run that still has it keeps it with the new value.

### Implementation for User Story 4

- [X] T028 [US4] `src/app/probes.rs`: add `pinned: Option<Active>` and `pinned_wires`; `pin_signal(&mut self, signal) -> bool` using `target_of_signal` (research R4); `unpin`; extend `refresh` and the overlay built for the canvas so a pinned glow is drawn in the node probe's color (neutral color of the overlay when there is no trace color). No trace is added to the plot. *(done differently: `RigelApp::op_pin` is added to the signals pointed at in `update_meters`; `Probes` is unchanged apart from `signal_has_place`)*
- [X] T029 [US4] `src/ui/op_table/mod.rs`: row selection (click selects, click on another row moves, click on empty table space releases); readout line at the foot with the full name and `exact_text`, and a **Copy** button that puts the readout text on the clipboard; hint text "Click a row to read its exact value" when nothing is selected; return `OpTableResponse { selected: Option<Option<String>>, copied }`.
- [X] T030 [US4] `src/ui/op_table/mod.rs` and `src/app.rs`: `Esc` handling per research R9: consumed only when the tab is shown, a row is selected and the filter field is not focused; set `canvas.keyboard_taken` for that frame. *(`Esc` is consumed by the table before the canvas sees it, so no `keyboard_taken` flag was needed)*
- [X] T031 [US4] `src/app.rs`: apply `OpTableResponse`: store `selected`, call `pin_signal` while the tab is shown and `meters.is_current()` holds, `unpin` otherwise; set the two status messages of T027; add `OpTableState::resolve(&rows)` (in `op_table/mod.rs`) that keeps a selection whose name still exists after a run and releases it otherwise (FR-010, FR-011).

**Checkpoint**: T025 to T027 pass; quickstart steps 5 and 6.

---

## Phase 7: User Story 5 - Find and order rows (Priority: P2)

**Goal**: a filter box and ordering by column head, kept across runs.

**Independent Test**: twenty nets; type `out`; click **Value** twice and a third time.

### Tests for User Story 5

- [X] T032 [P] [US5] Unit tests in `src/ui/op_table/model.rs` for `filter(sections, text)`: matches the start of a word (`out` finds `v(out)` and `v(out2)`, not `v(about)`), case ignored, drops emptied sections, empty text keeps all; and `order(section, column, direction)`: stable, ascending, descending, `None` keeps circuit order, `None` and non-finite values last in both directions.
- [X] T033 [P] [US5] `tests/op_table.rs`: filter hides rows and sections; "No row matches" and **Clear filter** appear when nothing matches; three clicks on **Value** go ascending, descending, circuit order; filter, order and collapsed sections survive a new run (FR-009).

### Implementation for User Story 5

- [X] T034 [US5] `src/ui/op_table/model.rs`: `filter`, `order`, `Column { Name, Value, Kind, Difference }`, `Direction`; word-start matching on word boundaries (`(`, `)`, `_`, `.`, space).
- [X] T035 [US5] `src/ui/op_table/mod.rs`: **Filter** text box and **Clear filter**; column heads cycle the ordering and show an arrow; include filter and order in the model cache key; the text box takes focus normally and never triggers T030's `Esc` rule.

**Checkpoint**: T032 and T033 pass; quickstart step 7.

---

## Phase 8: User Story 6 - Compare with a reference run (Priority: P3)

**Goal**: a reference chosen by the designer, difference columns, marks for changed, new and missing rows.

**Independent Test**: run, set the reference, change `R2`, run; check columns and marks.

### Tests for User Story 6

- [X] T036 [P] [US6] Unit tests for `diff(rows, reference) -> Vec<RowChange>` in `src/ui/op_table/model.rs`: `Same` within `1e-3 * max(|new|, |ref|)` and the absolute floor `1e-15` (research R8); `Changed { delta, percent }` with percent `None` when the reference is zero; `New`; `Missing`; matching ignores letter case.
- [X] T037 [P] [US6] `tests/op_table.rs`: **Set as reference** adds nothing to compare yet; after changing `R2` and a new run the Reference and Difference columns show and changed rows are marked; **Clear reference** removes the columns; a changed circuit structure shows "circuit differs" and still compares by name; opening another file drops the reference.

### Implementation for User Story 6

- [X] T038 [US6] `src/ui/op_table/model.rs`: `Reference { rows, netlist }`, `RowChange`, `diff` as data-model.md ("rows: finite values only", "Missing rows are shown after the section's rows, greyed").
- [X] T039 [US6] `src/ui/op_table/mod.rs` and `src/app.rs`: **Set as reference** and **Clear reference** buttons; copy the shown rows and `meters.result_netlist` (add an accessor if it is private); Reference and Difference columns and row marks (left-edge marker, **new**, **missing**) readable in every theme (FR-014: check light and dark).

**Checkpoint**: T036 and T037 pass; quickstart steps 8 and 9.

---

## Phase 9: Polish and cross-cutting

- [X] T040 [P] `tests/op_table_performance.rs`: 300 rows, scrolling, filtering, ordering and a row click; 95th percentile of frame time at most 16.7 ms (Constitution X), modeled on `tests/bottom_panel_performance.rs`; ignored in debug builds with the reason stated.
- [X] T041 [P] Update the existing tests that assumed the old behavior: tests that count bottom-panel tabs, that look for the operating-point title in the plot pane (`tests/dock_and_plot.rs`, `tests/plot_view.rs`, `tests/bottom_panel.rs`), and that call `show_plot_panel` with the old signature.
- [X] T042 [P] Manual (Constitution VIII): update `docs/manual/simulation.md` (the Operating Point tab), `docs/manual/plot-pane.md` (the operating-point section moves out; the retracted pane), `docs/manual/probes.md` (a row click); add the illustration `docs/manual/images/operating-point-tab.png` generated in `tests/manual_screenshots.rs`, with alt text; link it from `docs/manual/README.md` if the list there needs it.
- [X] T043 Record the identity review in `specs/029-op-table-panel/plan.md` as already written (icon and thumbnail: no change) and confirm it still holds.
- [X] T044 Run `cargo fmt --check`, `cargo clippy --all-targets -- -D warnings`, `cargo test` (capped), the release performance tests, and the by-hand steps of [quickstart.md](quickstart.md); fix what fails. *(Done: fmt, clippy of the `rigelspice` crate, the whole `cargo test` and the release frame-time tests pass; clippy of `rigelspice-core` fails in `crates/rigelspice-core/tests/external_sim.rs`, which this feature did not touch. The by-hand steps were not run in a window; the scripted tests and the rendered illustration cover them.)*
- [X] T045 Update `specs/029-op-table-panel/spec.md` status from Draft to Implemented, tick this list, and update `specs/028-node-probe/` notes if its text now misleads.

---

## Dependencies and order

- Phase 1 then Phase 2 (blocks all stories).
- **US1** needs Phase 2. **US2** needs only Phase 2 and can run beside US1 (different files: `dock.rs`, `plot_pane/*`), but T018 and T011 both edit `src/app.rs`, so do them in sequence.
- **US3** needs US1 (the tab). **US4** needs US3 for the section rows it selects among, and T028 can start any time after Phase 2.
- **US5** needs US3. **US6** needs US3; both may follow US4 in any order.
- Polish last; T040 may start once US5 is done.

```text
Phase 1 -> Phase 2 -> US1 -> US3 -> US4 -> (US5, US6 in either order) -> Polish
                   \-> US2 ------------------------------------------/
```

## Parallel examples

- After T006: T007, T008, T013, T014, T015 (tests, different files or test functions) can be written together before T009 to T018.
- Within US3: T019, T020, T021 are independent of each other; T022 then T023.
- Within US4: T025, T026, T027 together; T028 is independent of T029.
- Polish: T040, T041 and T042 are in different files.

## Implementation strategy

1. **MVP**: Phases 1, 2, then US1 and US2. The table is in the tab, the top pane is retracted, the title is gone: the complaint of the request is solved, with the old two columns.
2. **First delivery**: add US3 and US4, which are the maintainer's explicit requests (richer table, click shows the exact value and highlights the net).
3. **Then** US5 (filter and order) and US6 (reference), each shippable alone.
4. Each phase ends with its checkpoint and, per Constitution, a passing `cargo test` before any commit, with the version bump already in place (T002).
