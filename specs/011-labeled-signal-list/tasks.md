---

description: "Task list for Signal List of Labeled Signals"
---

# Tasks: Signal List of Labeled Signals

**Input**: Design documents from `specs/011-labeled-signal-list/`

**Prerequisites**: [plan.md](plan.md), [spec.md](spec.md), [research.md](research.md),
[data-model.md](data-model.md), [contracts/listed-signals.md](contracts/listed-signals.md),
[quickstart.md](quickstart.md)

**Tests**: required by constitution Principle V. Write each story's tests first and see them fail,
except where a task says the behavior already follows from earlier work.

**Organization**: tasks are grouped by user story.

## Format: `[ID] [P?] [Story] Description`

- **[P]**: can run in parallel with its neighbors (different files, no unfinished dependency)
- **[Story]**: US1, US2 or US3 of [spec.md](spec.md)

## Rules for every task

- English only; no `unsafe`; no new dependency; public items get `///` documentation.
- Run every cargo command in a memory-capped scope (16 GB machine), long ones in the background,
  and do not edit sources while they build:
  `systemd-run --user --scope --quiet -p MemoryMax=4G -p MemorySwapMax=512M -p OOMPolicy=continue env CARGO_BUILD_JOBS=2 RUST_TEST_THREADS=4 nice -n 10 cargo …`
- Core tests against ngspice need `--features ngspice-tests` (ngspice on `PATH`).
- Commit only when the user asks. Every commit needs its own patch version (Principle VII).

---

## Phase 1: Setup

- [X] T001 Set `version = "0.4.1"` under `[workspace.package]` in `Cargo.toml` and update the two
  workspace entries of `Cargo.lock` (run `cargo check`); if 0.4.1 is already committed, use the
  next patch number

---

## Phase 2: Foundational (blocks all user stories)

**Purpose**: the netlist can tell which node names were generated; operating points can be
recognized in the core.

- [X] T002 [P] In `crates/rigelspice-core/src/connectivity.rs`, add to `struct Net` the field
  `pub generated: bool`, documented as "true when the name was made up because the net has no
  label; false for ground and labeled nets". Set it in `Connectivity::build` (true only in the
  branch that calls `next_name`). Add a unit test with one labeled net, one ground net and one
  unlabeled net
- [X] T003 [P] In `crates/rigelspice-core/src/sim/results.rs`, add
  `PlotData::is_operating_point(&self) -> bool` returning
  `self.analysis == AnalysisKind::Op || self.scale.data.len() <= 1`, with a unit test; make
  `is_operating_point` in `src/ui/plot_pane/mod.rs` call it, keeping its signature
- [X] T004 In `crates/rigelspice-core/src/netlist/writer.rs`, add to `struct Netlist` the fields
  `pub generated_nodes: Vec<String>` ("names of the generated nets") and
  `pub labeled_nodes: Vec<String>` ("names of the labeled nets", ground excluded), filled in
  `build()` from `conn.nets` using `Net::generated` and `Net::is_ground`. `Netlist::text()` must
  not change. Add a unit test for a drawing with a label, a ground and an unlabeled net (needs
  T002)

**Checkpoint**: `cargo test` passes; nothing visible changed.

---

## Phase 3: User Story 1 - See only the voltages that have a label (Priority: P1) 🎯 MVP

**Goal**: voltages of unlabeled nodes, subcircuit nodes included, are gone from the signal list.

**Independent test**: simulate a circuit with labeled and unlabeled nodes; the list and its count
show only the labeled voltages and the currents.

- [X] T005 [US1] Create `crates/rigelspice-core/src/signal/unlabeled.rs` (declare `pub mod
  unlabeled;` in `signal/mod.rs`) with documented signatures and failing unit tests. API:
  `UnlabeledNodes` (derives `Clone, Debug, Default, PartialEq, Eq`) with
  `of(netlist: &Netlist) -> Self`, `contains(&self, vector: &Vector) -> bool` and
  `remove_from(&self, results: &mut ResultSet) -> HiddenSignals`; `HiddenSignals` (same derives)
  with `contains(&self, name: &str) -> bool`. Tests cover every row of the two tables of
  `contracts/listed-signals.md` "Which voltages are hidden": generated `v(n001)`;
  `v(xop1.int)` and nested `v(xo.xin.m)` also when no instance is visible (included file);
  `v(q1#collector)`; a label `n001` and a label `x1.out` stay; a node `x.y` typed on a top-level
  element line stays; `v(x1.m)` is hidden although a `B` source line mentions `v(x1.m)`, because
  `x1` is an element; upper-case input; a current, a `notype` vector and `v(copy)` stay;
  `UnlabeledNodes::default()` hides nothing; operating-point plots and every plot's scale are
  untouched; the removed names are in `HiddenSignals`, whose `contains` ignores spaces and letter
  case
