---
description: "Task list for the Qucs-S ngspice examples"
---

# Tasks: Qucs-S ngspice Examples

**Input**: Design documents from `specs/009-qucs-ngspice-examples/`

**Prerequisites**: [plan.md](plan.md), [spec.md](spec.md), [research.md](research.md),
[data-model.md](data-model.md), [contracts/examples.md](contracts/examples.md),
[quickstart.md](quickstart.md), [source-inventory.md](source-inventory.md)

**Tests**: included; constitution Principle V requires them. Write tests first and see them fail.

**Rules for every task**: English only; Rust only for code; document every public item; no
`unwrap`, `expect` or `panic!` in library code except documented internal invariants; no `unsafe`;
no new dependency. `../qucs_s` is read-only; build and tests must not depend on it. Every commit
increments the patch version in `Cargo.toml` and includes `Cargo.lock`. Commit only when the
maintainer asks. Rule numbers (E1–E15, I1–I5) are those of
[contracts/examples.md](contracts/examples.md); R1–R9 are the sections of
[research.md](research.md).

## Porting procedure (used by every porting task)

Apply these steps to each `source → file` pair of a task. Sources are relative to
`../qucs_s/examples/ngspice/`, files to `examples/`.

1. **Reference run**: export the netlist and run it as in T003. Keep the files in
   `target/qucs-port/run/<file name>/`.
2. **Checkpoints**: read at least two values from the reference output, covering every analysis of
   the original, with `qucs-port values` (T010). Add them to
   `crates/rigelspice-core/tests/data/examples/checkpoints.json` with the fields of
   [data-model.md](data-model.md) "Checkpoint". For oscillators use `frequency` and
   `peak_to_peak` (R8).
3. **Convert**: `qucs-port convert <sch> <netlist> <file>`. It must report that the nodes are
   equivalent. Create the folder if needed.
4. **Script**: write one text block holding one `.control` … `quit` … `.endc` section with the
   analyses and parameters of the original (R4). Forbidden: `write`, `wrdata`, `destroy all`,
   `reset`, `shell`, `>`. Turn `Eqn` and `NutmegEq` into `let` lines; keep `linearize`, `fft` and
   `fourier`; replace `op` plus redirected `print` by `op`. Keep `.param` and `.ic` lines in a text
   block.
5. **Sweeps** (R5): copy each step's signals into the first plot as `<quantity>_<value>` (decimal
   point written `p`), `destroy $curplot`, use `option interp` for transient steps, count steps
   with `set`, not `let`, and name the plot with `set curplotname`, beginning with
   `DC transfer characteristic`, `AC Analysis` or `Transient Analysis`.
6. **Models**: keep every parameter; wrap `.model` lines with `+` lines to at most 90 characters.
7. **Texts**: add paintings for the title, a short description naming the signals to look at, and a
   line `Source: Qucs-S examples/ngspice/<source>`, writing underscores as `_{_}`. Keep the
   original text paintings. Omit Qucs diagrams. The converter builds these texts and the rest of
   the file from `target/qucs-port/spec/<name>.txt` (sections `out`, `title`, `description`,
   `script`, `index`, `checks`, and as needed `label`, `load`, `stretch`, `move`, `drop`).
8. **Layout**: render (T009), move text blocks and paintings until nothing overlaps and the drawing
   is readable. Then run `qucs-port resave <file>` so that the file is canonical (E2).
9. **Index**: add one row to the **Ported** table of `examples/README.md`: category, linked file,
   one-line description, analysis, source, and every intentional difference or `None`.
10. **Check**: run `cargo test -p rigelspice-core --test examples`,
    `cargo test -p rigelspice-core --features ngspice-tests --test examples_sim` and
    `cargo test --test examples_layout`. All pass.

If an example cannot meet a rule without changing its circuit, do not deliver it: add it to the
**Not ported** table with its reason and report it to the maintainer.

---

## Phase 1: Setup

- [X] T001 Set the workspace version in `Cargo.toml` to `0.3.2` and run `cargo build` to update
  `Cargo.lock`
