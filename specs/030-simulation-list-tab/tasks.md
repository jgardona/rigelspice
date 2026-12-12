---

description: "Task list for the simulation list in the bottom panel"
---

# Tasks: Simulation List in the Bottom Panel

**Input**: Design documents from `/specs/030-simulation-list-tab/`

**Prerequisites**: [plan.md](plan.md), [spec.md](spec.md), [research.md](research.md), [data-model.md](data-model.md), [contracts/ui.md](contracts/ui.md), [quickstart.md](quickstart.md)

**Tests**: required. Constitution Principle V requires tests for every behavior change, and Principle X requires a frame-time test for every changed UI element.

**Organization**: tasks are grouped by user story so that each can be implemented and tested on its own. US1 and US2 are both P1; US1 alone (list added, drop-down still present) is a shippable first step.

**Ground rules for every task**:
- **Cap builds and tests**: `systemd-run --user --scope -p MemoryMax=4G -p MemorySwapMax=512M -p OOMPolicy=continue env CARGO_BUILD_JOBS=2 RUST_TEST_THREADS=2 nice -n 10 cargo …` (memory `cap-heavy-cargo-builds`).
- Do not edit sources while a build or test run is in progress.
- Every public item gets a `///` comment; no `unwrap` outside tests; no new dependency (Constitution II, III).

## Format: `[ID] [P?] [Story] Description`

- **[P]**: can run in parallel (different files, no dependency on an incomplete task)
- **[Story]**: the user story the task belongs to (US1 to US3)

---

## Phase 1: Setup

- [X] T001 Confirm `.specify/feature.json` points at `specs/030-simulation-list-tab`.
- [X] T002 Bump `version` in the workspace `Cargo.toml` from 0.6.5 to 0.6.6 and run `cargo check` so `Cargo.lock` picks it up (Constitution VII: before 1.0.0 a backward-compatible change is a PATCH).

---

## Phase 2: Foundational (blocks every story)

**Purpose**: the single way to change the result shown, and the command that carries it.

- [X] T003 [P] Add `PlotView::select_plot(&mut self, index: usize)` in `src/ui/plot_pane/view.rs`: a no-op when `index` equals `plot_index`; otherwise sets `plot_index = index`, `reset = true` and `last_x_range = None` (the two effects of the old drop-down). Add `///` docs. The caller guarantees `index` is within the plots (data-model: "`shown` is valid whenever `names` is not empty").
- [X] T004 [P] Unit tests beside T003 in `src/ui/plot_pane/view.rs`: choosing another index sets `reset` and clears `last_x_range`; choosing the current index leaves both untouched.
- [X] T005 Add `Command::ShowResult(usize)` to `Command` in `src/ui/menu.rs` with a `///` comment ("A click on an entry of the results list"); fix any exhaustive `match` on `Command` that stops compiling (no menu item or shortcut uses it).

**Checkpoint**: `cargo check` passes.

---

## Phase 3: User Story 1 - Choose the result to show from a list in the bottom panel (Priority: P1)

**Goal**: the Results tab lists the results of the last run; a click shows one.

**Independent Test**: run a circuit with `.tran` and `.op`; the tab lists both, one marked; clicking each changes the plot or the table and the mark.

- [X] T006 [P] [US1] Add `ResultsList<'a> { names: &'a [String], shown: usize }` (`Clone, Copy, Debug`) to `src/ui/bottom_panel.rs` with `///` docs, and a field `results: ResultsList<'a>` in `RunReport` (data-model: `names` empty when there are no results; `shown` ignored then).
- [X] T007 [US1] In `simulation(ui, report, commands)` of `src/ui/bottom_panel.rs`, draw the list between the status line and the log (contracts/ui.md): nothing when `names` is empty; otherwise a `ScrollArea` limited to about four rows with one `selectable_label` per name, the entry `shown` selected, long names truncated with `on_hover_text` giving the full name; a click on a row that is not the shown one pushes `Command::ShowResult(index)`. Separators as in the contract (separator, status, separator, list, separator, log).
- [X] T008 [US1] In `src/app.rs` `show_bottom_panel`, build the names from `self.last_success`'s `results.plots` (names borrowed by reference, no copy of the results) and pass `shown = self.plot.plot_index` in the `RunReport`; no names while there are no results.
- [X] T009 [US1] In `src/app.rs`, handle `Command::ShowResult(i)` next to `Command::Run`/`Command::Stop`: ignore an index outside the plots; call `self.plot.select_plot(i)`; for an operating-point plot select `BottomTab::OperatingPoint` when `settings.bottom_open`; for any other plot set `settings.plot_visible = true` (research R3); request a repaint.
- [X] T010 [P] [US1] Integration tests in `tests/bottom_panel.rs` (spec acceptance scenarios 1 to 6): after a `.tran` + `.op` run the Simulation tab lists "Operating Point" and "Transient" and exactly one is selected; clicking the other moves `plot.plot_index` and the mark; a single-result run still lists it; no results means no list and Simulate/Stop/status/log still drawn; a second run rebuilds the list and keeps the choice when it still exists, else falls back to the first.
- [X] T011 [P] [US1] Integration tests in `tests/op_table.rs`: clicking the operating-point entry with the panel open shows the Operating Point tab; clicking a plot entry while `plot_visible` is false turns it on and the plot is drawn.