- [X] T006 [US1] Implement `crates/rigelspice-core/src/signal/unlabeled.rs` (research R2, R3).
  Hold four lower-case sets: generated (`netlist.generated_nodes`), labels
  (`netlist.labeled_nodes`), elements (first word of each `Line::Element` of
  `netlist::reader::read(&netlist.text())`, so `.control` and `.subckt` blocks are excluded) and
  written (all words of those lines, split at whitespace, `(`, `)`, `,` and `=`). A vector is
  unlabeled when its quantity is `Quantity::Voltage`, its name is `v(NODE)`, `NODE` is not a
  label, and either `NODE` is generated, or `NODE` has an inner-node form (starts with `x` and
  contains `.`, or contains `#`) and either is not written or the part before its first `.` or `#`
  is an element. `remove_from` removes such vectors from every plot for which
  `is_operating_point()` is false, never the scale. For `HiddenSignals::contains` make
  `normalized` in `signal/math.rs` `pub(super)` and compare with it
- [X] T007 [P] [US1] In `tests/signal_selector.rs`, add failing tests for the acceptance scenarios
  of User Story 1. Setup helper: a document with one resistor at grid (0, 0), a label `Vin` on its
  left terminal (`add_label` at (-2, 0)) and the text block `.tran 10u 5m uic`, so the other net
  is generated `n001`; script results with `v(n001)` first, then `v(vin)`, `v(x1.m)`, `i(v1)`,
  run with `common::simulate`. Assert: the list shows `v(vin)` and `i(v1)` only; the button reads
  `Signals 1/2`; the default displayed signal is `v(vin)`; **Show listed** displays two signals;
  adding a label `mid` on the right terminal and simulating with `v(mid)` lists it; a displayed
  `v(mid)` is no longer displayed after the label is removed and the circuit simulated again;
  editing the labels after a run without running again leaves the list unchanged (FR-006); an
  operating-point result still shows `v(n001)` in its table
- [X] T008 [P] [US1] In `tests/dock_and_plot.rs`, rename the vector `v(n001)` of `dc_results` to
  `v(a)`: `v(n001)` is a generated name of that test's drawing