- [X] T002 Create `examples/README.md` with the sections of the contract "Index format": title
  `# RigelSpice Examples`; a paragraph (open with **File → Open**, run with
  **Simulation → Run** or `ngspice -b <file>`, restore a changed example with
  `git restore examples/`); `## License` stating that the examples are ported from the Qucs-S
  example schematics, licensed under the GNU GPL version 2 or any later version (notice in
  `../qucs_s/examples/README`), distributed here under GPL-3.0-or-later, with the developers
  listed in `../qucs_s/AUTHORS` credited by name; an empty `## Ported` table with columns
  `Category | File | Description | Analysis | Source | Differences`; an empty `## Not ported` table
  with columns `Source | Reason`
- [X] T003 [P] Prepare the reference runs in `target/qucs-port/` (ignored by Git): copy
  `../qucs_s/examples/ngspice` to `target/qucs-port/src`; for each candidate of
  [source-inventory.md](source-inventory.md) run, with absolute paths,
  `HOME=<repo>/target/qucs-port/home QT_QPA_PLATFORM=offscreen /home/jgardona/Workspace/Cpp/qucs_s/builddir/qucs/qucs-s -n --ngspice -i <sch> -o target/qucs-port/netlists/<name>.cir`
  and then `ngspice -b` on the netlist with `target/qucs-port/run/<name>/` as working directory.
  `<name>` is the file name of the example given in the porting tasks. Expected: all run except
  `sawtooth-2.sch` and `Distortion.sch`

---

## Phase 2: Foundational (blocks all user stories)

**Purpose**: the product fix, the checks every example must pass, and the converter.

- [X] T004 In the `tests` module of `crates/rigelspice-core/src/check.rs` add a failing regression
  test: `has_analysis` is `true` for a `.control` … `.endc` text whose only analysis command is
  `noise`, `sens`, `disto`, `tf` or `pz` (one assertion each), and stays `false` for a control
  section with only `let` and `print` (R6)
- [X] T005 In `crates/rigelspice-core/src/check.rs` add `noise`, `sens`, `disto`, `tf` and `pz` to
  `CONTROL_COMMANDS`. T004 passes (depends on T004)