**Checkpoint**: US1 works with the drop-down still in the pane; `cargo test` (capped) passes.

---

## Phase 4: User Story 2 - The plot pane keeps only the oscilloscope (Priority: P1)

**Goal**: no results drop-down in the plot pane; the pane is absent while an operating point is shown.

**Independent Test**: with `.tran` and `.op`, the pane has no combo box; choosing the operating point removes the pane and the schematic gains its height; choosing the plot brings it back at the same size.

- [X] T012 [US2] In `src/ui/plot_pane/mod.rs` `show`, remove the `ComboBox "plot_select"` block and its comment; keep `view.plot_index` clamping; keep the early return for an operating point (the pane is not drawn then, but the function must stay safe if called). Remove imports that become unused.
- [X] T013 [US2] In `src/ui/dock.rs`, replace the `fit` parameter of `show_plot_panel` by `hide: bool`: when `hide` (or `!settings.plot_visible`) return without drawing and without reading or writing `settings.plot_size`; delete the `fit` branch and update the doc comment (research R4).
- [X] T014 [US2] In `src/app.rs` (the plot panel block near `dock::show_plot_panel`), rename the `fit` local to `hide` and pass it; update the comment ("while an operating point is chosen the pane is not drawn, spec 030").
- [X] T015 [US2] Rewrite the spec 029 pane tests in `tests/op_table.rs` (they assumed a selector-only pane): `the_pane_is_only_its_selector_while_an_operating_point_is_shown` becomes "the pane is gone while an operating point is shown and returns at its size", asserting the canvas gains height (`canvas_top` smaller by at least the pane's height) and `settings.plot_size` never changes; `an_operating_point_alone_keeps_its_selector_and_nothing_under_it` becomes "an operating point alone leaves no pane", asserting `selectors(&f) == 0`; `on_a_side_dock_the_pane_is_only_as_wide_as_its_selector` becomes "on a side dock the pane is gone", asserting the canvas left edge returns to the window's. Use `PlotView::select_plot` or `Command::ShowResult` instead of writing `plot_index` where the test is about the list.
- [X] T016 [P] [US2] Add a test in `tests/plot_view.rs` that with several plots the pane header has no `ComboBox` (`selectors(&f) == 0`) while its other controls (Signals, Math, View) are still present.
- [X] T017 [P] [US2] Review `tests/manual_screenshots.rs` (the helpers that set `plot.plot_index`, around the `analysis` function) and the other tests that read `plot_index` (`tests/plot_axes_and_cursors.rs`, `tests/dock_and_plot.rs`, `tests/plot_view.rs`); switch to `select_plot` where the view reset matters; fix any that looked for the old drop-down.

**Checkpoint**: US1 and US2 pass together; no test looks for `plot_select`.

---

## Phase 5: User Story 3 - The list is one place with Simulate, Stop and the log (Priority: P2)

**Goal**: running, stopping, reading the log and choosing the result happen in one tab, also in a small panel.

**Independent Test**: from a fresh start, run a circuit and choose among its results without leaving the Simulation tab; at the minimum panel height Simulate and Stop stay visible with ten results.

- [X] T018 [US3] Verify in `src/ui/bottom_panel.rs` that at `MIN_HEIGHT` the buttons and the list stay above the log and the list scrolls rather than pushing the buttons (the panel clips what a tab draws, see `show`); adjust the list's row cap or spacing if the buttons are clipped.
- [X] T019 [P] [US3] Test in `tests/bottom_panel.rs`: with ten results at the minimum panel height, the Simulate and Stop buttons are inside the panel's visible rect; a run that produces an operating point still selects the Operating Point tab by itself and the list marks it (acceptance scenario 2).
- [X] T020 [P] [US3] Test in `tests/bottom_panel.rs`: a retracted panel at the end of a run is not forced open, and the choice made before the run is kept when it still exists (edge case).

**Checkpoint**: all three stories pass.

---

## Phase 6: Polish and cross-cutting

- [X] T021 [P] `tests/bottom_panel_performance.rs`: show the Simulation tab with 100 results and click entries while the log scrolls; 95th percentile of frame time at most 16.7 ms using `assert_60_fps` (Constitution X); ignored in debug builds with the reason stated, as the other tests there.
- [X] T022 [P] Manual (Constitution VIII): update `docs/manual/simulation.md` (the results list in the Simulation tab, one click to choose what to show), `docs/manual/plot-pane.md` (the first-list paragraph and the "shrinks to that list" sentence: no selector, the pane is absent while an operating point is shown and returns at its size), and `docs/manual/simulation.md` line about the pane shrinking; check `docs/manual/interface.md`, `docs/manual/ui.md` and `docs/manual/README.md` for the old drop-down.
- [X] T023 Add or regenerate the illustration of the list (for example `docs/manual/images/simulation-results-list.png`) in `tests/manual_screenshots.rs`, regenerate any existing picture that showed the plot-pane drop-down, and give each a text alternative.
- [X] T024 Record the identity review in `specs/030-simulation-list-tab/plan.md`: icon and thumbnail reviewed; neither shows the drop-down nor the pane header; no change (Constitution IX). If one does, update it and report the thumbnail to the maintainer.
- [X] T025 Run `cargo fmt --all --check`, `cargo clippy --all-targets --all-features -- -D warnings`, `cargo test` (capped), `cargo test --release --workspace --all-features -- --include-ignored` (capped), and the by-hand steps of [quickstart.md](quickstart.md); fix what fails and record any failure that this feature did not touch (clippy of `rigelspice-core` already fails in `crates/rigelspice-core/tests/external_sim.rs`). *(Done: fmt and clippy of the `rigelspice` crate clean; `cargo test --workspace` 1249 passed, 0 failed; release run 1405 passed. Two frame-time tests, `the_signal_list_keeps_60_fps_with_1000_signals` (16.94 ms) and `moving_the_pointer_over_forty_traces_keeps_the_frame_time`, each failed once under load and passed on 3 and 3 reruns alone; neither touches this feature. The by-hand steps of the quickstart were not run in a window; the scripted tests and the rendered picture cover them. Tests of T010, T011, T016, T019, T020 are in `tests/results_list.rs` and the rewritten `tests/op_table.rs`, not in `tests/bottom_panel.rs`.)*
- [X] T026 Update `specs/030-simulation-list-tab/spec.md` status from Draft to Implemented, tick this list, and update the text of `specs/029-op-table-panel/spec.md` (US2, FR-003: "retracted to the selector row") with a note that spec 030 supersedes it.

---

## Dependencies and order

- Phase 1, then Phase 2 (T003 to T005; T003 and T004 are in one file, T005 in another).
- **US1** needs Phase 2. **US2** needs US1 (the drop-down must not go before the list exists) and Phase 2. **US3** needs US1.
- T008, T009, T014 all edit `src/app.rs`: do them in sequence.
- Polish last; T021 may start once US1 is done.

```text
Phase 1 -> Phase 2 -> US1 -> US2 -> Polish
                          \-> US3 -/
```

## Parallel examples

- Phase 2: T003 with T005 (different files); T004 right after T003.
- US1: T006 first; then T010 and T011 (tests, different files) can be written beside T007 to T009.
- US2: T016 and T017 are independent of T012 to T014.
- Polish: T021, T022 and T023 are in different files.

## Implementation strategy

1. **MVP**: Phases 1, 2 and US1. The list works and the designer can choose a result from the bottom panel, with the drop-down still present for one release step.
2. **Completion of the request**: US2 removes the drop-down and the empty pane: only oscilloscope controls stay in the oscilloscope.
3. **Then** US3 (small-panel check) and Polish, with the manual and the version bump already planned (T002).
4. Each phase ends with its checkpoint and, per Constitution, a passing `cargo test` before any commit.

---

## Revision 2026-12-12: the list moves to its own Results tab

The maintainer, seeing the list share the Simulation tab with the log, asked for a tab of its own called **Results**. Done after the tasks above:

- [X] T027 `src/ui/bottom_panel.rs`: `BottomTab::Results` after `Simulation` in `ALL`; the list moves out of `simulation()` into `results_tab()` (fills the tab, hint when empty); the tab strip lays the retract arrow out first so that it stays in view with four tabs in a small window.
- [X] T028 Tests: `tests/results_list.rs` open the Results tab; added "the Simulation tab has no list and the Results tab is beside it", "without results the tab says so", "ten results in view in the lowest panel"; `tests/bottom_panel_performance.rs` uses the Results tab.
- [X] T029 Manual: `docs/manual/simulation.md`, `plot-pane.md`, `first-circuit.md`, `troubleshooting.md`, `interface.md` say **Results** tab; the picture is now `docs/manual/images/results-tab.png` (scene `results_list_scene`); every picture regenerated.
- [X] T030 Results tab drawn as a table like the Operating Point tab (`ResultEntry { name, kind }`, heads Name and Kind, full-width rows with the selection fill) in `src/ui/bottom_panel.rs`; `src/app.rs` builds the entries; picture `results-tab.png` regenerated.