- [X] T009 [US1] In `src/app.rs`, add the field `run_unlabeled: UnlabeledNodes` beside
  `run_netlist` (initialize with the default). In `start_run`, set it from
  `UnlabeledNodes::of(&netlist)` of the generated netlist. In `poll_run`, in the
  `RunStatus::Succeeded` arm, after `self.run = None` (which drops the handle's share), call
  `self.run_unlabeled.remove_from(..)` on the results through `Arc::make_mut(&mut out)`, before
  `on_new_results`, `last_success` and `last_output` use them. Failed and stopped runs change
  nothing. T007 and T008 pass
- [X] T010 [US1] In `crates/rigelspice-core/tests/ngspice_e2e.rs`, add a test that builds a drawing
  with a labeled node, an unlabeled node, a text block with a `.subckt` and an instance of it, and
  a `.include` of a file (written to a `TempDir` used as `working_dir_hint`) that defines a nested
  subcircuit and instantiates it; run ngspice, apply `UnlabeledNodes::of(&netlist)` and assert the
  exact remaining and removed names (such as `v(xinc.m)`, `v(xo.xin.m)`, `v(n001)`)

**Checkpoint**: User Story 1 works in the application. The Math dialog already offers only the
remaining signals.

---

## Phase 4: User Story 2 - See the signals that the script creates (Priority: P1)

**Goal**: every signal a `.control` section creates stays listed.

**Independent test**: add a script that defines `first_drop`, simulate, display it from the list.

No production change is expected: only voltages known to be unlabeled are removed (research R2).
If a test of this phase fails, fix `signal/unlabeled.rs`.

- [X] T011 [P] [US2] In `tests/signal_selector.rs`, using the setup of T007, add a test whose
  results also hold `first_drop` (`Quantity::Other("notype")`), `v(copy)` (voltage) and `i(cur)`
  (current): all are listed although `v(n001)` is not, and `first_drop` can be displayed from the
  list
- [X] T012 [P] [US2] In `crates/rigelspice-core/tests/ngspice_e2e.rs`, add the divider of
  `quickstart.md` (V1 DC 1, R1 to R4 of 1k in series to ground, labels `Vin`, `Vin1`, `Vin2`, no
  label between R3 and R4, and its text block): assert that after removal it has exactly `v(vin)`,
  `v(vin1)`, `v(vin2)`, `i(v1)` and `first_drop` (SC-001). In a second case add a subcircuit with
  an inner node `m`, an instance `X1` and the script line `let inner = v(x1.m)`: assert that
  `v(x1.m)` is removed and the script's copy (`v(inner)`) stays
- [X] T013 [P] [US2] In `crates/rigelspice-core/tests/examples_sim.rs`, add a test over every file
  of `repository_examples()` and the three circuits of `docs/manual/examples/`: load, generate,
  run, apply the removal and assert (SC-002) that no plot other than an operating point keeps a
  voltage of `netlist.generated_nodes` or of the form `v(x….…)`, that every voltage of
  `netlist.labeled_nodes` and every vector not named `v(…)` is still there

**Checkpoint**: User Stories 1 and 2 work.

---

## Phase 5: User Story 3 - Calculate only with the signals that are listed (Priority: P2)

**Goal**: the Math dialog neither offers nor accepts a hidden voltage, and says why.

**Independent test**: in the divider, the dialog offers the listed signals only, and an expression
naming `v(n001)` is refused with the message about the label.

- [X] T014 [US3] In `crates/rigelspice-core/src/signal/math.rs`, add the variant
  `UnlabeledNode { name: String, position: usize }` to `MathError` with
  `#[error("cannot use '{name}' at position {position}: the node needs a label")]` and a unit test
  of the message
- [X] T015 [P] [US3] In the tests of `src/ui/plot_pane/math.rs`, add a failing test. Get
  `HiddenSignals` by building `UnlabeledNodes::of(&generate_lenient(&schematic))` for a schematic
  with one unconnected resistor (nets `n001`, `n002`) and calling `remove_from` on the fixture
  plot with an added voltage `v(n001)`; set it on the view. Then `save_math` of
  `v(out) - v(n001)`, of `"V(N001)"` and an edit to such an expression return `UnlabeledNode` with
  the written name and position and change nothing; a misspelled name still returns
  `UnknownSignal`
- [X] T016 [P] [US3] In `tests/plot_view.rs` (helpers near "Opens **Math…**"), add tests for the
  acceptance scenarios of User Story 3 with a labeled drawing as in T007: buttons `+ v(vin)` and
  `+ i(v1)` exist and `+ v(n001)` does not; no drawn text of the dialog contains `n001`; adding
  `v(vin) - v(n001)` shows the message of `contracts/listed-signals.md`; currents and script
  signals are accepted; a math signal on `v(mid)` is listed as `<name> (unavailable)` after the
  label is removed and available again after it is restored; a result without a listed voltage
  still opens the dialog. Only the message assertions are expected to fail before T017
- [X] T017 [US3] In `src/ui/plot_pane/view.rs`, add the field `pub(super) hidden: HiddenSignals` to
  `PlotView` (default empty, reset in `on_new_results`) and `pub fn set_hidden(&mut self, hidden:
  HiddenSignals)`, documented to be called after `on_new_results`. In
  `src/ui/plot_pane/math.rs`, make `save_math` turn `MathError::UnknownSignal` into
  `UnlabeledNode` when `self.hidden.contains(&name)`
- [X] T018 [US3] In `src/app.rs` `poll_run`, pass the `HiddenSignals` returned by `remove_from` to
  `self.plot.set_hidden` after `on_new_results`. T015 and T016 pass

**Checkpoint**: all stories work.

---

## Phase 6: Performance (Principle X, SC-004)

- [X] T019 In `tests/plot_perf.rs`, replace `the_signal_list_stays_under_100_ms_with_1000_signals`
  by `the_signal_list_keeps_60_fps_with_1000_signals`: at least 20 frames each for opening and
  open, scrolling, and filtering; assert for each that the 95th percentile of the frame times is at
  most 16.7 ms. Update the file's head comment; keep it ignored in debug builds with the reason
- [X] T020 In `tests/plot_perf.rs`, add `the_math_dialog_keeps_60_fps_with_1000_signals`: the same
  measure for opening and open, scrolling, and typing in the **Expression** field of **Math…**
  (research R6 gives about 2 ms)

---

## Phase 7: Manual and Visual Identity (required for every feature)

- [X] T021 [P] In `docs/manual/plot-pane.md`, under "Choosing signals", say which signals are
  listed (labeled voltages, node names typed in netlist text, currents, script signals, math
  signals), that voltages of unlabeled and subcircuit nodes are not, and that a label and a new
  run make a voltage appear
- [X] T022 [P] In `docs/manual/math-and-spectrum.md`, say that expressions use listed signals only,
  quote the refusal message and what happens to a math signal whose label is removed
- [X] T023 [P] In `docs/manual/simulation.md`, after "Nodes you did not label get names such as
  `n001`", say that their voltages are not listed in the plot pane (except in the operating-point
  table)
