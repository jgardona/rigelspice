---

description: "Task list for the ngspice Circuit Editor"
---

# Tasks: ngspice Circuit Editor

**Input**: Design documents from `specs/001-ngspice-circuit-editor/`

**Prerequisites**: [plan.md](plan.md), [spec.md](spec.md), [research.md](research.md), [data-model.md](data-model.md), [contracts/](contracts/), [quickstart.md](quickstart.md)

**Tests**: REQUIRED. Constitution principle V says every behavior change must include automated tests
in the same change. Unit tests go in `#[cfg(test)]` modules beside the code. Integration tests go in
`tests/` (app) and `crates/rigelspice-core/tests/` (core). Tests that need a real ngspice go in
`crates/rigelspice-core/tests/ngspice_e2e.rs` behind the `ngspice-tests` feature. Every numeric
assertion states its tolerance and the source of its expected value.

**Organization**: tasks are grouped by user story so that each story can be implemented and tested
on its own.

## Format: `[ID] [P?] [Story] Description`

- **[P]**: can run in parallel (different files, no dependency on an unfinished task)
- **[Story]**: the user story the task belongs to (US1–US6 from spec.md)

## Path Conventions

- App crate (egui, thin binary): `src/`, with integration tests in `tests/`
- Core crate (no GUI): `crates/rigelspice-core/src/`, with integration tests and fixtures in
  `crates/rigelspice-core/tests/`

## Rules that apply to every task

- Run `cargo fmt --all --check`, `cargo clippy --all-targets --all-features -- -D warnings` and
  `cargo test --all-features` before each commit, and bump `[workspace.package] version` in
  `Cargo.toml` (and `Cargo.lock`) with each commit, as constitution VII requires.
- Every public item has `///` docs, with `# Errors` and `# Panics` sections where they apply.
- Core code never calls `unwrap`, `expect` or `panic!` on conditions that input can trigger; it
  uses `thiserror` error enums instead.
- `rigelspice-core` MUST NOT depend on `eframe`, `egui`, `egui_plot` or `rfd`.

---

## Phase 1: Setup (Shared Infrastructure)

**Purpose**: create the workspace, the crates and the fixtures.

- [X] T001 Convert `Cargo.toml` into a workspace plus root package:
  - `[workspace] members = ["crates/rigelspice-core"]`
  - `[workspace.package]` with `version = "0.1.0"`, `edition = "2024"`,
    `license = "GPL-3.0-or-later"` and `rust-version = "1.95"`
  - root package `rigelspice` inheriting those fields with `*.workspace = true`
  - dependencies: `rigelspice-core = { path = "crates/rigelspice-core" }`,
    `eframe = { version = "0.37", features = ["persistence"] }`, `egui_plot = "0.38"`, `rfd = "0.18"`,
    `serde = { version = "1.0.229", features = ["derive"] }`
  - `[dev-dependencies] egui_kittest = "0.37"`
  - `[workspace.lints.rust] missing_docs = "warn"` and `[workspace.lints.clippy] all = "warn"`, with
    `[lints] workspace = true` in both crates
- [X] T002 Create `crates/rigelspice-core/Cargo.toml`:
  - package `rigelspice-core` inheriting the workspace fields
  - dependencies `serde = { version = "1.0.229", features = ["derive"] }`, `serde_json = "1"` and
    `thiserror = "2"`
  - `[features] ngspice-tests = []`
  - `crates/rigelspice-core/src/lib.rs` with crate docs and empty module declarations for `units`,
    `geometry`, `schematic`, `history`, `connectivity`, `check`, `netlist`, `document`, `sim` and
    `measure`, laid out as in plan.md
- [X] T003 Create the app crate skeleton:
  - `src/lib.rs` declaring the modules `app`, `settings`, `platform` and `ui` with the sub-modules
    from plan.md (empty files with module docs)
  - replace `src/main.rs` with a stub that calls `rigelspice::run()`
  - verify that `cargo build` succeeds
- [X] T004 [P] Generate raw-file fixtures with ngspice-47 under
  `crates/rigelspice-core/tests/data/raw/`:
  - `tran_binary.raw` from `rc_tran.cir` (an RC with `.tran 10u 5m uic`)
  - `ac_complex.raw` from `rc_ac.cir` (`.ac dec 10 1 1meg`)
  - `dc_ascii.raw` from `r_dc.cir` (`.dc V1 0 5 1`), generated with `SPICE_ASCIIRAWFILE=1`
  - `two_plots.raw` from `rc_tran_ac.cir` (both analyses)

  Commit the `.cir` sources next to them, plus a `README.md` that records the exact
  `ngspice -b -r` commands and the ngspice version.
- [X] T005 [P] Create the import fixtures under `crates/rigelspice-core/tests/data/import/`:
  - `rc_with_diode.cir`: R, C and a DC V, plus `D1` with a `.model` and `.tran`
  - `switches.cir`: an `S` with `.model … SW(...)`, a `W` with `.model … CSW(...)` driven by a
    `SIN` source, and `.tran`
  - `continuations.cir`: `+` continuation lines, `;` and ` $ ` inline comments, mixed case, node
    `GND`
  - `pulse_and_subckt.cir`: a `V … PULSE(...)`, an `X` instance with `.subckt`, and a `.control`
    block
  - `shared_model.cir`: two `S` elements sharing one model, plus a non-switch use of the same model
    name

**Checkpoint**: the workspace builds, and all fixtures are committed.

---

## Phase 2: Foundational (Blocking Prerequisites)

**Purpose**: the core model, connectivity, the simulator port and the app shell that every story
needs.

**⚠️ CRITICAL**: no user-story work can begin until this phase is complete.

- [X] T006 [P] Implement `Value` in `crates/rigelspice-core/src/units.rs`:
  - a newtype around the text exactly as typed
  - `numeric() -> Option<f64>`: parses an optional sign, decimal or exponent, and a case-insensitive
    suffix `f p n u m k meg g t mil`, ignoring trailing letters (`1kOhm` = 1000); returns `None` for
    brace expressions
  - `is_brace_expression()`
  - `format_engineering(value, unit) -> String` for readouts

  Unit tests cover every suffix, case-insensitivity, `meg` versus `m`, trailing letters, exponents
  and braces.
- [X] T007 [P] Implement `GridPoint { x: i32, y: i32 }`, `Rotation` (`R0`, `R90`, `R180`, `R270`),
  `Orientation { rotation, mirrored }` and `Segment` in `crates/rigelspice-core/src/geometry.rs`.
  - `Segment::new(a, b) -> Result<Segment, GeometryError>` enforces "horizontal or vertical
    (`a.x == b.x || a.y == b.y`) and non-zero length".
  - Add `Orientation::apply(local_offset) -> offset`, `Segment::contains_interior(point)` and
    `Segment::intersects`.
  - Unit tests cover every rotation and mirror combination and reject diagonal or zero-length
    segments.
