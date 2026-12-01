---

description: "Task list for the Probe Tool"
---

# Tasks: Probe Tool

**Input**: Design documents from `specs/015-probe-tool/`

**Prerequisites**: [plan.md](plan.md), [spec.md](spec.md), [research.md](research.md),
[data-model.md](data-model.md), [contracts/probe-ui.md](contracts/probe-ui.md),
[quickstart.md](quickstart.md)

**Tests**: required by constitution Principle V. Write each story's tests first and see them fail,
except where a task says the behavior already follows from earlier work.

**Organization**: tasks are grouped by user story.

## Format: `[ID] [P?] [Story] Description`

- **[P]**: can run in parallel with its neighbors (different files, no unfinished dependency)
- **[Story]**: US1 to US6 of [spec.md](spec.md)

## Rules for every task

- English only; no `unsafe`; no new dependency; public items get `///` documentation.
- Run every cargo command in a memory-capped scope (16 GB machine), long ones in the background,
  and do not edit sources while they build:
  `systemd-run --user --scope --quiet -p MemoryMax=4G -p MemorySwapMax=512M -p OOMPolicy=continue env CARGO_BUILD_JOBS=2 RUST_TEST_THREADS=4 nice -n 10 cargo …`
- Core tests against ngspice need `--features ngspice-tests` (ngspice on `PATH`).
- Messages are exactly those of [contracts/probe-ui.md](contracts/probe-ui.md).
- Commit only when the user asks. Every commit needs its own patch version (Principle VII).

---

## Phase 1: Setup

- [X] T001 Set `version = "0.4.8"` under `[workspace.package]` in `Cargo.toml` and update the two
  workspace entries of `Cargo.lock` (run `cargo check`); if 0.4.8 is already committed, use the
  next patch number

---

## Phase 2: Foundational (blocks all user stories)

**Purpose**: the withheld data, the new signal group, the probe data types and the tool skeleton
that every story builds on.

- [X] T002 In `crates/rigelspice-core/src/signal/unlabeled.rs`, make `UnlabeledNodes::remove_from`
  keep what it removes: `HiddenSignals` gains, per plot index, the removed `Vector`s keyed by the
  normalized name (research R1), moved out of the plot and not copied. Add
  `HiddenSignals::withheld(&self, plot: usize, name: &str) -> Option<&Vector>` and
  `HiddenSignals::reveal(&mut self, name: &str)`, after which `contains` and `reason` no longer
  report that name (so math accepts exactly the revealed names). `HiddenSignals` drops its `Eq`
  derive and keeps `PartialEq`; fix the callers that need `Eq`. Unit tests: a removed vector is
  retrievable with its samples unchanged; `reveal` frees one name and no other; the plot itself
  still lacks the vector; every existing spec 011 test still passes
- [X] T003 [P] In `crates/rigelspice-core/src/signal/listing.rs`, add `SignalGroup::Probed` as the
  first variant (label `"Probed"`), update `ALL` and the ordering, and keep `From<&Quantity>`
  unchanged. Unit test: `arrange` lists the group first and only when it has entries
- [X] T004 [P] Create `crates/rigelspice-core/src/signal/probe.rs` and add `pub mod probe;` to
  `crates/rigelspice-core/src/signal/mod.rs`. Define, per [data-model.md](data-model.md): `Probe`,
  `ProbeKind` (`Voltage`, `Current`, `Differential`), `PendingDifferential`, `ProbeSet` with
  `revision: u64`, and `ProbeError` with the variants `NoResult`, `CircuitChanged`, `NotInResult`,
  `CurrentNotInResult`, `Ground`, `SameNet`, `NothingThere`. `ProbeError`'s `Display` gives the
  exact text of the contract table (`thiserror`, already a dependency), with the net or element
  name inserted and the `.save @<element>[i]` hint for elements other than sources and
  inductors. Constructors and accessors only; no behavior yet. Unit test: every `Display` text
  equals the contract text
