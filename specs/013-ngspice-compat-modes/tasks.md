---

description: "Task list for ngspice Compatibility Modes in Simulation Settings"
---

# Tasks: ngspice Compatibility Modes in Simulation Settings

**Input**: Design documents from `specs/013-ngspice-compat-modes/`

**Prerequisites**: [plan.md](plan.md), [spec.md](spec.md), [research.md](research.md),
[data-model.md](data-model.md), [contracts/compatibility-mode.md](contracts/compatibility-mode.md),
[quickstart.md](quickstart.md)

**Tests**: required by constitution Principle V. Write each story's tests first and see them fail,
except where a task says the behavior already follows from earlier work.

**Organization**: tasks are grouped by user story.

## Format: `[ID] [P?] [Story] Description`

- **[P]**: can run in parallel with its neighbors (different files, no unfinished dependency)
- **[Story]**: US1 or US2 of [spec.md](spec.md)

## Rules for every task

- English only; no `unsafe`; no new dependency; public items get `///` documentation.
- Run every cargo command in a memory-capped scope (16 GB machine), long ones in the background,
  and do not edit sources while they build:
  `systemd-run --user --scope --quiet -p MemoryMax=4G -p MemorySwapMax=512M -p OOMPolicy=continue env CARGO_BUILD_JOBS=2 RUST_TEST_THREADS=4 nice -n 10 cargo …`
- Add no new file under `tests/` at the repository root: each one links the whole GUI stack.
- Commit only when the user asks. Every commit needs its own patch version (Principle VII).

---

## Phase 1: Setup

- [X] T001 Set `version = "0.4.6"` under `[workspace.package]` in `Cargo.toml` and update the two
  workspace entries of `Cargo.lock` (run `cargo check`); if 0.4.6 is already committed, use the
  next patch number

---

## Phase 2: Foundational (blocks both stories)

**Purpose**: the modes exist and a run request can carry one. Nothing visible changes.