- [X] T008 [P] Implement `Designator` and `NodeName` in
  `crates/rigelspice-core/src/schematic/designator.rs`.
  - `Designator`: the first character is its kind's element letter (`R`, `C`, `L`, `V`, `S`, `W`),
    and the rest is `[A-Za-z0-9_]+`.
  - `NodeName`: non-empty, with no whitespace, `(`, `)`, `=` or `,`, and not `0` or `gnd`
    (case-insensitive).
  - `next_free(prefix, existing) -> Designator` returns the lowest unused number.
  - `eq_ignore_case` is used for uniqueness.
  - Unit tests cover validation and numbering gaps.
- [X] T009 [P] Implement `ComponentKind` in `crates/rigelspice-core/src/schematic/component.rs`.
  - Kinds: `Resistor`, `Capacitor`, `Inductor`, `DcVoltageSource`, `AcVoltageSource`,
    `VoltageSwitch`, `CurrentSwitch`, `Ground`.
  - `ComponentParams`, with one variant per kind and the defaults exactly as in data-model.md:
    - `Resistor`: `r` `1k`; `tc1` and `tc2` empty
    - `Capacitor`: `c` `1u`; `ic` empty
    - `Inductor`: `l` `1m`; `ic` empty
    - `DcVoltageSource`: `dc` `1`
    - `AcVoltageSource`: `dc` `0`, `ac_mag` `1`, `ac_phase` `0`, `sin_offset` `0`,
      `sin_ampl` `1`, `sin_freq` `1k`, `sin_delay` `0`, `sin_damping` `0`, `sin_phase` `0`
    - `VoltageSwitch`: `ron` `1`, `roff` `1meg`, `vt` `0.5`, `vh` `0`, `initial` `Off`
    - `CurrentSwitch`: `ron` `1`, `roff` `1meg`, `it` `1m`, `ih` `0`, `initial` `Off`, and
      `control: Designator`, which has no default and is required
  - `SwitchState` (`On`, `Off`).
  - A parameter metadata API listing key, label, description and required flag for each field.
  - Terminal local offsets in netlist order: `p n` for two-terminal parts, `p n cp cn` for the
    voltage switch, and `g` for ground.
  - Unit tests cover the defaults and the terminal counts.
- [X] T010 Implement the schematic container in `crates/rigelspice-core/src/schematic/mod.rs`
  (depends on T007–T009):
  - `Schematic { title, components, wires, junctions, labels, text_blocks }`
  - `Component { id, kind, designator: Option<Designator>, position, orientation, params }`
  - `Wire { id, segments }`, `NodeLabel { anchor, name }`
  - `TextBlock { id, position, text, origin: TextOrigin }`, where `TextOrigin` is `User` or
    `Imported`
  - the id newtypes `ComponentId`, `WireId` and `TextBlockId`
  - `Component::terminal_points()`, which returns world grid points

  All types derive `Clone`, `PartialEq` and `Debug`.
- [X] T011 Implement the basic editing operations in `crates/rigelspice-core/src/schematic/edit.rs`:
  - `place_component(kind, at, orientation)`, which assigns an automatic designator with the
    lowest unused number and default parameters (FR-009)
  - `add_wire(points)`, which builds orthogonal segments
  - `add_junction`, `add_label`, `add_text_block(at, text, origin)`
  - `remove(item)`

  Unit tests cover designator assignment (R1, R2, reusing a freed R1) and wire validation.
- [X] T012 [P] Implement `History` in `crates/rigelspice-core/src/history.rs`:
  - a snapshot undo and redo stack of `Schematic`, capped at 200 entries
  - `commit(snapshot)` clears the redo stack
  - `undo() -> Option<Schematic>`, `redo()`, `can_undo()`, `can_redo()`

  Unit tests cover the cap, clearing redo, and undoing and redoing in order.
- [X] T013 Implement `Connectivity::build(&Schematic, reserved_names: &HashSet<String>) ->
  Result<Connectivity, ConnectivityError>` in `crates/rigelspice-core/src/connectivity.rs`
  (research R7). It uses union-find over terminal points, segment endpoints, junctions and label
  anchors.
  - A wire endpoint on another segment's interior connects (T-junction).
  - Interior crossings do not connect unless a junction is placed there (FR-018).
  - Ground forces the net to `0`.
  - A label names its net, and two different labels on one net give `ConflictingLabels`.
  - Unlabeled nets are named `n001…`, ordered by the smallest (y, x) point, skipping
    `reserved_names`.
  - Each unconnected terminal gets its own net.

  Unit tests cover each of these rules.
- [X] T014 [P] Implement the simulator port in `crates/rigelspice-core/src/sim/mod.rs` and the
  result types in `crates/rigelspice-core/src/sim/results.rs`, exactly as in
  [contracts/simulator.md](contracts/simulator.md) and data-model.md:
  - `Simulator`, `RunHandle`, `RunRequest { netlist, working_dir_hint, ngspice_path }`
  - `RunStatus` (`Running`, `Succeeded(RunOutput)`, `Failed(RunOutput, SimError)`,
    `Stopped(RunOutput)`)
  - `RunOutput { log, results, duration }`, `LogLine { stream, text }`
  - `SimError` (`NotFound { searched }`, `Spawn`, `Exit { code }`, `ReportedErrors { lines }`,
    `RawFile`, `Io`)
  - `ResultSet`, `PlotData`, `AnalysisKind`, `Vector`, `Quantity`, `VectorData`, and an in-house
    `Complex64 { re, im }` with `abs()` and `arg()`
- [X] T015 [P] Implement `Document { schematic, path: Option<PathBuf>, dirty: bool, history }` in
  `crates/rigelspice-core/src/document/mod.rs` (state only, with no parsing and no filesystem
  access).
  - `apply(edit_fn)` commits a history snapshot and sets `dirty`.
  - `undo()` and `redo()` update `dirty`.
  - `mark_saved(path)` sets `path` and clears `dirty`.
  - The format and file I/O are added in US3 (T054), in the sibling modules `format` and `io`.
  - Unit tests cover the dirty flag transitions.
- [X] T016 [P] Implement `Settings { ngspice_path: Option<PathBuf>, dock_side: DockSide,
  plot_size: f32, plot_visible: bool }` in `src/settings.rs`.
  - `DockSide` is `Top` (the default), `Bottom`, `Left` or `Right`.
  - It is serde-serializable, with `load(storage: Option<&dyn eframe::Storage>)` and
    `save(&mut dyn eframe::Storage)` under key `rigelspice.settings`.
  - Unit tests cover the defaults, a serde round-trip, and persistence across a restart: `save` into
    an in-memory `eframe::Storage` test implementation, then `load` from it, restores
    `ngspice_path`, `dock_side`, `plot_size` and `plot_visible` (FR-034a, FR-041).