- [X] T005 In `src/ui/canvas/interaction.rs`, add `Tool::Probe { mode: ProbeMode, pending:
  Option<GridPoint> }` with `ProbeMode::{Single, Differential}` (default `Single`), and
  `CanvasOutput::probe_click: Option<ProbeClick { at: GridPoint, shift: bool }>`. Make every
  `match` on `Tool` compile (draw nothing and place nothing for it). No behavior yet
- [X] T006 [P] In `src/ui/component_bar.rs` add `ToolKind::Probe` after `Label`, selected state
  and click handler as for the other tools; in `src/ui/icons.rs` draw a probe icon (a test-probe
  tip with a small waveform, original work). Tooltip `Probe (P)`. Existing panel tests must pass
- [X] T007 In `src/app.rs`, add `probes: ProbeSet` to `App`, cleared whenever a document is opened,
  created or closed, and never passed to `Document`, the file writer or the history. Add
  `fn handle_probe_click(&mut self, click: ProbeClick)` as a stub that does nothing, called when
  the canvas output carries one

**Checkpoint**: the application builds, the tool can be chosen, and nothing else changes.

---

## Phase 3: User Story 1 - Click a net to plot its voltage (Priority: P1) 🎯 MVP

**Goal**: a click on a net, wire, junction, label or pin adds its voltage to the plot with no new
simulation; clicking it again removes it.

**Independent test**: simulate a divider with one labeled and one unlabeled net, probe each, and
see two traces with no second run.

### Tests for User Story 1

- [X] T008 [P] [US1] Unit tests in `crates/rigelspice-core/src/signal/probe.rs`: `toggle_voltage`
  adds `v(<name>)` lower-cased and removes it on the second call; a labeled and an unlabeled net
  both work; two probes never share a target; `revision` rises on every change; `clear` empties
  the set
- [X] T009 [P] [US1] In `crates/rigelspice-core/tests/probe_ngspice.rs` (feature `ngspice-tests`),
  simulate a 10 V source with two 1 kΩ resistors and an unlabeled middle net: after
  `remove_from`, the withheld `v(n001)` equals 5 V at every point (analytical divider) and the
  plot still lacks it
- [X] T010 [P] [US1] In `tests/probe_tool.rs` (new, use `tests/common`), UI scenarios for
  User Story 1: choosing the tool with `P`; a click on the unlabeled net adds a trace and lists
  the signal under **Probed**; a click on a pin does the same as on its wire; a second click
  removes it; no simulation starts (the run state does not change); other traces, cursors and
  the zoom are untouched (FR-019)

### Implementation for User Story 1

- [X] T011 [US1] In `crates/rigelspice-core/src/signal/probe.rs`, implement `ProbeSet::toggle_voltage(
  net: &Net, anchor: GridPoint, available: impl Fn(&str) -> bool) -> Result<ProbeChange,
  ProbeError>` (adds or removes; `NotInResult` when `available` says no; `Ground` for ground) and
  `ProbeSet::refresh(&mut self, conn: &Connectivity)` which recomputes each probe's signal from
  its anchor and drops those whose anchor is on no net
- [X] T012 [US1] In `src/ui/plot_pane/view.rs`, add the effective plot: `PlotView::effective_plot(
  &self, results: &ResultSet, probes: &ProbeSet) -> Cow<PlotData>` returning the shown plot with
  the withheld vectors of the probes appended, cached by `generation` and `ProbeSet::revision`;
  make `traces.rs` (`cached_traces`, `build_traces`), the measurements, cursors and export read it.
  Call `HiddenSignals::reveal` for each probed name. Unit test: a probed unlabeled voltage is
  drawn, measured and exported like any other signal
- [X] T013 [US1] In `src/ui/plot_pane/signal_list.rs`, show the `Probed` group: a probed signal is
  listed there and nowhere else while its probe exists, in the order the probes were added, and
  obeys the filter, **Show listed**, **Hide all** and **Only**. Adding a probe displays the signal
  at once with `Selection::show`; removing it hides it
- [X] T014 [US1] In `src/ui/canvas/interaction.rs`, with `Tool::Probe` active make a click set
  `CanvasOutput::probe_click` using the existing hit tests (`hit_test`, `terminal_at`): wire,
  junction, label or pin give a net click. Key `P` (no modifier, ignored while typing or while the
  signal list is open, as `W` and `L` are) chooses the tool; `Esc` leaves it. Status line as in
  the contract
