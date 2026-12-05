# Tasks: Ammeters in the Ported Examples

**Input**: [plan.md](plan.md), [spec.md](spec.md), [research.md](research.md), [data-model.md](data-model.md), [contracts/examples.md](contracts/examples.md), [quickstart.md](quickstart.md)

Run cargo with `-j 4`. Names and rules A1 to A5 are in the contract.

**Conversion of one source** (used by T003 to T008), for source `S a b DC 0` and label `L`:

1. First `*@rigel` line: `"version":5`.
2. Placement `"c":"S"`: set `"c":"L"`, add `"k":"ammeter"` after `"c"`, set `rot` to `(rot+90) mod 360`.
   Keep `at` and `mir`. Change no wire.
3. Element line: `VL a b DC 0`, nodes in the same order.
4. In `.control` scripts, replace `i(s)` with `i(vl)`; result names such as `ic_20u` stay.

## Phase 1: Setup

- [X] T001 Save the netlist and ngspice-test baseline before editing: copy the 17 files listed in contracts/examples.md to the session scratchpad, and run `cargo test -j 4 -p rigelspice-core --features ngspice-tests --test examples_sim` (record any existing failure)

## Phase 2: Foundational

- [X] T002 Add a failing test for rules A1 and A2 in `crates/rigelspice-core/tests/examples.rs`: a table of the 17 files with their ammeter labels from contracts/examples.md; load each, assert its ammeter labels equal the table and no voltage source is only `DC 0` (except `V3` of distortion)

## Phase 3: User Story 1 - See the meter on the drawing (P1) 🎯 MVP

**Goal**: ammeters replace the sources and every result is unchanged.
**Independent test**: T002 and the simulation tests pass.

- [X] T003 [P] [US1] Convert `VPr1` → `AM1` in `examples/b-sources/tunnel-diode-b-source.cir`, `examples/passive-circuits/wheatstone-bridge.cir` (there `V2` → `AM1`), `examples/rf/miscellaneous/rcl-resonance.cir` and `examples/ngspice-features/parameter-sweep.cir`
- [X] T004 [P] [US1] Convert `VPr1` → `AM1` in `examples/devices/`: `bjt-dc-curves.cir`, `bjt-temperature-sweep.cir`, `bjt-temper-sweep.cir`, `diode-sweep.cir`, `diode-double-sweep.cir`
- [X] T005 [P] [US1] Convert `VIc` → `Ic` in `examples/devices/bjt-characteristics.cir`
- [X] T006 [P] [US1] Convert `VPr1` → `AM1`, `VPr3` → `AM2`, `VPr4` → `AM3` in `examples/general-electronics/2n3904-follower.cir`
- [X] T007 [P] [US1] Convert `VNeg` → `Neg`, `VPos` → `Pos` in `examples/general-electronics/dac-output-filter.cir`
- [X] T008 [P] [US1] Convert `VPr1` → `AM1` in `examples/rf/amplifiers/distortion-simulations/distortion.cir` and `examples/rf/amplifiers/q2n2222a/`: `bjt-fourier.cir`, `bjt-noise.cir`, `bjt-load-sweep.cir`, `bjt-amplifier.cir`
- [X] T009 [US1] In `crates/rigelspice-core/tests/data/examples/checkpoints.json`, for the converted examples only, rename `signal` `i(vpr1)` → `i(vam1)` and Wheatstone `i(v2)` → `i(vam1)`; keep `i(vic)`, `origin` and all values
- [X] T010 [US1] Compare each converted file with its T001 copy: generated netlists differ only in the renamed element lines and script names, and load → save reproduces the file
- [X] T011 [US1] Run `cargo test -j 4 -p rigelspice-core --features ngspice-tests --test examples --test examples_sim`

## Phase 4: User Story 2 - Read the current under the meter's name (P2)

**Goal**: texts and the index use the new names.
**Independent test**: T012 passes and no text names a removed source.

- [X] T012 [US2] Add a failing test for rule A3 in `crates/rigelspice-core/tests/examples.rs`: every `i(x)` in a drawing text of the 17 files, where `x` is not another element of the circuit, equals a signal in the netlist's `meters`; no text contains `i(vpr`, `i(vic)` or `i(v2)`
- [X] T013 [US2] Replace `i(vpr1)` with `i(am1)` in the drawing texts of `examples/b-sources/tunnel-diode-b-source.cir`, `examples/devices/bjt-temper-sweep.cir`, `bjt-temperature-sweep.cir`, `diode-sweep.cir`; in `examples/passive-circuits/wheatstone-bridge.cir` write "the ammeter AM1" and `i(am1)`; in `examples/rf/amplifiers/q2n2222a/bjt-amplifier.cir` change "Current probes usage" to "Ammeter usage"
- [X] T014 [US2] In `examples/README.md`, remove "the current probe is a 0 V source" (and plural forms, and "An ammeter is a voltage source of 0 V" for Wheatstone) from the Differences column of the 17 rows, keeping the other differences and leaving no empty fragment

## Phase 5: Polish

- [X] T015 [P] Add one sentence to `docs/manual/example-circuits.md`: examples that measure a current use an ammeter, with a link to `meters.md`
- [X] T016 [P] Set version 0.5.4 in `Cargo.toml` (all workspace crates) and update `Cargo.lock`
- [X] T017 Review icon and thumbnail (no change expected) and record the outcome in `specs/022-example-ammeters/plan.md`
- [X] T018 Run `cargo test -j 4 --test examples_layout`, then with `RIGELSPICE_RENDER_EXAMPLES=1 --features render-tests`; inspect the 17 pictures in `target/example-renders/` for symbols or labels over wires and texts, and fix them (spec FR-006)
- [ ] T019 Run the constitution gates: `cargo fmt --all --check`, `cargo clippy -j 4 --all-targets --all-features -- -D warnings`, `cargo test -j 4 --all-features`, `cargo test -j 4 --release --workspace --all-features -- --include-ignored`

## Dependencies

T001 → T002 → T003–T008 → T009–T011 → T012 → T013, T014 → T015–T018 → T019.
US2 depends on US1, since the names come from the converted files.

## Parallel Opportunities

T003–T008 edit different files. T015 and T016 are independent. US2 has none worth splitting.

## Implementation Strategy

US1 alone gives working examples with ammeters (MVP), but its texts still name the old signals, so
ship it together with US2.

## Implementation Notes (2026-12-04)

- FR-009 was added during T010: naming a meter's element in a script renamed it. Fixed in
  `netlist/names.rs` and `netlist/writer.rs`, with two regression tests.
- T014: rows left without differences read "None", as rule I1 forbids an empty cell.
- T017: icon and thumbnail reviewed, no change.
- T019 is open: format, Clippy and debug tests pass. In release, all pass except
  `measuring_a_million_points_is_fast` and `the_signal_list_keeps_60_fps_with_1000_signals`,
  which fail the same way on the previous commit on this machine (CPU governor `powersave`).
