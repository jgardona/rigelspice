---

description: "Task list for the node and part probe"
---

# Tasks: Node and Part Probe

**Input**: Design documents from `/specs/028-node-probe/`

**Prerequisites**: [plan.md](plan.md), [spec.md](spec.md)

**Tests**: required. Constitution Principle V requires tests for every behavior change, and Principle X requires a frame-time test for every changed UI element.

**Organization**: tasks are grouped by user story so that each story can be implemented and tested on its own. User Story 3 (the operating-point view) was implemented first, before this list existed, and was later removed (see Phase 2).

**Ground rules for every task**:
- **RSpice is used only for implementation ideas.** Never copy or translate RSpice code, comments or text into this repository.
- **Cap builds** and tests: `systemd-run --user --scope -p MemoryMax=4G -p MemorySwapMax=512M -p OOMPolicy=continue env CARGO_BUILD_JOBS=2 RUST_TEST_THREADS=4 nice -n 10 cargo …`. Uncapped runs have been OOM-killed.
- Do not edit sources while a build or test run is in progress.

## Format: `[ID] [P?] [Story] Description`

- **[P]**: can run in parallel (different files, no dependency on an incomplete task)
- **[Story]**: the user story the task belongs to (US1, US2, US3)

---

## Phase 1: Setup

- [X] T001 Point `.specify/feature.json` at `specs/028-node-probe`.
- [X] T002 Bump `version` in the workspace `Cargo.toml` from 0.6.3 to 0.6.4 and run `cargo check` so `Cargo.lock` picks it up (Constitution VII: before 1.0.0 a backward-compatible feature is a PATCH; the 0.7.0 in the first draft of the plan was wrong).

---

## Phase 2: User Story 3 - Operating point at a glance (REMOVED)

> Removed on 2026-12-11 at the maintainer's request: the operating-point work (values on the drawing, the plot pane that fits a table, the new table with sections, filter, order, a click on a row, nets with no label, the change since the previous run and the parameters of devices). It did not do what was wanted, which is the table of RSpice with its comparison against a baseline run chosen by the reader. A copy of that work is kept in `git stash` ("backup antes de remover a feature de operating point"). Its tasks are kept for the record and marked `[-]`.

- [-] T003 [US3] `src/ui/dock.rs`: `show_plot_panel(ui, settings, fit, content)`; a fitting panel is not resizable, has its own id and state, is at most `plot_size`, and never writes `plot_size`.
- [-] T004 [US3] `src/ui/canvas/badge.rs`: `Badge`, `Kind`, `Place`, `visible`, `draw`, with unit tests of placement and overlap.
- [-] T005 [US3] `src/app/meters.rs`: `Site`, `op_sites`, `op_badges`; `meters.current` no longer needs a meter; `MeterOverlay.badges`; drawn from `src/ui/canvas/interaction.rs`.
- [-] T006 [US3] `Settings::show_op_values` (default true), `Command::ToggleOpValues`, the menu item and its tests in `src/settings.rs`.
- [-] T007 [US3] `tests/op_values.rs`: badges, toggle, stale drawing, fitted dock on top and on a side, size restored.
- [-] T008 [US3] Manual text in `docs/manual/plot-pane.md` and `docs/manual/meters.md`.
- [-] T009 [US3] `tests/op_values_performance.rs`: frame time (95th percentile at most 16.7 ms, release build, ignored in debug) with 200 badges on a drawing being panned and zoomed, and with the fitted dock while the plot alternates between an operating point and a transient (FR-010).

---

## Phase 3: User Story 1 - Click a net or a part (P1)

**Goal**: a click on a wire or a part shows its signal, with a glow, and releases cleanly.