- [X] T015 [US1] In `src/app.rs`, implement `handle_probe_click` for a net click: build
  `Connectivity` of the drawing, find the net, call `toggle_voltage` with a lookup into the
  plot's vectors and the withheld ones, then display or hide the signal. Call
  `ProbeSet::refresh` after each successful run and after each edit
- [X] T016 [P] [US1] In `src/ui/canvas/probe.rs` (new, `mod probe;` in `canvas/mod.rs`), draw the
  voltage marker (a small disc and the signal name) in the color of the signal's slot with
  `palette::color`, neutral grey when the signal is not displayed (FR-016); draw it after the
  schematic. Readable in both themes

**Checkpoint**: User Story 1 passes on its own. This is the MVP.

---

## Phase 4: User Story 2 - Probe the current of an element (Priority: P1)

**Goal**: a click on an element's body plots its current, with a marker that shows the reference
direction.

**Independent test**: a source feeding a resistor: click each body; the source current appears,
the resistor gives the `.save` message, and with the `.save` line it appears too.

### Tests for User Story 2

- [X] T017 [P] [US2] Unit tests in `signal/probe.rs`: `toggle_current` finds the vector under
  `i(<element>)`, `<element>#branch` and `i(@<element>[i])` ignoring case; a second call removes
  it; an element with none gives `CurrentNotInResult`
- [X] T018 [P] [US2] In `tests/probe_ngspice.rs`: with real ngspice, `i(v1)` and an inductor
  current are present, a resistor current is absent without `.save @r1[i]` and present with it;
  the probed trace equals the signal in the list sample for sample, sign included (FR-006, SC-003)
- [X] T019 [P] [US2] In `tests/probe_tool.rs`: clicking a source body and an inductor body adds
  currents; clicking a resistor body shows the `.save` message and adds nothing; the marker is an
  arrow along the reference direction

### Implementation for User Story 2

- [X] T020 [US2] In `signal/probe.rs`, implement `ProbeSet::toggle_current(component: ComponentId,
  element: &str, kind: ComponentKind, lookup: impl Fn(&str) -> Option<String>)` using the names of
  research R2; the error carries the element name and whether to include the `.save` hint
  (sources and inductors do not get it)
- [X] T021 [US2] In `src/ui/canvas/interaction.rs`, a click on a component body (not on a pin)
  sets `probe_click`; subcircuit-internal elements have no body to click. In `src/app.rs` resolve
  it with `toggle_current`; ground components give `Ground`
- [X] T022 [P] [US2] In `src/ui/canvas/probe.rs`, draw the current marker: an arrow on the element
  along the direction in which the plot counts the current (into the positive terminal for
  sources, from the first to the second terminal for two-terminal parts)

**Checkpoint**: Stories 1 and 2 pass together.

---

## Phase 5: User Story 3 - Measure the voltage between two nets (Priority: P2)

**Goal**: a Differential mode, or `Shift`+click, where two clicks give v(A) − v(B).

**Independent test**: probe the two ends of a resistor; the trace equals the same difference
calculated in **Math…**.

### Tests for User Story 3

- [X] T023 [P] [US3] Unit tests in `signal/probe.rs`: `start_differential` then
  `finish_differential` adds one probe named `v(a) - v(b)` with the first net on the plus side;
  `cancel_pending` clears it; the same net twice gives `SameNet` and keeps the pending state; a
  pending state survives `refresh`; the probe is removed when either anchor is gone; clicking
  either marker removes the whole probe
- [X] T024 [P] [US3] In `tests/probe_ngspice.rs`: a differential probe over two unlabeled nets
  equals `v(a) − v(b)` sample for sample (SC-003)
- [X] T025 [P] [US3] In `tests/probe_tool.rs`: the six acceptance scenarios of User Story 3,
  including the temporary `+` marker and the hint after the first click, `Esc`, the mode switch,
  `Shift`+click returning to Single afterward, switching mode or tool mid-probe, and the probe
  appearing in the **Math…** dialog

### Implementation for User Story 3