- [X] T017 [P] Define the `FileDialogs` trait in `src/platform/file_dialogs.rs`, with
  `pick_open() -> Option<PathBuf>` and `pick_save(suggested: &str) -> Option<PathBuf>`, using a
  `*.cir` filter, and `pick_executable() -> Option<PathBuf>`, with no filter. `RfdDialogs` implements it with `rfd::FileDialog`.
- [X] T018 [P] Create shared test support in `tests/common/mod.rs`:
  - `FakeSimulator`, whose scripted `RunStatus` sequence honors the contract in
    [contracts/simulator.md](contracts/simulator.md)
  - `FakeDialogs`, which returns queued paths
  - a `harness()` helper that builds `RigelApp` inside an `egui_kittest::Harness`
- [X] T019 Implement the `RigelApp` shell in `src/app.rs`.
  - `RigelApp::new(cc, simulator: Box<dyn Simulator>, dialogs: Box<dyn FileDialogs>)` loads
    `Settings`, and `eframe::App::save` persists them.
  - The frame layout is: a top menu bar (empty menus for now), the right `SidePanel` for the
    component bar, a bottom status bar and a `CentralPanel` for the canvas.
  - The window title is `RigelSpice — <name>[*]` (FR-006).
  - `pub fn run() -> eframe::Result` in `src/lib.rs` wires `NgspiceSimulator` and `RfdDialogs`.
    `src/main.rs` only calls it.
- [X] T020 Implement the canvas view in `src/ui/canvas/mod.rs`: a grid-to-screen transform with
  pan (middle-drag or Space+drag) and zoom (the scroll wheel, around the pointer), and grid drawing.
  Add `screen_to_grid_snapped(pos) -> GridPoint`, which rounds to the nearest grid point. Every
  placement and wire click goes through it (FR-017). Unit-test the transform round-trip and the
  snapping, including points exactly halfway between grid lines and negative coordinates.
- [X] T021 Implement symbol drawing in `src/ui/canvas/symbols.rs` for all 8 component kinds, node
  labels, junction dots, wires and text-block frames, applying `Orientation`. Each component shows
  its designator and main value (FR-011).

**Checkpoint**: the app launches with an empty canvas, a menu bar, the component bar area and a
status bar, and the core model and connectivity are unit tested.

---

## Phase 3: User Story 1 – Draw a circuit and simulate it (Priority: P1) 🎯 MVP

**Goal**: place components, wire them and run ngspice, then see success or failure with ngspice's
messages.

**Independent Test**: draw an RC circuit (DC V, R, C, ground, and a text block with
`.tran 10u 5m uic`), press F5, and check that the run succeeds and that Show Netlist lists every
component with the right nodes and values (quickstart scenario 1).

### Tests for User Story 1

- [X] T022 [P] [US1] Write golden-text unit tests in the `#[cfg(test)]` module of
  `crates/rigelspice-core/src/netlist/writer.rs`. Cover one schematic per component kind, matching
  the lines in [contracts/netlist-generation.md](contracts/netlist-generation.md) exactly:
  - switch `.model sw_S<n>` / `csw_W<n>` lines
  - omitted empty optional values
  - ground mapped to `0`
  - labeled nets
  - title first and `.end` last
- [X] T023 [P] [US1] Write unit tests in `crates/rigelspice-core/src/check.rs` for `NoGround`,
  `UnconnectedTerminal { designator, terminal }`, `NoAnalysis` and
  `MissingSwitchControl { switch, control }`.
- [X] T024 [P] [US1] Write raw reader integration tests in `crates/rigelspice-core/tests/rawfile.rs`
  against the T004 fixtures:
  - `tran_binary.raw`: 4 variables (`time`, `v(in)`, `v(out)`, `i(v1)`), point count from the
    header, and `v(out)` rising monotonically
  - `ac_complex.raw`: complex data and frequency as the scale
  - `dc_ascii.raw`: ASCII parsing
  - `two_plots.raw`: two plots in file order
  - truncated input: `RawError::Truncated`
  - an unknown flag: `RawError::UnsupportedFlag`
- [X] T025 [P] [US1] Write end-to-end tests in `crates/rigelspice-core/tests/ngspice_e2e.rs`,
  starting with `#![cfg(feature = "ngspice-tests")]`, using `NgspiceSimulator`:
  - The RC transient succeeds. `v(out)` at t = 1 ms is 1 − e⁻¹ ≈ 0.632 V ± 0.5 %, the analytical
    RC step response with R = 1k and C = 1u.
  - The unknown-subcircuit netlist ends `Failed` with `ReportedErrors`, and the log contains the
    `Error:` line.
  - `.tran 1n 10` is cancelled after 200 ms and ends `Stopped`, with no ngspice child left over:
    check that the child pid no longer exists.
  - `RunRequest.ngspice_path = Some("/nonexistent/ngspice")` gives `SimError::NotFound`, and a
    following request with `ngspice_path = None` on the same `NgspiceSimulator` succeeds.
  - A netlist with `.control tran 10u 5m uic .endc` still yields results through the injected
    `write`.
  - A run whose `working_dir_hint` contains spaces and non-ASCII characters (for example
    `<tmp>/ação dir/`), with a `.include` of a file in that folder, succeeds (spec edge case).
- [X] T026 [US1] Write per-kind equivalence end-to-end tests (SC-002) in
  `crates/rigelspice-core/tests/ngspice_e2e.rs`, behind `ngspice-tests`.
  - For each kind (resistor with `tc1`, capacitor with `ic`, inductor with `ic`, DC source, AC
    source in both `.ac` and `.tran`, voltage switch, current switch), build a small schematic in
    code, run `generate`, and run the result through `NgspiceSimulator`.
  - Run the matching hand-written netlist in `crates/rigelspice-core/tests/data/netlists/equiv/<kind>.cir`
    (create these fixtures in this task) through the same simulator.
  - This task edits the same file as T025, so it runs after T025, not in parallel with it.
  - Assert that every common vector matches point by point within 0.1 % of that vector's peak
    absolute value. Record in each test that the expected values come from ngspice-47 run on the
    hand-written netlist.
- [X] T027 [P] [US1] Write a UI integration test in `tests/simulate.rs` using `common::harness()`
  and `FakeSimulator`:
  - Placing a resistor from the component bar creates `R1` at the click point.
  - Drawing a wire between two terminals puts them on one net.
  - F5 with a scripted `Succeeded` status shows "Simulation succeeded" in the status bar.
  - A scripted `Failed` status opens the output log dialog.
  - F5 during a run is refused.
  - Shift+F5 calls `cancel()`.
  - Two different node labels on one net make Run show an error dialog that names both labels, and
    the simulator is not started.