- [X] T010 [US1] `src/ui/canvas/interaction.rs`: add `ProbeHit { Meter(ComponentId), Wire(WireId), Part(ComponentId) }` and `out.probe_click: Option<Option<ProbeHit>>`, set on the same click that sets `meter_click`, with the same guards (Select tool, not a double click, no Shift, no Space). `meter_click` stays for the meters' existing paths.
- [X] T011 [P] [US1] `src/app/probes.rs` (declared in `src/app.rs`): `Probe { Net(String), Part(ComponentId) }`, `Probes { active, owned }`, and the pure `fn probe_signal(...) -> Result<String, ProbeRefusal>` with `ProbeRefusal` texts for ground, no results, stale results, no current, inside a subcircuit. Unit tests of every refusal and of the signal name.
- [X] T012 [P] [US1] `src/ui/canvas/meter.rs`: `NetGlow { color, wires }` in `MeterOverlay.net_glows`, drawn by `draw_glows`; tests of the overlay's equality and drawing order are covered by T014.
- [X] T013 [US1] `src/app.rs` and `src/app/probes.rs`: `handle_probe_click`; resolve a wire to its net with `Connectivity`; start, switch and release a probe as FR-003 says (a trace the probe added is hidden on release, one that was already checked is kept); selecting a meter releases a probe and the reverse; `Esc`, a new run and a new circuit release it; refusals go to the status bar; the glow takes the trace color from `plot.trace_color`, neutral when not displayed or when the drawing no longer matches.
- [X] T014 [US1] `tests/probes.rs`: acceptance scenarios 1 to 9 of User Story 1, with the simulator scripted.
- [X] T015 [US1] `tests/probe_performance.rs`: frame time while clicking through 40 nets on a drawing with demanding results (release, ignored in debug).

**Checkpoint**: probing labeled nets and parts works; meters unchanged.

---

## Phase 4: User Story 2 - Probe a net with no label (P2)

**Goal**: the voltage of a generated-name net can be probed without loosening spec 011.

- [X] T016 [P] [US2] `crates/rigelspice-core/src/signal/unlabeled.rs`: `Stash` and `UnlabeledNodes::split_from(&self, &mut ResultSet) -> (HiddenSignals, Stash)`; `remove_from` becomes a wrapper that drops the stash. Unit tests: the stash holds what was removed, per plot; `remove_from` behaves exactly as before.
- [X] T017 [US2] `src/app.rs` and `src/app/probes.rs`: keep the stash of the run; a probe of a generated net brings its vector back into the shown results (`Arc::make_mut` on the run output, once) and removes it on release, hiding its check; the vector is never added to `PlotView.hidden`'s reach: the table, the math signals and the list of a later run are as before.
- [X] T018 [US2] `tests/probes.rs`: acceptance scenarios 1 to 3 of User Story 2; after release `v(n001)` is absent from the signal list and from a math expression; the signal list still omits it.

**Checkpoint**: every net of a drawing can be probed.

---

## Phase 5: Polish and constitution work

- [X] T019 Manual (Principle VIII): new `docs/manual/probes.md`, linked from `docs/manual/README.md`, `meters.md` and `plot-pane.md`; screenshot `probe-net.png` (a probed net glowing with its trace) added to `tests/manual_screenshots.rs` and generated with `RIGELSPICE_UPDATE_ASSETS=1 cargo test --features render-tests --test manual_screenshots`, each with alt text. If the render test cannot run here, say so in the report instead of committing images that were not generated.
- [X] T020 Visual identity review (Principle IX): record in `plan.md` that the icon and the thumbnail need no change, with the reason.
- [X] T021 Constitution check in `plan.md` against every principle, and the status of the phases.
- [X] T022 Quality gates: `cargo fmt --all --check`; `cargo clippy --all-targets --all-features -- -D warnings`; `cargo test --all-features`; `cargo test --release --workspace --all-features -- --include-ignored` (capped).

---

---

## Phase 6: Plot to drawing (plan phase 3)

- [X] T023 [US1] `src/ui/plot_pane/hover.rs`: `y_at` (the value of a trace's lines at an X) and `Nearest`, with unit tests; `draw.rs` offers each trace to it while the plot is drawn, and a trace within 8 points of the pointer is pointed at as its legend entry is (`legend_hover`).
- [X] T024 [US1] `src/app/probes.rs`: `update_hover` finds the place of the signal pointed at (a net for `v(name)`, a part for `i(designator)`, nothing for an expression) and adds it to the overlay in the color of its trace, grey when the results are stale; called from `update_meters` with what the list, the legend and the trace point at.
- [X] T025 [US1] `tests/probes.rs`: pointing at a voltage, a current, a signal with no place, stale results and the trace itself.
- [X] T026 [US1] `tests/probe_performance.rs`: frame time while the pointer sweeps 40 displayed traces.
- [X] T027 Manual: "From the plot to the drawing" in `docs/manual/probes.md`, linked from `plot-pane.md`.

## Dependencies and order

- T001, T002 first. T003 to T009 are done.
- Phase 3: T010, T011 and T012 can proceed in parallel; T013 needs all three; T014 and T015 need T013.
- Phase 4 needs Phase 3. T016 is independent of the app and can start earlier; T017 needs T013 and T016; T018 needs T017.
- Phase 5 comes last; T019 needs the screenshots' scenes to exist after T013 and T017.