- [X] T026 [US3] In `signal/probe.rs`, implement `start_differential`, `finish_differential` and
  `cancel_pending` per the state transitions of [data-model.md](data-model.md)
- [X] T027 [US3] In `src/ui/plot_pane/math.rs`, add an owner flag to `MathSignal` (`probe: bool`,
  default false) and register one `MathSignal` named and written `v(A) - v(B)` for each
  differential probe, removed with it; deleting it in the **Math…** dialog removes the probe.
  It evaluates against the effective plot, so unlabeled nets work
- [X] T028 [US3] In `src/ui/canvas/probe.rs`, draw the mode switch (two buttons, **Single** and
  **Differential**, over the bottom right of the canvas while the tool is active), the temporary `+`
  marker, and the finished probe (`+` and `−` joined by a thin line). `Esc`, a mode change or a
  tool change clears a pending first click
- [X] T029 [US3] In `src/ui/canvas/interaction.rs` and `src/app.rs`, pass `shift` with the click
  and route it: `Shift` in Single mode starts a differential probe for that probe only; in
  Differential mode every net click is a first or second click

**Checkpoint**: Stories 1 to 3 pass together.

---

## Phase 6: User Story 4 - Learn why a probe cannot be shown (Priority: P2)

**Goal**: every click that adds nothing says why.

**Independent test**: click before any run, after a netlist-changing edit, and on a missing
current; each time the contract's message appears.

### Tests for User Story 4

- [X] T030 [P] [US4] Unit tests in `signal/probe.rs`: `NoResult`, `NotInResult` and `Ground` come
  from the right cases and add nothing
- [X] T031 [P] [US4] In `tests/probe_tool.rs`: the four acceptance scenarios of User Story 4:
  no result; a netlist-changing edit (a new net) gives `CircuitChanged` while moving a part does
  not; a missing current names the element; the message goes away after a few seconds or on a
  click elsewhere; no probe was added in any case

### Implementation for User Story 4

- [X] T032 [US4] In `src/app.rs`, before resolving a click, return `NoResult` when there is no
  shown result, and `CircuitChanged` when the netlist generated from the drawing differs from
  `run_netlist` (research R4); `Ground` for ground nets and components
- [X] T033 [US4] In `src/ui/canvas/probe.rs` and the status line, show a message for a few seconds
  and as a note beside the click, and clear it on the next click elsewhere. `NothingThere` shows
  no message

**Checkpoint**: Stories 1 to 4 pass together.

---

## Phase 7: User Story 5 - Find the trace of a probe and the probe of a trace (Priority: P3)

**Goal**: markers and traces point at each other.

**Independent test**: probe three nets, select the second trace: one net is highlighted; select
another marker: one trace is emphasized.

### Tests for User Story 5

- [X] T034 [P] [US5] In `tests/probe_tool.rs`: the four acceptance scenarios of User Story 5,
  including no highlight for a script signal and the neutral marker for a hidden trace
- [ ] T035 [P] [US5] (NOT DONE: the thicker stroke and the marker colors are checked by T034, not by pixels) In `tests/plot_render.rs` (or the render test file the plot already uses),
  a pixel check that the emphasized trace is thicker than the others and that markers are
  readable on the dark and the light themes (SC-007)

### Implementation for User Story 5

- [X] T036 [US5] In `src/ui/plot_pane/view.rs` and `draw.rs`, add `emphasized: Option<String>`
  and draw that trace with a thicker stroke. Set it from selecting a trace in the plot and from
  the probe under the pointer or selected on the canvas
- [X] T037 [US5] In `src/ui/canvas/probe.rs`, highlight the net or element of the probe whose
  trace is selected in the plot, and nothing for a trace that is not probed; make a marker
  selectable and clickable to remove its probe

**Checkpoint**: Stories 1 to 5 pass together.

---

## Phase 8: User Story 6 - Probes last for the session only (Priority: P3)

**Goal**: probes never reach the file, the history or the dirty flag.

**Independent test**: save with and without probes and compare bytes; close and reopen.

### Tests for User Story 6