### Implementation for User Story 1

- [X] T028 [US1] Implement `generate(&Schematic) -> Result<Netlist, GenerateError>` in
  `crates/rigelspice-core/src/netlist/writer.rs` and `netlist/mod.rs`, per
  [contracts/netlist-generation.md](contracts/netlist-generation.md):
  - element lines in R, C, L, V, S, W order, sorted by number
  - switch model lines
  - text blocks (simple position order for now; the final ordering is T067)
  - `.end`
  - errors `ConflictingLabels` and `InvalidValue { designator, param }`
  - values written exactly as typed (FR-014)

  Makes T022 pass.
- [X] T029 [US1] Implement `check(&Schematic, &Connectivity) -> Vec<CheckWarning>` in
  `crates/rigelspice-core/src/check.rs`. Analysis detection is a case-insensitive line start of
  `.tran`, `.ac`, `.dc`, `.op`, `.noise`, `.tf`, `.sens`, `.pz` or `.disto`, or a
  `tran`/`ac`/`dc`/`op`/`run` command inside `.control`. Makes T023 pass.
- [X] T030 [US1] Implement `read_raw(bytes) -> Result<ResultSet, RawError>` in
  `crates/rigelspice-core/src/sim/rawfile.rs`, per the raw-file section of
  [contracts/simulator.md](contracts/simulator.md):
  - binary (little-endian `f64`, point-major) and ASCII data
  - real and complex values, with `padded` accepted
  - multiple plots
  - `AnalysisKind` inferred from the plot name, `Quantity` from the variable type

  Makes T024 pass.
- [X] T031 [US1] Implement `NgspiceSimulator` (stateless; no stored path) in
  `crates/rigelspice-core/src/sim/ngspice.rs`, per [contracts/simulator.md](contracts/simulator.md)
  steps 1–6:
  - Locate ngspice via `RunRequest.ngspice_path`, or `PATH` when it is `None`.
  - Create a unique temporary run directory and write `circuit.cir`.
  - Inject `write <run>/result.raw` before the last `.endc` when a `.control` block exists.
  - Set the working directory to the hint.
  - Spawn `ngspice -b -r <run>/result.raw <run>/circuit.cir` with stdin null and piped
    stdout/stderr drained by reader threads.
  - Run a supervisor thread that polls `try_wait` every 20 ms and checks an `AtomicBool` cancel
    flag.
  - Classify the result: Succeeded only when the exit code is 0, there are no `^\s*Error` lines
    and the raw file parses.
  - Remove the run directory, and cancel the run on `Drop`.
  - Record `RunOutput.post_exit`, the time from the child's exit to the terminal status (SC-005).

  Unit-test the control-injection and classification helpers. Makes T025 pass.
- [X] T032 [P] [US1] Implement the component bar in `src/ui/component_bar.rs`. It lists the
  resistor, capacitor, inductor, DC voltage source, AC voltage source, voltage-controlled switch,
  current-controlled switch, ground and text block (FR-007). Each item supports drag-and-drop onto
  the canvas, or select-then-click (FR-008).
- [X] T033 [US1] Implement the canvas tools in `src/ui/canvas/interaction.rs`:
  - **Place tool**: Esc cancels; R rotates and M mirrors while holding a component; placing calls
    `edit::place_component` through `Document::apply`.
  - **Wire tool**: W key, or a drag starting on a terminal. The path is orthogonal with a corner
    per click; double-click or Esc ends it; ending on a wire's interior adds a junction
    (T-junction).
  - **Label tool**: L, with a name prompt that validates `NodeName`.
  - **Selection**: single click.
- [X] T034 [US1] Implement text-block placement and in-canvas multi-line editing in
  `src/ui/canvas/text_block.rs`. Placing creates a `TextOrigin::User` block, and double-click
  focuses it. Edits commit one history snapshot when focus is lost.
- [X] T035 [US1] Implement the Simulation menu in `src/ui/menu.rs`: Run (F5), Stop (Shift+F5), Show
  Netlist (Ctrl+L), Show Output Log, and Settings… (FR-005, FR-041), per
  [contracts/ui.md](contracts/ui.md).
- [X] T036 [US1] Implement run orchestration in `src/app.rs`:
  - On Run, build `Connectivity` and run `check`. If there are warnings, show the pre-run warnings
    dialog (Run anyway / Cancel, FR-030).
  - Call `generate`, then `simulator.start` with `working_dir_hint` set to the document folder.
  - If `generate` (or `Connectivity::build`) returns `ConflictingLabels`, show an error dialog that
    names the conflicting labels and the grid position of the net, and do not start the
    simulator.
  - Refuse a second Run while one is running.
  - Each frame, `poll()` and `ctx.request_repaint()` while running.
  - The status bar shows Running, Succeeded, Failed or Stopped.
  - On `Failed`, open the output log (FR-029).
  - Fill `RunRequest.ngspice_path` from the current `Settings` at every Run.
  - On `SimError::NotFound`, show a message naming the searched paths and the Simulation → Settings…
    setting.
- [X] T037 [P] [US1] Implement these dialogs in `src/ui/dialogs.rs`:
  - pre-run warnings
  - output log: read-only and scrollable, with stderr and `Error` lines highlighted
  - netlist view: monospace and read-only, with a copy button
  - Simulation settings, per [contracts/ui.md](contracts/ui.md): an ngspice path field, *Browse…*
    (`FileDialogs::pick_executable`), *Use PATH*, and a resolved path or "not found" indicator.
    OK saves to `Settings`. Add a UI test in `tests/simulate.rs`: after changing the path in the
    dialog, the next `FakeSimulator` request carries the new `ngspice_path` (FR-041).

  Makes T027 pass.

**Checkpoint**: US1 works on its own. Quickstart scenarios 1, 8, 9 and 10 pass.

---

## Phase 4: User Story 2 – Edit component parameters (Priority: P1)

**Goal**: a popup to view and edit each component's designator and ngspice parameters.

**Independent Test**: place one of each kind, change every parameter in the popup, and check that
Show Netlist reflects each change (spec US2).

### Tests for User Story 2

- [X] T038 [P] [US2] Write unit tests for parameter validation in
  `crates/rigelspice-core/src/schematic/validate.rs`:
  - A required value that is empty is rejected.
  - `10k`, `4.7u`, `1meg`, `{rload}`, `{2*rload}` and a bare identifier are accepted.
  - An unbalanced brace is rejected.
  - A duplicate designator (compared case-insensitively) is rejected.
  - A designator with the wrong prefix letter is rejected.
  - A `CurrentSwitch` without a `control` value is rejected.
