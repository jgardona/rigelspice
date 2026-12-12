---

description: "Task list for the operating point inside the Results tab"
---

# Tasks: Operating Point Inside the Results Tab

**Input**: Design documents from `/specs/031-op-in-results-tab/`

**Prerequisites**: [plan.md](plan.md), [spec.md](spec.md), [research.md](research.md), [data-model.md](data-model.md), [contracts/ui.md](contracts/ui.md), [quickstart.md](quickstart.md)

**Tests**: required. Constitution Principle V (tests for every behavior change) and X (frame-time test for changed UI).

**Organization**: by user story. US1 (side-by-side panel) and US2 (tab removed) are both P1; US1 alone, with the old tab still present, is a shippable first step.

**Ground rules for every task**:
- **Cap builds and tests**: `systemd-run --user --scope -p MemoryMax=4G -p MemorySwapMax=512M -p OOMPolicy=continue env CARGO_BUILD_JOBS=2 RUST_TEST_THREADS=2 nice -n 10 cargo …` (memory `cap-heavy-cargo-builds`).
- Do not edit sources while a build or test run is in progress.
- Every public item gets a `///` comment; no `unwrap` outside tests; no new dependency (Constitution II, III).

## Format: `[ID] [P?] [Story] Description`

---

## Phase 1: Setup

- [X] T001 Confirm `.specify/feature.json` points at `specs/031-op-in-results-tab`.
- [X] T002 Bump `version` in the workspace `Cargo.toml` from 0.6.6 to 0.6.7 and run `cargo check` so `Cargo.lock` follows (Constitution VII).

---

## Phase 2: Foundational

- [X] T003 In `src/ui/bottom_panel.rs`, add a private `results_with_op(ui, list, op, commands)` that lays out the Results tab as a resizable left area (the list, default about 35% of the width; clamped so the list keeps at least its name column `NAME_COLUMN` and the table at least 240 pt) and a right area for the table, each with its own scroll area (id salts distinct from `simulation_results` and the table's). Keep the empty-results hint without a split. Not yet wired in.

---

## Phase 3: User Story 1 - Operating point beside the results list (P1)

**Goal**: the Results tab shows list and table side by side.

**Independent Test**: run a circuit with `.op` and `.tran`; the Results tab shows both; clicking a row highlights its net; clicking Transient keeps the table.

- [X] T004 [US1] In `bottom_panel::show` (`src/ui/bottom_panel.rs`), make the `BottomTab::Results` arm call `results_with_op`, passing `op.rows`, `op.netlist` and `op.state` to `op_table::show` in the right area (table unchanged).
- [X] T005 [US1] Right area when `op.rows` is `None` and the list is not empty: show "This run has no operating point. Add .op to see one." and no table (FR-007). Never draw rows of an earlier run (`op_rows` already resets with the generation; verify in `src/app.rs` `refresh_op_rows`).
- [X] T006 [US1] In `src/app.rs` `sync_op_pin`, change the gate `self.bottom.tab == BottomTab::OperatingPoint` to `BottomTab::Results`, so a picked row glows while the Results tab is open.
- [X] T007 [US1] In `src/app.rs` `show_result`, keep `select_plot` and the `plot_visible` logic for plots; for an operating point no longer touch `bottom.tab` (the table is already beside the list; FR-006).
- [X] T008 [P] [US1] Tests in `tests/results_list.rs`: list and table rendered together (table's head/row labels and list entry names both found); clicking "Transient Analysis" keeps the table visible; clicking "Operating Point" changes the result shown, does not change `bottom.tab`.
- [X] T009 [P] [US1] Tests in `tests/op_table.rs`: picking a row on the Results tab sets `op_pin` (glow) and the table keeps filter/order/digits across a new run; rewrite the existing tests that clicked the "Operating Point" tab (lines ~153-178, ~321) to use the Results tab.
- [X] T010 [P] [US1] Test in `tests/bottom_panel.rs`: with the panel narrow, neither area disappears and the retract arrow stays reachable.

**Checkpoint**: side-by-side works; the old tab may still exist.

---

## Phase 4: User Story 2 - No separate Operating Point tab (P1)

**Goal**: tabs are Simulation, Results, Compiler.

- [X] T011 [US2] In `src/ui/bottom_panel.rs`, remove `BottomTab::OperatingPoint`, shrink `BottomTab::ALL` to 3, drop `label` arm, the `has_op` parameter of `tab_strip`, the disabled-tab and `on_disabled_hover_text` logic, and `NO_OP_HINT` if unused. Update the module doc comment. Fix every compile error the compiler reports.
- [X] T012 [US2] In `src/app.rs` `show_operating_point_tab`: a run with `.op` and the panel open selects `BottomTab::Results`; panel retracted keeps "Operating point ready" and does not open it; a run without `.op` changes nothing (remove the "gives way to Simulation" branch). Update its doc comment.
- [X] T013 [P] [US2] Tests in `tests/op_table.rs` and `tests/bottom_panel.rs`: the strip has exactly Simulation, Results, Compiler in that order, none disabled; after a run with `.op` the Results tab is selected; with the panel retracted it stays retracted and the status says "Operating point ready".
- [X] T014 [P] [US2] Update `tests/manual_screenshots.rs` (~line 1593): the operating-point picture uses `BottomTab::Results`; rename the image `operating-point-tab.png` to `results-tab.png` if the manual text is renamed in T019.

**Checkpoint**: single place for the table; no disabled tab.

---

## Phase 5: User Story 3 - Clear state without an operating point (P2)

**Goal**: no misleading right panel.

- [X] T015 [P] [US3] Tests in `tests/results_list.rs`: a `.tran`-only run shows the message and no table rows; no run shows only "Run a simulation to see its results here."; a second run replaces the values and clears a highlighted row that no longer exists.
- [X] T016 [US3] Verify edge cases manually per [quickstart.md](quickstart.md) steps 5-7 (divider drag, narrow panel, long table) and fix layout issues in `src/ui/bottom_panel.rs`.

---

## Phase 6: Polish and cross-cutting

- [X] T017 [P] Frame-time: point `tests/op_table_performance.rs` and `tests/bottom_panel_performance.rs` at the Results tab with 100 list entries and a many-row table; p95 <= 16.7 ms (Constitution X).
- [X] T018 [P] Update the manual: `docs/manual/simulation.md` (tab list, "The operating-point table" section, line ~53/74/82/89), `docs/manual/plot-pane.md` (~line 18), `docs/manual/interface.md` (~line 11), `docs/manual/troubleshooting.md` (~line 56); fix links to the removed tab.
- [X] T019 Regenerate manual screenshots via `tests/manual_screenshots.rs` with text alternatives; run `tests/manual.rs` to check links.
- [X] T020 Identity review (Constitution IX): icon and thumbnail do not show the bottom panel; record "no change" in `plan.md`.
- [X] T021 Run `cargo fmt --check`, `cargo clippy -- -D warnings`, and the full capped test suite; mark the spec Status as Implemented.

---

## Dependencies

- T001-T002 -> T003 -> US1 (T004-T010) -> US2 (T011-T014) -> US3 (T015-T016) -> Polish.
- T011 depends on T004 and T006-T007 (nothing may still need the old variant).
- T017-T018 can run in parallel with each other after T014.

## Parallel examples

- After T007: T008, T009, T010 together (different test files).
- After T012: T013 and T014 together.
- Polish: T017 and T018 together.

## Implementation strategy

MVP = Phase 3 (US1): the table shows beside the list while the old tab still works. Then remove the tab (US2), then the empty states (US3), then polish. Each phase ends compiling with passing tests.