- [X] T038 [P] [US6] In `tests/probe_tool.rs`: saving with probes gives a file identical to one
  saved without them; opening has no probes; a new simulation keeps them and refreshes the
  traces; deleting a probed net or element removes the probe; undo and redo neither add nor
  remove probes and adding a probe does not mark the circuit as changed; cut, copy and paste do
  not carry probes
- [X] T039 [P] [US6] (covered by the byte-for-byte save test of T038, which is the same check) In `crates/rigelspice-core/tests/file_roundtrip.rs`, a test that the writer
  has no input for probes: the saved text of a schematic does not depend on a `ProbeSet`

### Implementation for User Story 6

- [X] T040 [US6] In `src/app.rs`, make sure the probe set is outside the history and the dirty
  flag, prune it after each edit with `ProbeSet::refresh`, and clear it on open, new and close.
  Most of this follows from where the set lives; add what is missing so that T038 passes

---

## Phase 9: Polish and cross-cutting

- [X] T041 [P] In `tests/probe_perf.rs` (new, `#[ignore]` in debug with the reason, as the other
  performance tests), measure the 95th percentile frame time at most 16.7 ms while adding and
  removing probes and moving the pointer over 20 probes with 40 displayed signals
  (Principle X, SC-006). Fix what fails
- [X] T042 [P] Write `docs/manual/probe.md`: the tool and its shortcut, single, differential and
  `Shift`+click probes, current probes and the `.save` hint, every message of the contract, the
  **Probed** group, and that probes are not saved. Update `docs/manual/plot-pane.md` (the
  **Probed** group and the sentences that say to add a label to see an unlabeled node),
  `editing.md`, `components.md`, `shortcuts.md` (`P`, `Shift`+click), `troubleshooting.md` and
  `README.md` of the manual (Principle VIII)
- [X] T043 In `tests/manual_screenshots.rs`, add scenes for a single probe, a differential probe
  in its first-click state, a finished differential probe, a current probe and a message; save
  the images under `docs/manual/images/` with a text alternative in `probe.md` each
- [X] T044 [P] Update the "Features" and "Limits" lists of `README.md`: the Probe tool, and the
  plot's unlabeled nodes now reachable by probing
- [X] T045 [P] Review the icon and the thumbnail against the feature (Principle IX); the plan
  records that no change is needed. Confirm and note it in the commit message
- [X] T046 Run the gates in a memory-capped scope: `cargo fmt --all --check`,
  `cargo clippy --all-targets --all-features -- -D warnings`, `cargo test --all-features`,
  `cargo test --release --workspace --all-features -- --include-ignored`. Fix every failure
- [ ] T047 (NOT DONE by hand: every step is covered by tests/probe_tool.rs except steps 9 and 10, a label added then rerun, and the theme switch) Walk through [quickstart.md](quickstart.md) by hand (steps 1 to 10) and fix what does
  not match the spec

---

## Dependencies and order

- Phase 1 and Phase 2 first. Within Phase 2, T003, T004 and T006 are independent; T005 and T007
  need T004.
- **US1** needs Phase 2 and is the MVP. **US2** needs US1's click path (T014, T015) and marker
  file (T016). **US3** needs US1 and adds to `probe.rs`, `math.rs` and the canvas. **US4** needs
  the click path of US1 and the current path of US2. **US5** needs US1 and US3 markers. **US6**
  can be done after US1 but is checked last because it covers everything.
- Within each story: tests, then core, then plot, then canvas, then app wiring.

## Parallel examples

- Phase 2: T003, T004 and T006 together.
- US1: T008, T009 and T010 (tests) together; T016 (marker drawing) in parallel with T011 to T015.
- US2: T017, T018 and T019 together; T022 in parallel with T020 and T021.
- Polish: T041, T042, T044 and T045 together.

## Implementation strategy

1. Phase 1 and Phase 2, then **US1** alone: stop and check it against the quickstart steps 1, 2
   and 8. This is the MVP.
2. Add **US2**, then **US3**: current and differential probes.
3. Add **US4** (messages) before the feature is shown to anyone: a silent click is a defect.
4. Add **US5** and **US6**, then the polish phase with the manual, the performance test and the
   gates.