- [X] T039 [P] [US2] Write a UI integration test in `tests/param_dialog.rs`:
  - Double-clicking R1 opens a popup titled `R1 — Resistor` that lists `r`, `tc1` and `tc2` with
    descriptions.
  - OK applies the change, and Undo restores it.
  - Cancel discards changes.
  - With a duplicate designator, OK stays disabled and a message is shown.
  - The current-switch popup lists the V designators in the control combo box.

### Implementation for User Story 2

- [X] T040 [US2] Implement `validate_params(kind, &ComponentParams) -> Vec<FieldError>` and
  `validate_designator(&Schematic, ComponentId, &str) -> Result<Designator, FieldError>` in
  `crates/rigelspice-core/src/schematic/validate.rs` (FR-014, FR-015). Makes T038 pass.
- [X] T041 [US2] Add `edit::set_component(id, designator, params)` in
  `crates/rigelspice-core/src/schematic/edit.rs`, applied through `Document::apply` so that it can
  be undone. Add unit tests.
- [X] T042 [US2] Implement the parameter popup in `src/ui/param_dialog.rs`, per
  [contracts/ui.md](contracts/ui.md):
  - a modal window titled `<Designator> — <Kind>`
  - a designator field
  - one row per parameter with a label, a value field and a description tooltip
  - an initial-state combo box for switches
  - for the current switch, a control-source combo box with V designators plus free text
  - invalid fields outlined in red with the message underneath; OK disabled while any field is
    invalid; Cancel discards
- [X] T043 [US2] Open the popup on double-click of a component in `src/ui/canvas/interaction.rs`
  (FR-012). Makes T039 pass.

**Checkpoint**: US1 and US2 both work. Quickstart scenario 2 passes, using the text block from US1.

---

## Phase 5: User Story 3 – Save, open and start new netlists (Priority: P2)

**Goal**: File → New, Open, Save, Save As and Exit, using the netlist-with-annotations format, plus
import of hand-written netlists.

**Independent Test**: draw a circuit, Save As, choose New, then Open the file, and check that the
schematic is identical. Open `import/rc_with_diode.cir` and check the placed symbols and the import
report (quickstart scenarios 5 and 6).

**Depends on**: US1's netlist writer (T028), for the element lines in saved files.

### Tests for User Story 3

- [X] T044 [P] [US3] Write unit tests in `crates/rigelspice-core/src/netlist/reader.rs`:
  - the title line is always line 1
  - `*` comments, with `*@rigel ` annotations recognized
  - `+` continuation lines
  - inline `;` and ` $ ` comments stripped from element lines but not from directives
  - case-insensitivity
  - `.end` stops reading
  - `.control … .endc` kept as one block
  - both `\n` and `\r\n` line endings
- [X] T045 [P] [US3] Write unit tests in `crates/rigelspice-core/src/netlist/elements.rs`, one per
  row of the mapping table in [contracts/netlist-import.md](contracts/netlist-import.md):
  - a DC-only V maps to a DC source
  - a V with `AC` and/or `SIN(...)` maps to an AC source, with defaults for missing fields
  - a V with `PULSE`, `PWL`, `EXP`, `SFFM` or `AM` is not mapped
  - S and W map to switches when their model is present
  - unparseable lines are not mapped
- [X] T046 [P] [US3] Write integration tests in `crates/rigelspice-core/tests/import.rs` using the
  T005 fixtures:
  - `rc_with_diode.cir`: 3 elements placed and 3 lines kept as text (`D1`, its `.model` and `.tran`); node labels match the original
    node names; `0` and `GND` become ground
  - `switches.cir`: both switches placed, with their parameters taken from the models and the model
    lines consumed
  - `pulse_and_subckt.cir`: the PULSE V, the `X` line, `.subckt` and `.control` are kept verbatim
  - `shared_model.cir`: every involved line is kept verbatim
  - the layout is deterministic (importing twice gives equal schematics) and nothing overlaps
- [X] T047 [P] [US3] Write file-format integration tests in
  `crates/rigelspice-core/tests/file_roundtrip.rs`, per
  [contracts/file-format.md](contracts/file-format.md):
  - `load(save(s)) == s` for a schematic with every kind, wires, junctions, labels and two text
    blocks (SC-003)
  - a hand-edited element value (`R1 … 2k`) loads as `2k`
  - an element line without a `c` annotation is auto-placed
  - a `c` annotation without an element line is dropped with a warning
  - a header `version` of 99 is rejected with an error that names the version
  - a malformed JSON annotation produces a warning naming the line number, and loading continues
  - unknown annotation keys are ignored
  - saving to a read-only directory fails, leaves the original file untouched, and keeps
    `dirty = true`
  - save and load work for a path with spaces and non-ASCII characters (for example
    `<tmp>/ação dir/circuito teste.cir`)
- [X] T048 [P] [US3] Add end-to-end tests to `crates/rigelspice-core/tests/ngspice_e2e.rs`:
  - SC-004: a file saved by RigelSpice runs with `ngspice -b` and exit code 0.
  - SC-010: each importable fixture, after `import` and `generate`, gives the same `v(*)` vectors
    as running the original file. Use a tolerance of 0.1 % of the peak value. The source of the
    expected values is ngspice-47 run on the original fixture.
- [X] T049 [P] [US3] Write UI integration tests in `tests/menus.rs` using `FakeDialogs`:
  - Save on a new document asks for a path (it behaves as Save As).
  - Save on a saved document writes without asking.
  - Save As changes the window title.
  - New, Open and Exit with unsaved changes show Save / Discard / Cancel, and Cancel keeps the
    document.
  - Opening an invalid file shows an error and leaves the current document unchanged.
  - Opening a foreign netlist shows the import report.

### Implementation for User Story 3

- [X] T050 [US3] Implement the logical line reader in
  `crates/rigelspice-core/src/netlist/reader.rs`. It yields `Line::Title`, `Line::Annotation(json)`,
  `Line::Comment`, `Line::Element { text, line_no }`, `Line::Directive`, `Line::ControlBlock` and
  `Line::End`. Makes T044 pass.
- [X] T051 [US3] Implement the element-line parsers in
  `crates/rigelspice-core/src/netlist/elements.rs`:
  - R, C, L and V (DC versus AC/SIN, with other transient functions unsupported)
  - S and W, which take their parameters from a `.model … SW(...)` or `CSW(...)` map
  - nodes `0` and `gnd` (case-insensitive) mapped to ground

  Parsers return `Option<ParsedElement>`; unparseable lines go to verbatim. Makes T045 pass.