- [X] T002 Create `crates/rigelspice-core/src/sim/compat.rs`, declare `pub mod compat;` and
  `pub use compat::CompatMode;` in `crates/rigelspice-core/src/sim/mod.rs`. Add
  `pub enum CompatMode` (derives `Clone, Copy, Debug, Default, PartialEq, Eq, Hash`) with the
  variants, in this order, `NotSet` (default), `PsLibraries`, `PsNetlist`, `LtLibraries`,
  `LtNetlist`, `LtPsLibraries`, `LtPsNetlist`, `Hspice`, `HspiceNetlist`, `Spectre`, `KiCad`,
  `Spice3`; `pub const ALL: [CompatMode; 12]` in that order; `pub fn code(self) ->
  Option<&'static str>` (`None` for `NotSet`, else `ps`, `psa`, `lt`, `lta`, `ltps`, `ltpsa`,
  `hs`, `hsa`, `spe`, `ki`, `s3`); `pub fn label(self)` and `pub fn description(self)`, both
  `&'static str`, copied verbatim from the table "CompatMode" of
  [data-model.md](data-model.md#compatmode-core-sim); `pub fn from_code(code: &str) ->
  Option<Self>` (exact match; `None` for an unknown or empty text). Unit-test in the same file:
  the exact list of `(code, label)`, codes and labels unique, and `from_code(m.code())` gives `m`
  for every mode with a code
- [X] T003 Add `pub compat_mode: CompatMode` with a `///` comment to `RunRequest` in
  `crates/rigelspice-core/src/sim/mod.rs`, and add `compat_mode: Default::default()` to every
  struct literal that the compiler then reports: `src/app.rs` (`start_run`),
  `crates/rigelspice-core/tests/ngspice_e2e.rs` (`request`),
  `crates/rigelspice-core/tests/examples_sim.rs` (two) and `tests/manual_screenshots.rs`. Run
  `cargo test --all-features`

**Checkpoint**: all tests pass; the application behaves as before.

---

## Phase 3: User Story 1 - Simulate with a vendor's dialect (Priority: P1) 🎯 MVP

**Goal**: choose a mode in **Simulation → Settings…**, and every run uses it, also against the
user's ngspice configuration.

**Independent test**: a 1 V source across a resistor `4K7` draws 250 µA with **Not set** and
212.766 µA with **LTspice netlist (lta)**.

### Tests for User Story 1

- [X] T004 [P] [US1] Create `crates/rigelspice-core/src/sim/startup.rs`, declare `mod startup;` in
  `sim/mod.rs`, and add the types and function signatures of T009 with `todo!()` bodies and
  failing unit tests in the same file, using fresh folders under `std::env::temp_dir()` and
  passing folders as values (never set environment variables). Search
  ([research R3](research.md#r3-which-user-file-is-copied)): the order is `userinit`, `working`,
  `home`, `userprofile`; within a folder `.spiceinit` before `spice.rc`; a `spice.rc` in `working`
  beats a `.spiceinit` in `home`; absent folders are skipped; nothing found gives `None`; a
  *folder* named `.spiceinit` ends the search. Writing: `NotSet` creates no file; `LtNetlist`
  without a user file writes exactly `\nset ngbehavior=lta\n`; with a user file lacking a final
  line break and holding a byte that is not UTF-8, the user's bytes come first, unchanged, then
  that line; a user path that cannot be read as a file gives the mode line alone; on Unix the
  file mode is `0o600`; a run folder that does not exist gives an error; the user's file is
  unchanged afterwards
- [X] T005 [P] [US1] In `crates/rigelspice-core/tests/ngspice_e2e.rs`, add failing tests. Isolate
  each from the developer's configuration by giving `working_dir_hint` a `TempDir` that holds a
  `.spiceinit` (a comment line `* test`, unless stated), and assert first that
  `SPICE_USERINIT_DIR` is unset. Add a helper that returns the last log line containing
  `Compatibility modes selected:` or `No compatibility mode selected!`. Tests: (a) SC-002 and FR-004 with
  `compat\nV1 a 0 DC 1\nR9 a 0 4K7\n.op\n.end\n`: `|i(v1)|` is 250 µA with `NotSet` and
  1 V / 4700 Ω with `LtNetlist`, within 0.1 % (source: Ohm's law; ngspice 47 observed, research
  R5); (b) SC-003: for the eleven modes with a code the report ends in `ps`, `ps a`, `lt`,
  `lt a`, `ps lt`, `ps lt a`, `hs`, `hs a`, `spe`, `ki`, `s3` in the order of `ALL`;
  (c) FR-005: with `.spiceinit` = `set ngbehavior=ps\necho kept-user-setting\n`, `LtNetlist`
  reports `lt a` and the log holds `kept-user-setting`; `NotSet` reports `ps`; the folder still
  holds only that file, with the same content; (d) FR-009/SC-004: for a netlist with `.param`, a
  diode with `.model`, a behavioral source, `.tran 10u 1m` and `.ac dec 2 10 1k`, every entry of
  `ALL` gives the same plots with the same vector names as `NotSet`
- [X] T006 [US1] In `tests/common/mod.rs`, add `pub fn open_settings(f: &mut Fixture)` (executes
  `Command::Settings` and settles), `pub fn compat_list(f: &Fixture) -> Option<Node<'_>>` (the
  combo box of the dialog, following `ac_view_list`) and
  `pub fn choose_compat_mode(f: &mut Fixture, label: &str)` (opens the list, clicks the entry,
  runs frames)
- [X] T007 [US1] In `tests/dialogs.rs`, add failing tests of the
  [contract](contracts/compatibility-mode.md#simulation-settings-dialog) (FR-001, FR-002,
  FR-003, FR-006; SC-001: menu, settings, entry, **OK**): the dialog shows the
  label **Compatibility mode** and a list reading `Not set` below the program line, with the
  description of `NotSet` (scenario 1); open, it offers the labels of `CompatMode::ALL` in order,
  the current one marked (scenario 2); choosing `LTspice netlist (lta)` changes the description
  (scenario 3); after **OK** and `simulate`, the last request of `f.sim.requests` carries
  `LtNetlist` and `settings.compat_mode` is `LtNetlist`; a mode confirmed while a run is
  `Running` leaves that request unchanged and reaches the next one; changing the mode leaves the
  netlist of the request and `doc.is_dirty()` unchanged (FR-010); in a 640 × 420 window every
  entry can be reached, scrolling the list if needed, and **OK** and **Cancel** lie inside the
  dialog; the dialog keeps the width `520 + 2 * PAD` in the default window
- [X] T008 [P] [US1] In `tests/desktop_fonts.rs`, add a failing test at
  `TextScale::new(32.0, 32.0, 32.0)` in 1280 × 820 and 640 × 420: with
  `LTspice and PSpice netlist (ltpsa)` chosen, the dialog is inside the window, the list lies
  inside the dialog, its drawn text lies inside the list, and **OK** is inside the dialog

### Implementation for User Story 1

- [X] T009 [US1] Implement `crates/rigelspice-core/src/sim/startup.rs`:
  `pub(super) struct UserDirs { userinit, working, home, userprofile: Option<PathBuf> }`;
  `UserDirs::from_env(working_dir_hint: Option<&Path>)` reading `SPICE_USERINIT_DIR`, `HOME` and
  `USERPROFILE` (an empty value counts as unset), with `working` = the hint when it is a folder,
  else `std::env::current_dir()`; `pub(super) fn find_user_file(&UserDirs) -> Option<PathBuf>`:
  the first existing path wins; `pub(super) fn write(run_dir: &Path, mode: CompatMode, dirs:
  &UserDirs) -> std::io::Result<()>`: nothing for a mode without a code, else create
  `run_dir/.spiceinit` (owner-only `0o600` on Unix) holding the bytes of the user's file, if it
  can be read, followed by `\nset ngbehavior=<code>\n`. A module comment cites the contract and
  research R2. T004 passes
- [X] T010 [US1] In `NgspiceSimulator::start_run` of
  `crates/rigelspice-core/src/sim/ngspice.rs`, call
  `startup::write(&run_dir, request.compat_mode,
  &UserDirs::from_env(request.working_dir_hint.as_deref()))` after the netlist is written and
  before the process starts; on error remove `run_dir` and return `SimError::Io`. Do not change
  the netlist, the arguments or the working directory. Extend the module comment. T005 passes
  (needs T009)
- [X] T011 [P] [US1] In `src/settings.rs`, add `pub compat_mode: CompatMode` to `Settings`,
  default `NotSet`, marked `#[serde(skip)]` until T016, and add the field to every full struct
  literal that the compiler reports
- [X] T012 [US1] In `src/ui/dialogs.rs`: add `pub compat_mode: CompatMode` to `SettingsDialog`;
  change `DialogOutcome::SettingsOk` to
  `SettingsOk { ngspice_path: Option<PathBuf>, compat_mode: CompatMode }`; at the end of
  `settings(…)` add a separator, the label `Compatibility mode`, an
  `egui::ComboBox::from_id_salt("compat_mode")` labelled by it, whose selected text is
  `state.compat_mode.label()` and which has one `selectable_value` per `CompatMode::ALL`, with a
  width for the widest label (computed as in `src/ui/plot_pane/ac.rs` `selector`) and
  `.height(..)` of the window height less 16 points; below it the description, wrapped, in room
  for two lines. In `tests/dialogs.rs`, add `..SettingsDialog::default()` to the literal that sets
  `path`
- [X] T013 [US1] In `src/app.rs`: `Command::Settings` fills `compat_mode` from
  `self.settings.compat_mode`; the `SettingsOk` arm stores both values; `start_run` sets
  `RunRequest::compat_mode` from the settings (needs T011, T012). Run
  `cargo test --all-features`: T007 and T008 pass

**Checkpoint**: User Story 1 works; the choice lasts until the application closes.

---

## Phase 4: User Story 2 - Keep the choice and take it back (Priority: P2)

**Goal**: the choice survives a restart; **Cancel** and `Escape` discard a change.

**Independent test**: choose a mode, restart, open the dialog; then choose **Not set** and run.

### Tests for User Story 2

- [X] T014 [P] [US2] In `src/settings.rs`, add failing unit tests of FR-007 and FR-008 with
  `MemoryStorage` (data-model: "Stored as the code text, empty for `NotSet`. Reading: a missing field, an empty
  text and an unknown text give `NotSet`; the other fields are read as stored"): every entry of
  `CompatMode::ALL` survives save and load (scenario 1); the stored text holds
  `compat_mode:"lta"` for `LtNetlist` and `compat_mode:""` for `NotSet`; settings stored without
  the field load `NotSet` with the other fields kept (scenario 3); `compat_mode:"xyz"` and
  `compat_mode:""` load `NotSet` with a non-default `dock_side`, `theme` and `ngspice_path` kept
  (FR-008); add `compat_mode` to `persistence_across_restart` with `Spectre`
- [X] T015 [US2] In `tests/dialogs.rs`, add tests: a fixture built with
  `compat_mode: LtNetlist` shows it in the list and sends it with a run (follows from US1);
  choosing another entry and pressing **Cancel** keeps `LtNetlist` (follows from US1); choosing
  **Not set** and **OK** sends `NotSet` (scenario 4, follows from US1). Failing until T017:
  `Escape` with the list open closes only the list and the dialog stays; `Escape` with the list
  closed closes the dialog and keeps the former mode and path (scenario 2); with the wire tool
  active before the dialog opened, that `Escape` leaves `canvas.tool.0` the wire tool

### Implementation for User Story 2

- [X] T016 [US2] In `src/settings.rs`, add a private module `compat_code` with `serialize` (the
  code, or an empty text) and `deserialize` (reads a `String`,
  `CompatMode::from_code(&text).unwrap_or_default()`), and replace `#[serde(skip)]` of T011 by
  `#[serde(with = "compat_code")]` ([research R6](research.md#r6-keeping-the-choice)). T014 passes
- [X] T017 [US2] In `src/ui/dialogs.rs`: after the compatibility list's `show_ui`, when it was
  open in this frame consume `Escape`, as `ac::selector` does; in the actions of
  `Dialog::Settings`, consume `Escape` and treat it as **Cancel**, as `Dialog::ManualAddress`
  consumes it. Check that closing the open list by `Escape` cannot reach the actions in the same
  frame. T015 passes

**Checkpoint**: both stories work.

---

## Phase 5: Performance (Principle X, SC-005)

- [X] T018 Move `FRAME`, `frame_time` and `assert_60_fps` unchanged from `tests/plot_perf.rs` to
  `tests/common/mod.rs` as `pub` items and use them from `plot_perf.rs`
- [X] T019 In `tests/dialogs.rs`, add `the_compatibility_list_keeps_60_fps`, marked
  `#[cfg_attr(debug_assertions, ignore = "frame times hold for optimized builds only")]`: over a
  schematic with the circuit of `draw_labeled` and a shown plot, open the settings, open the list,
  hover each of the twelve entries, choose entries and reopen, at least 20 frames, checked with
  `assert_60_fps`. Run `cargo test --release --test dialogs -- --include-ignored` and the same for
  `plot_perf` (needs T018). If it fails, report the times to the maintainer

---

## Phase 6: Manual and Visual Identity (required for every feature)

- [X] T020 [P] In `docs/manual/simulation.md`, add the section "Compatibility modes": where to
  choose one, a table of the twelve entries with what each does (from
  [spec.md](spec.md#offered-modes)), **Not set** as the default, that the choice applies to every
  circuit and is **not** saved in circuit files (so `ngspice -b` outside RigelSpice does not use
  it), that it wins over a `.spiceinit` while the other settings of that file still apply, that
  the output log names the mode in use, and that netlist modes can make ngspice reject a circuit
  written for it (SPICE3 mode fails on the example `tunnel-diode-b-source.cir`, research R5). Add
  the picture `images/compatibility-list.png` with a text alternative
- [X] T021 [P] In `docs/manual/getting-started.md`, mention the list under the settings picture,
  update its text alternative and link to the new section; in `docs/manual/troubleshooting.md`,
  add that a failing run or an unexpected value may depend on the compatibility mode, and how the
  log shows it; in `docs/manual/text-blocks.md` under "Models and libraries", link to the section
  for vendor models
- [X] T022 For FR-011, in `tests/manual_screenshots.rs`, make the `settings-dialog` scene also check
  `Compatibility mode` and `Not set`, and add the scene `compatibility-list` (the open list,
  checking the twelve labels; use a taller window if needed). Regenerate with
  `RIGELSPICE_UPDATE_ASSETS=1 cargo test --features render-tests --test manual_screenshots`, look
  at every changed picture, and set `Describes RigelSpice 0.4.6` in `docs/manual/README.md` (use
  the version of T001; needs T020, T021)
- [X] T023 [P] In `README.md`, add the compatibility mode to the **Simulation** feature, and
  `specs/013-ngspice-compat-modes/` to the list of specifications
- [X] T024 [P] Review the icon and thumbnail in `assets/identity/` against the finished feature;
  the plan expects **no change**. Record the outcome in
  `specs/013-ngspice-compat-modes/plan.md` and, if `assets/identity/thumbnail.png` changed, tell
  the maintainer to publish it in the GitHub repository settings

---

## Phase 7: Polish

- [X] T025 Run the gates of the workspace and fix what fails: `cargo fmt --all --check`,
  `cargo clippy --all-targets --all-features -- -D warnings`, `cargo test --all-features`,
  `cargo test --release --workspace --all-features -- --include-ignored`
- [X] T026 Walk through the manual run of `specs/013-ngspice-compat-modes/quickstart.md` with
  ngspice 47; record the result under this task and report any step that needs the maintainer
  - 2026-12-01: step 2 passed, driven by a temporary test (since removed) on the application
    without a window and with ngspice-47: 250 µA and no mode with **Not set**; `Escape` closed the
    list only; **Cancel** kept **Not set**; 212.766 µA and `lt a` in LTspice netlist mode; the mode
    was kept over a restart (settings saved and read by a new application); a `.spiceinit` with
    `ps` beside the circuit lost against `lt a` and applied again with **Not set**; the netlist did
    not change; no file was added beside the circuit. Step 3 is covered by the test
    `every_mode_can_be_reached_in_the_smallest_window`.
  - Quickstart now says that each run warns about the terminal of `V1`.
  - A visual check in a real window is left to the maintainer.

## Changes made during implementation

- T017: consuming `Escape` in the dialog was not enough, because the schematic reads its keys
  earlier in the frame. `src/app.rs` now marks the keyboard as taken while the settings dialog is
  open (found by the test of T015).

---

## Dependencies & Execution Order

```text
T001 → T002 → T003
T003 → US1: T004, T005 → T009 → T010
            T006 → T007, T008;  T011, T012 → T013
US1  → US2: T014, T015 → T016, T017
US2  → T018 → T019 → T020, T021 → T022,  T023, T024 → T025 → T026
```

- **US1** needs the foundation only.
- **US2** needs US1: it keeps and discards what the list chooses.
- Tasks in the same file are done in order: `sim/mod.rs` (T002, T003, T004), `startup.rs` (T004,
  T009), `ngspice_e2e.rs` (T003, T005), `settings.rs` (T011, T014, T016), `dialogs.rs` of the
  sources (T012, T017), `tests/dialogs.rs` (T007, T012, T015, T019), `tests/common/mod.rs` (T006,
  T018).
- Rust compiles a test target as a whole: a failing test that names a new item (T004 to T008,
  T014) stops its target from building until the item exists. T012 and T013 change one public type
  and its user, so the application builds again only after both.

## Parallel Examples

```text
US1:     T004 and T005 (core), then T008 beside T007
US1:     T009–T010 (core) beside T011–T013 (application)
US2:     T014 and T015
Manual:  T020, T021, T023 and T024
```

Parallel means different files. Cargo builds still run one at a time because of the memory limit.

## Implementation Strategy

1. **MVP**: Setup, Foundation, US1. A mode can be chosen and every run uses it; validate with
   quickstart step 2 up to the log that says `lt a`.
2. **US2**: the choice is kept and `Escape` works. Do not release the MVP without it: the choice
   would be lost at every start.
3. Performance test, manual, pictures, gates, quickstart.