- [X] T024 [P] In `docs/manual/troubleshooting.md`, add the entry "A voltage is missing from the
  list": label the node and run again; inner nodes of subcircuits are never listed
- [X] T025 Regenerate the pictures with
  `RIGELSPICE_UPDATE_ASSETS=1 cargo test --features render-tests --test manual_screenshots`,
  update scenes in `tests/manual_screenshots.rs` and texts in `docs/manual/` that expect removed
  signals or old counts, look at every changed picture (at least `signal-list.png` and
  `math-dialog.png`), and set `Describes RigelSpice 0.4.1` in `docs/manual/README.md` (use the
  version of T001; needs T021 to T024)
- [X] T026 [P] Review `assets/identity/` icon and thumbnail against the finished feature; the plan
  expects **no change**. Record any other outcome in `plan.md` and, if
  `assets/identity/thumbnail.png` changed, tell the maintainer to publish it in the GitHub
  repository settings

---

## Phase 8: Polish

- [X] T027 Run the gates of the workspace (`Cargo.toml` at the repository root) and fix what
  fails: `cargo fmt --all --check`,
  `cargo clippy --all-targets --all-features -- -D warnings`, `cargo test --all-features`,
  `cargo test --release --workspace --all-features -- --include-ignored`
- [X] T028 Walk through the manual validation table of
  `specs/011-labeled-signal-list/quickstart.md` in the running application, including the
  `active-bandpass.cir` example; report any step that needs the maintainer
  - 2026-11-30: all steps passed, driven by a temporary test (since removed) on the application
    without a window and with ngspice-47. A visual check in the window is left to the maintainer.

---

## Phase 9: Internal currents and every analysis (added 2026-11-30)

Requested by the maintainer after Phase 8: hide the currents inside subcircuits, and apply the rule
to all kinds of simulations, the operating point included (FR-005, FR-014, FR-015, SC-006).

- [X] T029 Add failing tests: internal currents, transfer-function impedances and removal from every
  plot in `crates/rigelspice-core/src/signal/unlabeled.rs`; the table and its empty message in
  `tests/signal_selector.rs`; the Math dialog in `tests/plot_view.rs`
- [X] T030 Implement the current rule, the impedance exemption and the removal from every plot in
  `crates/rigelspice-core/src/signal/unlabeled.rs`, and `MathError::InternalCurrent` in
  `signal/math.rs` and `src/ui/plot_pane/math.rs`
- [X] T031 Leave hidden signals out of the operating-point table in `src/ui/plot_pane/mod.rs`
- [X] T032 Test every analysis against ngspice in `crates/rigelspice-core/tests/ngspice_e2e.rs` and
  extend the sweep of `examples_sim.rs` to currents and operating points
- [X] T033 Update `docs/manual/`, regenerate and review the screenshots
- [X] T034 Run the four gates of T027 again

---

## Phase 10: Inside a part, only through scripts (added 2026-11-30)

- [X] T035 Give each hidden signal its reason in `crates/rigelspice-core/src/signal/unlabeled.rs`,
  and replace `MathError::InternalCurrent` by `MathError::Inside`, which points to a script, with
  tests, also against ngspice, that a script copy reaches an inner voltage and current
- [X] T036 Update `docs/manual/`, regenerate the screenshots and run the four gates of T027

---

## Dependencies & Execution Order

```text
T001 → T002 ─┬→ T004 → US1 (T005 → T006 → T009 → T010)
       T003 ─┘                 T007, T008 ┘
US1 → US2 (T011, T012, T013)
US1 → US3 (T014 → T015, T016 → T017 → T018)
US2 + US3 → Performance (T019 → T020) → Manual (T021–T026) → Polish (T027 → T028)
```

- **US1** needs the foundation only.
- **US2** needs US1; it is independent of US3.
- **US3** needs US1 (the removal and `HiddenSignals`); it is independent of US2.
- Tasks in the same file are done in order: `signal_selector.rs` (T007, T011), `ngspice_e2e.rs`
  (T010, T012), `app.rs` (T009, T018), `math.rs` of the core (T006, T014).

## Parallel Examples

```text
Foundation:  T002 and T003
US1:         T007 and T008 while T005/T006 are written
US2:         T011, T012 and T013
US3:         T015 and T016
Manual:      T021, T022, T023, T024 and T026
```

Parallel means different files. Cargo builds still run one at a time because of the memory limit.

## Implementation Strategy

1. **MVP**: Setup, Foundation, US1. The reported clutter is gone; validate with quickstart steps 1,
   2, 9 and 10.
2. **US2**: confirms with tests that nothing the user calculated is lost. Ship with the MVP, since
   both stories are P1.
3. **US3**: the clear refusal in the Math dialog.
4. Performance tests, manual, pictures, gates, quickstart.