- [X] T052 [US3] Implement deterministic auto-placement in
  `crates/rigelspice-core/src/netlist/layout.rs` (research R6):
  - a grid in netlist order with a pitch of 8 × 6 grid units, wrapping after ⌈√n⌉ columns
  - a stub wire per terminal ending in a `NodeLabel` named after the original node, or a ground
    symbol for `0` and `gnd`
  - the imported text block placed below the grid
- [X] T053 [US3] Implement `import(text) -> Result<(Schematic, ImportReport), ImportError>` in
  `crates/rigelspice-core/src/netlist/import.rs`, per
  [contracts/netlist-import.md](contracts/netlist-import.md):
  - Switch models are consumed only when every user of the model maps cleanly.
  - Everything else goes into one `TextOrigin::Imported` text block.
  - `ImportReport { placed_elements, verbatim_lines, notes }`.
  - Errors are `ImportError::Empty` and `ImportError::Io`.

  Makes T046 pass.
- [X] T054 [US3] Implement the document format and file I/O as two modules, per
  [contracts/file-format.md](contracts/file-format.md), keeping `document/mod.rs` (T015) for state
  only (constitution IV, SRP and DIP).
  - **`crates/rigelspice-core/src/document/format.rs`** is pure: no filesystem access and no
    `std::fs`.
    - `to_text(&Schematic) -> String` writes in the order given by rule 6.
    - `from_text(&str) -> Result<ParsedDocument, FormatError>`, where
      `ParsedDocument { schematic, warnings: Vec<LoadWarning>, import_report: Option<ImportReport> }`.
      Text without a header goes to `netlist::import`. Otherwise, it uses the source-of-truth rules
      in rule 5 and absorbs `sw_<designator>` and `csw_<designator>` model lines.
    - Annotation types use `serde` with one discriminating key (`c`, `w`, `j`, `l`, `text_begin`,
      `text_end`), plus the header `{"format":"rigelspice","version":1}`.
    - `FormatError::UnsupportedVersion { found }` covers a version newer than supported.
    - Unit tests in the same file cover: `from_text(to_text(s)) == s` on an in-memory schematic, each
      annotation kind, an unknown key ignored, malformed JSON giving a `LoadWarning` with the line
      number, and an unsupported version.
  - **`crates/rigelspice-core/src/document/io.rs`** only reads and writes files and delegates all
    text handling to `format`.
    - `save(doc: &mut Document, path: &Path) -> Result<(), DocumentIoError>` writes
      `format::to_text` to `<file>.tmp` in the same directory, renames it over the target, then
      calls `doc.mark_saved(path)`. On any error the original file is untouched and `dirty` stays
      `true`.
    - `load(path: &Path) -> Result<LoadOutcome, DocumentIoError>` reads UTF-8, calls
      `format::from_text`, and returns
      `LoadOutcome { document, warnings, import_report: Option<ImportReport> }`.
    - `DocumentIoError` is `Io { path, source }`, `NotUtf8 { path }` or `Format { path, source:
      FormatError }`. Every variant names the path (FR-033).

  Makes T047 and T048 pass.
- [X] T055 [US3] Implement the File menu in `src/ui/menu.rs`: New (Ctrl+N), Open… (Ctrl+O), Save
  (Ctrl+S), Save As… (Ctrl+Shift+S) and Exit (Ctrl+Q) (FR-003). Save on a document whose
  `path = None` delegates to Save As.
- [X] T056 [US3] Implement the unsaved-changes flow in `src/app.rs`:
  - New, Open, Exit, and a viewport close request (intercepted via
    `ViewportCommand::CancelClose`) show Save / Discard / Cancel when `dirty` (FR-032).
  - Open and save errors show the error dialog with the path and reason, and the current document
    is not modified (FR-033).
  - The window title updates after save and open.
- [X] T057 [P] [US3] Add the error dialog and the import report dialog (counts and notes) to
  `src/ui/dialogs.rs` (FR-031a). Makes T049 pass.

**Checkpoint**: US3 works. Quickstart scenarios 5, 6, 7 and 12 pass.

---

## Phase 6: User Story 4 – Oscilloscope plot with cursors (Priority: P2)

**Goal**: an LTspice-style plot pane, docked top by default and movable to bottom, left or right,
with signal selection, legend, AC dB and phase, and two X and two Y cursors with deltas.

**Independent Test**: simulate the RC circuit, plot `v(out)`, place X cursors at the 10 % and 90 %
points, and check that ΔX ≈ 2.2·R·C within 1 % (quickstart scenario 3). Dock the pane right,
restart the app, and check that it is still on the right (scenario 4).

**Depends on**: US1, for the `ResultSet` produced by a run.

### Tests for User Story 4

- [X] T058 [P] [US4] Write unit tests in `crates/rigelspice-core/src/measure.rs`:
  - linear interpolation at, between and at the ends of the sample points
  - out of range gives `None` ("no data", FR-040)
  - `delta_x`, `inv_delta_x` (`None` when ΔX = 0) and `delta_y`
  - complex vectors as dB (20·log10|v|) and phase in degrees
  - on an AC plot drawn on a log10(f) axis, cursors at 100 Hz and 1 kHz give ΔX = 900 Hz and
    1/ΔX = 1/900, computed on the real frequencies and not on their logarithms (spec edge case)
  - min/max decimation over a 1,000,000-point ramp-plus-spike input keeps the global min, max and
    spike, and returns at most 2 × columns points
- [X] T059 [P] [US4] Add an end-to-end test to `crates/rigelspice-core/tests/ngspice_e2e.rs` for
  SC-007:
  - Setup: an RC with R = 1k, C = 1u, a 1 V DC source, `ic=0` and `.tran 1u 10m uic`.
  - Use `measure` to find where `v(out)` crosses 0.1 V and 0.9 V.
  - Assert ΔX = 2.197 ms ± 1 %. The analytical value is RC·ln 9.
- [X] T060 [P] [US4] Write UI integration tests in `tests/dock_and_plot.rs` with `FakeSimulator`
  returning the `tran_binary.raw` fixture:
  - Before any run, the pane shows "Run a simulation to see results."
  - After the first success, the pane is visible at the top.
  - Selecting Dock Right updates `Settings.dock_side` and persists it.
  - The signal selection is kept across runs when the names still exist.
  - Placing X1 and X2 shows a readout with ΔX and 1/ΔX.
  - An `Op` result is shown as a table of vector names and values with units, not as a line plot.

### Implementation for User Story 4

- [X] T061 [US4] Implement `measure.rs` in `crates/rigelspice-core/src/measure.rs`:
  - `interpolate(scale, data, x) -> Option<f64>`
  - `CursorReadout { x, values: Vec<(String, Option<f64>)> }`
  - `deltas(x1, x2, y1, y2) -> Deltas { delta_x, inv_delta_x, delta_y }`
  - `to_db` and `to_phase_deg` for complex data
  - `decimate_min_max(xs, ys, x_range, columns) -> Vec<[f64; 2]>`

  Makes T058 and T059 pass.