- [X] T006 Create `crates/rigelspice-core/tests/common/example_rules.rs` with
  `pub fn check_examples(root: &Path) -> Vec<String>` returning one message
  `<relative path>: E<n>: <what>` per broken rule, for every `.cir` file below `root`, recursively:
  E1 `document::io::load` succeeds with no warnings, no import report, at least one component and
  one wire; E2 `document::format::to_text` of the loaded schematic equals the file text; E3
  `netlist::generate` succeeds and `check::check` (with
  `Connectivity::build(s, &text_tokens(s))`) returns nothing; E4 a text painting has a line
  `Source: Qucs-S examples/ngspice/<path>`; E5 the title is not empty or `untitled` and at least
  one other text painting is not empty; E6 exactly one `.control` and one `.endc`, in the same text
  block, whose last command is `quit`; E7 no line of that section starts with `write`, `wrdata`,
  `reset` or `shell`, equals `destroy all`, or contains `>`; E8 no `.include` or `.lib` line, and no
  `/home/` or `C:\` anywhere; E9 no text block line over 90 characters; E10 every file line that is
  not a `*@rigel {"p"` or `*@rigel {"pd"` annotation is printable ASCII or tab; and a message for
  any file under `root` that is neither `.cir` nor the top-level `README.md`
- [X] T007 Create `crates/rigelspice-core/tests/examples.rs`, including T006 with
  `#[path = "common/example_rules.rs"]`: one test that `check_examples` on
  `<CARGO_MANIFEST_DIR>/../../examples` returns nothing (printing all messages) and that at least
  one example exists; and one test per rule E1–E10 that writes a small valid example into a
  `TempDir` (from `tests/common`), breaks that rule only, and asserts a message naming the file and
  the rule. The rule tests pass; the repository test fails until T012 (depends on T006)
- [X] T008 Create `crates/rigelspice-core/tests/examples_sim.rs`
  (`#![cfg(feature = "ngspice-tests")]`) and
  `crates/rigelspice-core/tests/data/examples/checkpoints.json` (`[]`; entries have the fields of
  [data-model.md](data-model.md) "Checkpoint"; state in the test's module comment that expected
  values come from ngspice-47 runs of Qucs-S 26.1.1 netlists). For every example under
  `examples/`: E12 run
  `netlist::generate(..).text()` through `NgspiceSimulator` with `working_dir_hint` set to a fresh
  `TempDir`, succeed within 30 s, and assert the directory stays empty; E13 `ngspice -b <file>` in
  a `TempDir` exits 0; E14 no line of either output satisfies `LogLine::is_error` or contains
  (ignoring case) `no such`, `aborted` or `not available`; E15 each checkpoint passes with
  `|actual − expected| ≤ max(0.01 · |expected|, floor)`, using magnitude for complex data,
  `measure::interpolate` for `at`, `measure::amplitude` for `min`, `max` and `peak_to_peak`, and
  `measure::timing` for `frequency`. Collect all failures and report each with the file name.
  Unit-test the comparison and measure selection on hand-built data in the same file
- [X] T009 [P] Create `tests/examples_layout.rs` (E11): for every example, build boxes for
  components (`rigelspice::ui::canvas::symbols::{symbol_half_extent, symbol_center}`), text blocks
  (`text_block_size`) and text paintings (`rigelspice_core::painting` `bounds` with the
  application's `FontMetrics` on an `egui::Context`, divided by `UNITS_PER_GRID`; make
  `FontMetrics` public in `src/ui/painting/mod.rs` if needed), and fail, naming file and items, when
  a component box overlaps another component, a text block or a text painting by more than 0.05
  grid units, or a text block overlaps a text painting. With the `render-tests` feature and
  `RIGELSPICE_RENDER_EXAMPLES=1`, also open each example in the application (harness as in
  `tests/manual_screenshots.rs`, dark theme, 1600 × 1200, fitted to view) and write
  `target/example-renders/<path with - for />.png`. Add a unit test with two overlapping components
- [X] T010 [P] Create the one-time converter `target/qucs-port/tool/` (not committed): a binary
  `qucs-port` with its own `Cargo.toml` containing an empty `[workspace]` table and a path
  dependency on `crates/rigelspice-core`. Commands: **convert** `<sch> <netlist> <out>`: read
  element lines of the netlist with `netlist::elements::parse_element` (drop `AREA=1` and
  `AREA=1.0`; `.model` lines give external model names and a wrapped text block); read the
  `<Components>`, `<Wires>` and `<Paintings>` sections of the `.sch`
  (`../qucs_s/qucs/schematic_file.cpp`; component line
  `<Type Name flags x y tx ty mirrorX rotation "value" shown …>`, active when `flags & 3 == 1`);
  grid = Qucs coordinate / 10, painting units = Qucs coordinate, both shifted to positive values;
  Qucs pin positions come from `Ports.append` in `../qucs_s/qucs/components/<part>.cpp`, mirrored
  in y when `mirrorX` is 1, then turned `(x, y) → (y, −x)` per rotation step relative to the
  part's initial rotation (`Component::load` and `rotate` in `component.cpp`); the netlist node of
  each pin follows the part's `spice_netlist` order; choose the `Orientation` that best matches the
  pins and add stub wires from each RigelSpice terminal to its Qucs pin; copy wires and wire or
  node labels; keep text, line, arrow, rectangle and ellipse paintings (black becomes the theme
  color); finally compare elements and values and require a one-to-one mapping between the nodes of
  `netlist::generate` and of the Qucs netlist, listing mismatches. **resave** `<file>`: load and
  save. **values** `<raw> [signal] [x]`: print plots and signals of a raw file with
  `sim::rawfile::read_raw`, and value, minimum, maximum, peak-to-peak and frequency (depends on
  T001)

**Checkpoint**: checks and converter ready; porting can start.

---

## Phase 3: User Story 1 - Open an Example and Simulate It (Priority: P1) 🎯 MVP

**Goal**: working examples that open as readable schematics and simulate without editing.

**Independent Test**: open `examples/general-electronics/schmitt-trigger.cir` with **File → Open**,
run it, and see the described switching with no warning; the three example tests pass.

### Tests for User Story 1

- [X] T011 [US1] In `tests/examples_layout.rs` add a failing journey test using `tests/common`:
  open `examples/general-electronics/schmitt-trigger.cir` through `RigelApp::open_path` with the
  fake simulator and dialogs; no dialog appears; run; no warning dialog appears and the netlist
  given to the simulator contains `.control` (depends on T009)

### First slice: one per category

Each task follows the porting procedure.

- [X] T012 [US1] Port `General Electronics/schmitt.sch` →
  `general-electronics/schmitt-trigger.cir` (transient). T011 passes (depends on T002, T003, T007,
  T008, T009, T010)
- [X] T013 [US1] Port `B-Sources/B-sources_updated.sch` →
  `b-sources/analog-multiplier-voltage-and-current.cir` (behavioral sources, transient)
- [X] T014 [US1] Port `Devices/charac.sch` → `devices/bjt-characteristics.cir` (DC sweep with
  steps; current probe as a 0 V source)
- [X] T015 [US1] Port `General Electronics/Active Filters/active_bp.sch` →
  `general-electronics/active-filters/active-bandpass.cir` (AC; ideal op-amp with the original
  gain, very high input and very low output resistance, since the output stays inside the limits,
  R3)
- [X] T016 [US1] Port `General Electronics/RC_filter_FFT.sch` →
  `general-electronics/rc-filter-fft.cir` (transient and FFT post-processing)
- [X] T017 [US1] Port `NGspice features/par_sweep_test.sch` →
  `ngspice-features/parameter-sweep.cir` (AC sweep of a resistor, then transient)
- [X] T018 [US1] Port `Power Electronics/preregulator.sch` → `power-electronics/preregulator.cir`
  (DC sweep)
- [X] T019 [US1] Port `RF/Miscellaneous/RCL_resonance.sch` →
  `rf/miscellaneous/rcl-resonance.cir` (AC, transient, equations)
- [X] T020 [US1] Validate the slice: run `cargo run --release` and quickstart manual scenarios 1–3
  and 6 with the eight examples in `examples/`, compare the rendered pictures with the arrangement of the originals
  (FR-004), and fix the converter, the procedure or the checks where they fell short. Report to the
  maintainer before porting the rest (depends on T012–T019)

### Remaining examples

Each task follows the porting procedure for every listed pair.

- [X] T021 [US1] Port `B-Sources/B-sources.sch` → `b-sources/analog-multiplier.cir` and
  `B-Sources/B-source_Tunnel_Diode.sch` → `b-sources/tunnel-diode-b-source.cir`
- [X] T022 [US1] Port from `Devices/` into `devices/`: `BJT_TEMPER_swp.sch` →
  `bjt-temper-sweep.cir`, `BJT_T_swp.sch` → `bjt-temperature-sweep.cir`, `BJT_dc.sch` →
  `bjt-dc-curves.cir`, `gyrator.sch` → `bjt-gyrator.cir`
- [X] T023 [US1] Port from `Devices/` into `devices/`: `CV_curve.sch` → `diode-cv-curve.cir`
  (custom script), `diode.sch` → `diode-sweep.cir`, `diode_dblswp_qucs.sch` →
  `diode-double-sweep.cir`
- [X] T024 [US1] Port from `General Electronics/` into `general-electronics/`:
  `2N3904_follower.sch` → `2n3904-follower.cir`, `DAC_out.sch` → `dac-output-filter.cir` (voltage
  probes become labels and differences; op-amp as in T015), `Active Filters/notch.sch` →
  `active-filters/notch-filter.cir` (op-amps as in T015)
- [X] T025 [US1] Port `General Electronics/Audio Amplifiers/audio_amp.sch` →
  `general-electronics/audio-amplifiers/audio-amplifier.cir` and `audio_amp_thd.sch` →
  `general-electronics/audio-amplifiers/audio-amplifier-thd.cir` (83 parts; `Eqn2` is inactive;
  the Fourier result appears in the output log and the description says so)
- [X] T026 [US1] Port from `General Electronics/Waveform Generation/` into
  `general-electronics/waveform-generation/`: `Current_Source_Generator.sch` →
  `current-source-generator.cir`, `Triangle_Wave_Generator.sch` → `triangle-wave-generator.cir`,
  `sawtooth-3.sch` → `sawtooth-transistor.cir`; and `General Electronics/chargepump.sch` →
  `general-electronics/charge-pump.cir`
- [X] T027 [US1] Repair or list `General Electronics/Waveform Generation/sawtooth-2.sch` →
  `general-electronics/waveform-generation/sawtooth-opamp.cir`: op-amps as behavioral sources with
  the Qucs-S limiting expression (R3). It fails with "time step too small"; only solver options or
  analysis step settings may be changed, and the change is recorded as a difference. Without a
  working setting, add it to **Not ported** as `Does not simulate:`
- [X] T028 [US1] Port from `NGspice features/` into `ngspice-features/`: `nutmeg_script.sch` →
  `nutmeg-script.cir` (rewrite its script without file output) and `sensitivityACandDC.sch` →
  `sensitivity-ac-and-dc.cir`
- [X] T029 [US1] Port from `RF/Amplifiers/Q2N2222A/` into `rf/amplifiers/q2n2222a/`: `BJT.sch` →
  `bjt-amplifier.cir`, `BJT-swp.sch` → `bjt-load-sweep.cir`, `BJT-four.sch` → `bjt-fourier.cir`,
  `BJT-noise.sch` → `bjt-noise.cir` (20 sweep steps overlaid; integrated noise values printed to
  the log)
- [X] T030 [US1] Port from `RF/Amplifiers/` into `rf/amplifiers/`: `Signetics_NE520.sch` →
  `ne520-amplifier.cir`, `selective_amp.sch` → `selective-amplifier.cir`
- [X] T031 [US1] Repair or list `RF/Amplifiers/Distortion simulations/Distortion.sch` →
  `rf/amplifiers/distortion-simulations/distortion.cir`: write the script so that each `disto`
  result is read from the plot ngspice actually creates, with the original frequencies and ratios;
  record the change. If that is impossible, list it as `Does not simulate:`
- [X] T032 [US1] Port into `rf/`: `RF/Frequency Multipliers/X2_100_Bipolar.sch` →
  `frequency-multipliers/x2-100mhz-bipolar.cir`,
  `RF/Miscellaneous/Group Delay Simulations/groupdelay_ac.sch` →
  `miscellaneous/group-delay-simulations/group-delay-ac.cir`,
  `RF/Mixers/single_balanced_CMOS_FFT.sch` → `mixers/single-balanced-cmos-fft.cir`,
  `RF/Mixers/single_balanced_CMOS_TRAN.sch` → `mixers/single-balanced-cmos-transient.cir`
- [X] T033 [US1] Port from `RF/Oscillators/` into `rf/oscillators/`: `BJT_Phase_Shift_Osc.sch` →
  `bjt-phase-shift-oscillator.cir`, `XTAL_colpitts.sch` → `crystal-colpitts-oscillator.cir`,
  `colpitts_base.sch` → `colpitts-common-base.cir`, `lc_osc.sch` → `lc-oscillator.cir`,
  `rf_osci.sch` → `rf-oscillator.cir`
- [X] T034 [US1] Port from `RF/Power Detector/` into `rf/power-detector/`: `VoltageDoubler.sch` →
  `voltage-doubler.cir`, `multiplier.sch` → `voltage-multiplier.cir`

**Checkpoint**: all 47 candidates are ported or listed with a reason; the example tests pass.

---

## Phase 4: User Story 2 - Find the Right Example (Priority: P2)

**Goal**: an index that leads to every example and explains every omission.

**Independent Test**: from `examples/README.md`, find a rectifier or an oscillator in under a
minute, and the reason why `RF/Mixers/gilbert.sch` is absent.

### Tests for User Story 2

- [X] T035 [US2] In `crates/rigelspice-core/tests/common/example_rules.rs` add
  `pub fn check_index(root: &Path) -> Vec<String>` that reads the two Markdown tables of
  `<root>/README.md` by splitting rows at `|`: I1 every `.cir` file has exactly one **Ported** row
  and every row's linked file exists; I2 both tables together hold 109 different sources; I3 a
  row's source equals the source line in its file; I4 every reason begins with `Missing part:`,
  `No simulation:`, `Does not simulate:` or `License:`; and every description, analysis and
  differences cell is non-empty. In `crates/rigelspice-core/tests/examples.rs` add the repository
  test and one test per rule on a small temporary index. The repository test fails

### Implementation for User Story 2

- [X] T036 [US2] Complete the **Not ported** table of `examples/README.md` from the "Missing a part"
  and "No simulation of its own" tables of [source-inventory.md](source-inventory.md), after
  checking each source's parts in its `.sch` file; keep rows added by porting tasks (depends on
  T021–T034)
- [X] T037 [US2] Review `examples/README.md`: sort both tables by source folder, write each
  description so that the topic words (rectifier, amplifier, filter, oscillator, mixer, sweep,
  noise, FFT) appear where they apply, state every difference (FR-007), and add a short list of the
  categories with links above the **Ported** table; also list the missing parts, with their number
  of affected examples, under `## Candidates for later features`. T035 passes (depends on T035,
  T036)

**Checkpoint**: all 109 sources are accounted for (SC-004).

---

## Phase 5: User Story 3 - Examples Stay Working (Priority: P3)

**Goal**: any broken or unlisted example is reported by name.

**Independent Test**: delete a wire line from one example, run the checks, and see that file
reported.

### Tests for User Story 3

- [X] T038 [US3] In `crates/rigelspice-core/tests/examples_sim.rs` add the I5 test: every example
  has at least one checkpoint and every checkpoint names an existing example
- [X] T039 [US3] In `crates/rigelspice-core/tests/examples.rs` add damage tests that copy
  `examples/` into a `TempDir` and check that `check_examples` or `check_index` names the affected
  file after: removing one `*@rigel {"w":` line; adding an unlisted `.cir` file; deleting a listed
  file. In `examples_sim.rs`, factor the per-example check into a function and add tests that it
  reports the file name for a copy with a misspelled analysis command and for a checkpoint with a
  wrong expected value (depends on T037)

**Checkpoint**: all three stories work.

---

## Phase 6: Manual and Visual Identity (required for every feature)

- [X] T040 Create `docs/manual/example-circuits.md` (where `examples/` is, the index, opening and
  running an example, reading sweep signals such as `ic_20u`, restoring a changed file) with a link
  back to `README.md` and one image with alternative text; add the scene `example-circuit` to
  `tests/manual_screenshots.rs` that opens `examples/general-electronics/schmitt-trigger.cir`, runs
  it and captures the window; link the page from `docs/manual/README.md` and set its version to
  `Describes RigelSpice 0.3.2` (or the current version); add an **Examples** section to `README.md`
  linking `examples/README.md` and the page. Regenerate only that picture
  (`RIGELSPICE_UPDATE_ASSETS=1 cargo test --features render-tests --test manual_screenshots example_circuit`),
  review it, and make `cargo test --test manual` pass
- [X] T041 Review `assets/identity/` icon and thumbnail against the feature, change them only if it
  makes them inaccurate or incomplete, and record the outcome with the date in `plan.md`; if
  `assets/identity/thumbnail.png` changed, tell the maintainer to publish it in the GitHub
  repository settings

---

## Phase 7: Polish & Cross-Cutting Concerns

- [X] T042 Run `cargo fmt --all --check`,
  `cargo clippy --all-targets --all-features -- -D warnings` and `cargo test --all-features`; all
  pass and `git status examples/` shows no file created by the tests
- [X] T043 Run every section of [quickstart.md](quickstart.md); confirm each example finishes in
  under 30 s (SC-006), then update the counts in `research.md` and `plan.md` to the delivered
  numbers and set the status of `spec.md` to reflect completion

---

## Dependencies & Execution Order

- **Setup** (T001–T003) first.
- **Foundational** (T004–T010) blocks all stories. T006 precedes T007 and T008.
- **US1** (T011–T034): T012 needs T007–T010. T013–T019 follow T012. T020 gates T021–T034.
- **US2** (T035–T037) needs the porting of US1 to be complete for 109 sources; its test (T035) can
  be written any time after T006.
- **US3** (T038–T039) needs the index of US2 for T039; T038 only needs US1.
- **Manual and identity** (T040–T041) need T012; **polish** (T042–T043) is last.

## Parallel Opportunities

- T003, T009 and T010 touch separate places and can run in parallel after T001; T004–T005 are
  independent of them.
- T035 can be written while examples are being ported.
- Porting tasks share `examples/README.md` and `checkpoints.json`, so they run one after another.
  With several workers, each ports its files and one person merges those two files.

## Parallel Example: Foundational

```text
Task: "T009 Create the layout test in tests/examples_layout.rs"
Task: "T010 Create the converter in target/qucs-port/tool/"
Task: "T004–T005 Fix has_analysis in crates/rigelspice-core/src/check.rs"
```

## Implementation Strategy

### MVP First (User Story 1, first slice)

1. Setup and Foundational (T001–T010).
2. T011–T020: eight examples, one or more per category, validated in the application.
3. Stop for the maintainer's review. These eight with their index rows are already usable.

### Incremental Delivery

1. Remaining examples by task, each leaving the checks passing.
2. The complete index (US2), then the protection against damage (US3).
3. Manual, identity review and final validation before merging.

## Notes

- The repository tests of T007 and T035 stay failing until T012 and T037; commit only with all
  gates passing, so the first possible commit of the checks is after T012, and the index test is
  committed with T037.
- A porting task is done only when step 10 of the procedure passes for all its files.