- [X] T062 [US4] Implement docking in `src/ui/dock.rs`. Show the plot in a resizable
  `TopBottomPanel` (Top or Bottom) or `SidePanel` (Left or Right) according to
  `Settings.dock_side`, save `plot_size` and `plot_visible`, and leave the `CentralPanel` for the
  canvas. The component bar stays rightmost (FR-034a).
- [X] T063 [US4] Implement the plot pane in `src/ui/plot_pane.rs` with `egui_plot` (FR-034 to
  FR-040, [contracts/ui.md](contracts/ui.md)):
  - **Header**: a plot selector for multi-plot results, a signal checklist with color swatches, an
    AC mode (dB / Phase / Both), and Reset view and Clear cursors buttons.
  - **Traces**: one color each, with legend entries in that color, axis labels with units, and AC
    plotted against log10(f) with a Hz tick formatter.
  - **Decimation**: traces are decimated with `measure::decimate_min_max` for the visible range.
  - **State**: `PlotView` holds `x_cursors: [Option<f64>; 2]` and `y_cursors: [Option<f64>; 2]`.
  - **Placing cursors**: keys 1 and 2 place X cursors and Shift+1 and Shift+2 place Y cursors at
    the pointer.
  - **Dragging cursors**: hit-test the pointer against the cursors, with plot drag-pan disabled
    while one is held.
  - **Readout box**: X1, X2, ΔX and 1/ΔX; each signal's value at X1 and X2; Y1, Y2 and ΔY. Values
    use engineering notation with units, and show `no data` outside the range.
  - **Operating point**: an `AnalysisKind::Op` plot (one point per vector) is shown as a table of
    names and values in engineering notation with units, and cursors are disabled (FR-036).
  - **Empty state**.
- [X] T064 [US4] Wire the results into the app in `src/app.rs` and `src/ui/menu.rs`:
  - On `Succeeded`, store the `ResultSet` and show the pane the first time.
  - Keep the `PlotView.selected` names that still exist (scenario 4.6).
  - Never publish results from `Failed` or `Stopped`.
  - Add the menu Simulation ▸ Plot Pane ▸ Show/Hide and Dock Top/Bottom/Left/Right.

  Makes T060 pass.

**Checkpoint**: US4 works. Quickstart scenarios 3, 4 and 11 pass.

---

## Phase 7: User Story 5 – Simulation commands and parameters in text blocks (Priority: P2)

**Goal**: text blocks reliably carry `.param`, analyses, models, includes and `.control` sections
into the netlist, in a predictable order.

**Independent Test**: a text block with `.param rval=2k` and `.tran 1u 1m`, with R1 = `{rval}`,
simulates with 2 kΩ (spec US5).

**Depends on**: US1 (the writer, check and text block placement).

### Tests for User Story 5

- [X] T065 [P] [US5] Add writer unit tests to `crates/rigelspice-core/src/netlist/writer.rs`:
  - several text blocks come out in reading order (top to bottom, then left to right, FR-023)
  - text is copied verbatim, including `.control … .endc`
  - a text block that already ends with `.end` does not get a second `.end`, and text after `.end`
    is dropped with a warning
  - generated node names skip tokens used in text blocks (for example, a text block mentioning
    `n001` makes the first generated net `n002`)
- [X] T066 [P] [US5] Add an end-to-end test to `crates/rigelspice-core/tests/ngspice_e2e.rs`:
  - Setup: `.param rval=2k`, R1 = `{rval}`, C = 1u, `.tran 10u 20m uic`.
  - Assert that `v(out)` at t = 2 ms is 0.632 V ± 0.5 %. The analytical value uses τ = 2 ms.

### Implementation for User Story 5

- [X] T067 [US5] In `crates/rigelspice-core/src/netlist/writer.rs`, order text blocks by
  (position.y, position.x), handle `.end` inside blocks as in the contract, and collect the tokens
  in text blocks into the `reserved_names` set passed to `Connectivity::build`. Makes T065 and T066
  pass.
- [X] T068 [US5] In `src/ui/canvas/text_block.rs` and `src/app.rs`:
  - While a text block has keyboard focus, Ctrl+C/V/X/A/Z act on the text, not on the schematic
    ([contracts/ui.md](contracts/ui.md)).
  - `Imported` blocks are drawn with a distinct frame label "imported".
  - The `NoAnalysis` warning is reachable from the pre-run dialog (scenario 5.4).

**Checkpoint**: US5 works on its own.

---

## Phase 8: User Story 6 – Edit the drawing (Priority: P3)

**Goal**: Undo/Redo, Cut/Copy/Paste, Delete, Select All, Rotate and Mirror, multi-selection,
moving with wires attached, and fit-to-view.

**Independent Test**: place and wire three components, use every Edit command, and undo each one
(spec US6).

### Tests for User Story 6

- [X] T069 [P] [US6] Write unit tests in `crates/rigelspice-core/src/schematic/edit.rs`:
  - Moving a component stretches the end segments of attached wires so they stay orthogonal and
    connected.
  - Rotating 90° and mirroring keep wires attached.
  - Deleting a component leaves the dangling wires.
  - Copy and paste of a selection gives new unique designators with the same parameters, offset by
    2 grid units.
  - Select All covers components, wires, labels and text blocks.
- [X] T070 [P] [US6] Write UI integration tests in `tests/editing.rs`:
  - Every Edit menu item and shortcut works (Ctrl+Z, Ctrl+Y, Ctrl+Shift+Z, Ctrl+X, Ctrl+C, Ctrl+V,
    Delete, Ctrl+A, R, M).
  - A rubber-band selection with Shift adds to the selection.
  - A drag-move creates exactly one undo step.
  - F fits the view to the content.

### Implementation for User Story 6

- [X] T071 [US6] Implement the editing operations in
  `crates/rigelspice-core/src/schematic/edit.rs`: `Selection`, `move_items`, `rotate_items`,
  `mirror_items`, `delete_items`, `copy_items -> ClipboardContent` and
  `paste(ClipboardContent, offset)` (with re-designation via `next_free`) and `select_all`. Makes
  T069 pass.
- [X] T072 [US6] Extend `src/ui/canvas/interaction.rs`:
  - rubber-band selection, Shift to add
  - drag-move that commits a single snapshot on release
  - R and M on the selection
  - Delete
  - an internal clipboard held in `RigelApp`
  - F to fit the view
- [X] T073 [US6] Implement the Edit menu in `src/ui/menu.rs`, with the items and shortcuts in
  [contracts/ui.md](contracts/ui.md) and enabled states driven by `can_undo()`, `can_redo()` and
  whether the selection is empty (FR-004, FR-021). Makes T070 pass.

**Checkpoint**: all user stories work on their own.

---

## Phase 9: Polish & Cross-Cutting Concerns

- [X] T074 [P] Create `crates/rigelspice-core/tests/performance.rs` with an SC-009 test. On a
  generated 200-component, 300-wire schematic, `Connectivity::build` plus `generate` plus one
  `edit::move_items` must take under 20 ms.
  - Timing thresholds only hold for optimized builds. Every test in this file carries
    `#[cfg_attr(debug_assertions, ignore = "timing thresholds apply to optimized builds; run with
    cargo test --release -p rigelspice-core --test performance")]`. This is constitution V's
    reason and re-enable condition.
  - The release run is part of the gate (T080 and quickstart.md).
- [X] T075 Add an SC-006 test to `crates/rigelspice-core/tests/performance.rs` (the same file as
  T074, so not parallel with it): `decimate_min_max` on 1,000,000 points into 2,000 columns must
  take under 10 ms. Use the same `cfg_attr` ignore rule as T074.
- [X] T076 [P] Add an SC-005 end-to-end test to `crates/rigelspice-core/tests/ngspice_e2e.rs`,
  behind `ngspice-tests`.
  - `NgspiceSimulator` records `RunOutput.post_exit`, the time from the child's exit to the
    terminal `RunStatus` (raw parse, classification and cleanup). Add this to T031.
  - On a generated 50-component RC ladder with `.tran 1u 10m`, assert `post_exit` < 1 s.
  - This uses a 1 s threshold measured after the process exits, so it does not depend on the
    build profile and is not ignored.
- [X] T077 [P] Write `README.md`: what RigelSpice is, the GPL-3.0-or-later license, prerequisites
  (ngspice on `PATH`), build and run, the test commands including `--all-features` and
  ngspice-tests, and a pointer to `specs/001-ngspice-circuit-editor/quickstart.md`.
- [X] T078 Review public APIs across `crates/rigelspice-core/src/` for `///` docs with `# Errors`
  and `# Panics` sections, no `unwrap` or `expect` on input-triggered paths, and a `// reason:`
  comment on any `#[allow]`.
- [ ] T079 Run every manual scenario in `specs/001-ngspice-circuit-editor/quickstart.md` (1–12) on
  Linux, and record the results in `specs/001-ngspice-circuit-editor/checklists/quickstart-results.md`.
  - **Status (2026-11-27)**: scenarios covered by automated UI and ngspice tests and recorded in
    `checklists/quickstart-results.md`. The hands-on desktop pass is still open, because windows
    launched from the implementation session were not repainted by the compositor.

- [X] T080 Run the full gate (`cargo fmt --all --check`,
  `cargo clippy --all-targets --all-features -- -D warnings`, `cargo test --all-features`, and
  `cargo test --release -p rigelspice-core --test performance -- --include-ignored`). Confirm
  that `[workspace.package] version` was incremented for each commit (constitution VII).

---

## Dependencies & Execution Order

### Phase Dependencies

- **Setup (Phase 1)**: no dependencies.
- **Foundational (Phase 2)**: depends on Setup and blocks every story.
- **US1 (Phase 3)**: depends on Foundational.
- **US2 (Phase 4)**: depends on Foundational. Its acceptance check uses US1's Show Netlist and
  canvas, so do it after or alongside US1.
- **US3 (Phase 5)**: depends on Foundational and on T028 (the writer) from US1.
- **US4 (Phase 6)**: depends on US1 (T030 and T036, for results).
- **US5 (Phase 7)**: depends on US1 (T028, T029 and T034).
- **US6 (Phase 8)**: depends on Foundational only. Its UI tests use US1's canvas tools (T033).
- **Polish (Phase 9)**: after the stories you plan to ship.

### Within Foundational

T007, T008 and T009 come before T010, which comes before T011. T010 also comes before T013 and
T015. T014, T016, T017 and T018 are independent. T019 needs T016 and T017. T020 and T021 need T019
and T010.

### Within each story

Write the tests first and watch them fail, then implement the core (models before services), then
the UI wiring. Each story ends at a checkpoint.

### Parallel Opportunities

- **Setup**: T004 and T005.
- **Foundational**: T006, T007, T008 and T009 together, then T012, T014, T015, T016, T017 and T018
  together.
- **US1**: tests T022–T025 and T027 together, then T026 (same file as T025). T030 (raw reader) and T032 (component bar) can run alongside
  T028 and T029.
- **US3**: tests T044–T049 together. T050 and T051 can be developed in parallel because they are in
  different files.
- **US4**: tests T058–T060 together. T062 (dock) runs alongside T061 (measure).
- **After US1**: US2, US3, US4, US5 and US6 can proceed in parallel when staffed, keeping in mind
  the shared files `src/ui/menu.rs`, `src/app.rs` and `src/ui/canvas/interaction.rs`. Coordinate
  edits to those.

---

## Parallel Example: User Story 1

```bash
# Tests first (all [P]):
Task: "T022 Writer golden tests in crates/rigelspice-core/src/netlist/writer.rs"
Task: "T023 Check tests in crates/rigelspice-core/src/check.rs"
Task: "T024 Raw reader tests in crates/rigelspice-core/tests/rawfile.rs"
Task: "T025 ngspice e2e tests in crates/rigelspice-core/tests/ngspice_e2e.rs"
Task: "T027 UI simulate test in tests/simulate.rs"
# After T025 (same file):
Task: "T026 Per-kind equivalence e2e tests in crates/rigelspice-core/tests/ngspice_e2e.rs"

# Independent implementation files:
Task: "T030 Raw reader in crates/rigelspice-core/src/sim/rawfile.rs"
Task: "T032 Component bar in src/ui/component_bar.rs"
```

---

## Implementation Strategy

### MVP first (User Story 1, plus US2 because both are P1)

1. Phase 1 (Setup), then Phase 2 (Foundational).
2. Phase 3 (US1). **Stop and validate** with quickstart scenarios 1, 8, 9 and 10.
3. Phase 4 (US2). Validate with scenario 2. This is the P1 MVP: draw, set values and simulate.

### Incremental delivery

1. US3 (files and import) gives work that persists between sessions.
2. US4 (plot and cursors) gives visible results and measurements.
3. US5 (text block hardening), then US6 (editing comfort).
4. Phase 9 (Polish).

Each increment is one or more commits, and each commit passes the gate and bumps the version.

---

## Notes

- [P] means different files with no dependency on unfinished tasks.
- [USn] links a task to a user story in spec.md.
- Verify that tests fail before implementing.
- Never modify `../qucs_s`. Cite it in code comments only where its behavior was used as a
  reference.
