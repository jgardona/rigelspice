# Tasks: Missing Parts and Part Shortcuts

**Input**: Design documents from `/specs/024-missing-parts/` (plan.md, spec.md, research.md,
data-model.md, contracts/, quickstart.md)

**Tests**: required by constitution Principle V. Write each story's tests first and see them fail.

**Paths**: `core/` below means `crates/rigelspice-core/`. Run every compile and test capped, in the
background, without editing sources meanwhile (the machine has 16 GiB and an uncapped run got the
editor killed):

```sh
systemd-run --user --scope --quiet -p MemoryMax=4G -p MemorySwapMax=512M -p OOMPolicy=continue \
    env CARGO_BUILD_JOBS=2 RUST_TEST_THREADS=4 nice -n 10 cargo test --all-features
```

Every commit needs the four gates of the constitution and the version increment (this feature
ends at `0.6.0`, see T058) with `Cargo.lock` in the same commit. `ngspice` tests use the feature
`ngspice-tests`.

## Phase 1: Setup

- [X] T001 [P] Add a test circuit per family in `core/tests/data/missing_parts/`: `transformer.cir` (10 V 1 kHz source, ratio 2, 1 kΩ load), `symmetric.cir`, `mutual.cir` (l1 = l2 = 10m, k = 0.99), `jfet.cir` (drain supply, swept gate), `line.cir` (50 Ω source, 3 m line, 50 Ω load), written by hand, each with a header comment naming the expected value and its source (analytical formula) — replaced: the test circuits are built in code in `core/tests/missing_parts*.rs`
- [X] T002 [P] Record the Qucs-S sources in `core/library/NOTICE.md` (a new section "Ideal transformer subcircuit": file `xfmr.cir`, GPL-2.0-or-later, used in `core/src/netlist/writer.rs`)

## Phase 2: Foundational (blocks all stories)

**Purpose**: the eight new kinds exist everywhere the compiler requires, with no behavior yet.

- [X] T003 Create `core/src/schematic/component/magnetic.rs` with `TransformerParams { ratio }`, `SymTransformerParams { ratio1, ratio2 }`, `MutualParams { l1, l2, k }`, `Mutual3Params { l1, l2, l3, k12, k13, k23 }` through `param_struct!`; defaults from data-model.md: ratio `1`, ratio1 `1`, ratio2 `1`, inductances `1m`, couplings `0.9`, all required, each description naming its unit; export in `core/src/schematic/component/mod.rs`
- [X] T004 [P] Create `core/src/schematic/component/line.rs` with `LineParams { z, length, alpha, temp }` through `param_struct!`; defaults `50`, `1m`, `0`, `26.85`; `z` and `length` required; `length` described as "length in meters"
- [X] T005 [P] Add `JfetParams` to `core/src/schematic/component/semiconductor.rs` with keys `vto` (default `-2`), `beta` (`100u`), `lambda` (`0`), `rd` (`0`), `rs` (`0`), `is` (`10f`), `cgs` (`0`), `cgd` (`0`), `pb` (`1`), `fc` (`0.5`) and instance `area` (`1`); a `JfetParams::p_channel()` with `vto` `2`; export it — done without the `area` instance field (see data-model.md)
- [X] T006 Add the kinds `Transformer`, `SymmetricTransformer`, `MutualInductors`, `MutualInductors3`, `Njfet`, `Pjfet`, `TransmissionLine`, `TransmissionLine4` to `ComponentKind` in `core/src/schematic/component/mod.rs`: `ALL` grows to 43 in panel order; `letter()` (`X`, `X`, `K`, `K`, `J`, `J`, `T`, `T`); `prefix()`; `display_name()` as in data-model.md; the `ComponentParams` variants, `defaults()`, terminal tables with the names and order of data-model.md (grid points chosen per research R9, all distinct); fix every exhaustive match in `core/src/` and `src/` with placeholders that do not panic, and extend `every_kind_supports_every_edit` in `core/src/schematic/edit.rs` (it iterates `ALL`, so it must pass for all 43)
- [X] T007 [P] Add `Njf` and `Pjf` to `PartSymbol` in `core/src/schematic/component/library_part.rs` with pins `d`, `g`, `s`; `ComponentKind::part_symbol()` returns them for the JFET kinds so the popup offers library parts and external model names
- [X] T008 [P] Draw placeholder symbols (a box with the kind's name) for the eight kinds in `src/ui/canvas/symbols/mod.rs` and give them slots in `src/ui/component_bar.rs`: `Passives` positions 4 to 7 for the transformers and mutual inductors and 8 and 9 for the lines, `Semiconductors` positions 8 and 9 for the JFETs; every item gets an icon in `src/ui/icons.rs` (a small drawing, both themes)

**Checkpoint**: `cargo test --all-features` passes with the eight kinds placeable, wirable and editable, no netlist yet.

## Phase 3: User Story 1 - Transformer or Coupled Inductors (P1) 🎯 MVP

**Goal**: place, wire, set values, simulate transformers and mutual inductors.

**Independent Test**: quickstart scenario 1.

### Tests

- [X] T009 [P] [US1] Netlist tests in `core/tests/missing_parts_netlist.rs`: exact lines of `contracts/netlist-lines.md` for `Transformer`, `SymmetricTransformer`, `MutualInductors` and `MutualInductors3`; the `rigel_xfmr` subcircuit appears once for any number of transformers and not at all without one; a `K` line is omitted when its coupling is zero
- [X] T010 [P] [US1] ngspice tests (feature `ngspice-tests`) in `core/tests/missing_parts_sim.rs`: ratio 2 gives a secondary peak of 5 V within 1 % (source: analytical, secondary = primary / ratio); symmetric transformer halves follow their own ratios; mutual inductors with k = 0.99 give a secondary peak near `k·√(l2/l1)` times the primary within 2 %, and k = 0 gives none; an operating-point and an AC run both work for the transformer (FR-006); confirm ngspice 47 accepts the `K` coupling range from research R3
- [X] T011 [P] [US1] Import and file tests in `core/tests/missing_parts_roundtrip.rs`: write, parse and compare each of the four parts including parameters; file version 7 only when one is present, old files unchanged; a hand-written `K` line stays text; a version 6 build message for a version 7 file (`contracts/circuit-file.md`)
- [X] T012 [P] [US1] Check tests in `core/src/check.rs` (`#[cfg(test)]`): "ratio, ratio1, ratio2, l1, l2, l3 must be greater than zero"; "k, k12, k13, k23 must be from 0 to 1 inclusive"; each message names the part and the parameter (SC-006); a transformer with a floating secondary is reported as for other parts
- [X] T013 [P] [US1] Dialog and edit tests in `tests/missing_parts_transformers.rs`: panel offers the four items with tooltips; popup shows names, units and defaults; ratio edit is one undo step; place, rotate, mirror, copy, delete, undo, redo keep parameters (FR-002)

### Core

- [X] T014 [US1] Create `core/src/netlist/elements/magnetic.rs` and use it from `core/src/netlist/writer.rs`: write the lines of `contracts/netlist-lines.md` for the four parts, names derived from the designator (`L<name>_1`, `K<name>_12`), the once-only `rigel_xfmr` subcircuit with its header comment citing `xfmr.cir`; node order exactly as the contract
- [X] T015 [US1] Import in `core/src/netlist/elements/magnetic.rs`, `core/src/netlist/elements/mod.rs` and `core/src/netlist/import.rs`: recognize the lines through the `k` hint (`transformer`, `symtransformer`, `mutual2`, `mutual3`), consume the helper lines and the subcircuit, keep any other `K` line as text (research R7)
- [X] T016 [US1] File format in `core/src/document/format.rs` and `core/src/document/part_format.rs`: the `k` values of `contracts/circuit-file.md`, `FORMAT_VERSION = 7` written only when one of the new parts is present
- [X] T017 [US1] Checks in `core/src/check.rs` for the ranges of T012 and the designator-collision rule: derived inductor and coupling names must not clash with existing designators

### Interface

- [X] T018 [P] [US1] Draw the symbols in `src/ui/canvas/symbols/magnetic.rs` (ideal transformer, symmetric transformer, two and three mutual inductors, with polarity dots) translated from `../qucs_s/qucs/components/{transformer,symtrafo,mutual,mutual2}.cpp`, naming those files in comments; wire into `src/ui/canvas/symbols/mod.rs`, replacing the T008 placeholders
- [X] T019 [US1] Popups in `src/ui/param_dialog.rs` for the four parameter sets with unit labels, inline validation of T012 ranges, and values that may be names or `{…}` expressions

**Checkpoint**: T009–T013 pass; quickstart scenario 1 works by hand.

## Phase 4: User Story 2 - JFET (P2)

**Goal**: n- and p-channel JFETs with built-in, external and library models.

**Independent Test**: quickstart scenario 2.

### Tests

- [X] T020 [P] [US2] Netlist tests in `core/tests/missing_parts_netlist.rs`: `J<name> d g s <name>_model area` and `.model … NJF|PJF (…)` for a built-in model, device line only for an external model name, the library form for a library part
- [X] T021 [P] [US2] ngspice test in `core/tests/missing_parts_sim.rs`: a `.dc` sweep of an n-channel JFET in saturation gives `id = beta·(vgs−vto)²` within 2 % for three gate voltages (source: Shichman–Hodges model as written in the ngspice manual); the p-channel mirrors it
- [X] T022 [P] [US2] Import and file tests in `core/tests/missing_parts_roundtrip.rs`: a `J` line with a `.model NJF` is read as an n-channel JFET with its parameters; round trip keeps parameters; `PJF` gives p-channel
- [X] T023 [P] [US2] Popup tests in `tests/missing_parts_jfet.rs`: the model choice offers Built-in, External and Library, the list shows only JFET parts (`PartSymbol::Njf`/`Pjf`), "Show model" opens the code

### Implementation

- [X] T024 [US2] Write JFET lines in `core/src/netlist/elements/device.rs` and `core/src/netlist/writer.rs`; import `J` lines and NJF/PJF models in `core/src/netlist/elements/device.rs` (`absorb_model`, `parse_device`) and `core/src/netlist/import.rs`
- [X] T025 [US2] File format `k` values `njfet`, `pjfet` in `core/src/document/part_format.rs`
- [X] T026 [P] [US2] Draw the n- and p-channel JFET in `src/ui/canvas/symbols/jfet.rs` from `../qucs_s/qucs/components/jfet.cpp`, drain up, source down, gate left; wire into `src/ui/canvas/symbols/mod.rs`
- [X] T027 [US2] Popup in `src/ui/param_dialog.rs`: built-in model fields of `JfetParams` with units, `area` as instance field, model source choice as for MOSFETs
- [ ] T028 [US2] Add the `JFETs` library to the generator in `core/examples/model_library/` (symbols `Njf`, `Pjf`, pins `d g s`), run it as `docs/maintaining.md` describes, add the generated JSON to `core/library/`, update `core/library/EXCLUDED.md` and `NOTICE.md`; if a family does not convert cleanly, leave it excluded with its reason and state that in the manual (research R4) — NOT DONE: the JFET library needs the generator run with Qucs-S (deferred)
- [ ] T029 [P] [US2] Library tests in `tests/model_library.rs`: the JFET list is non-empty (if T028 added parts), opens, and a chosen part simulates — NOT DONE: depends on T028

**Checkpoint**: T020–T023 and T029 pass.

## Phase 5: User Story 4 - One-Key Placement (P2)

**Goal**: `R C L G D Q M J T V I` attach parts; `N`, `Ctrl+R`, `Ctrl+M` replace the old keys.

**Independent Test**: quickstart scenario 4.

### Tests

- [X] T030 [P] [US4] Unit tests of the pure table in `src/ui/part_keys.rs` (`#[cfg(test)]`): every row of data-model.md "Kind families for the keys"; first press attaches the first member; pressing again cycles and wraps; a key of another family replaces; a one-member family keeps it; `next` ignores modifiers
- [X] T031 [P] [US4] Key-event tests in `tests/part_keys.rs` with the harness of `tests/common`: `R` then two clicks places two resistors and `Esc` stops; each key attaches the kind of `contracts/keyboard-shortcuts.md`; repeated key cycles; keys do nothing while a text field, a text block or any dialog has focus; with `Ctrl`, `Alt` or `Meta` held nothing is attached; a key during wire, label and painting tools ends them without losing work then attaches; `Ctrl+R` rotates the attached part and the selection; `N` chooses Node Label; `Ctrl+M` mirrors; `W`, `F`, `Esc` unchanged; cycling adds nothing to the undo history
- [X] T032 [P] [US4] Update the existing shortcut tests that expect `R`, `L`, `M` in `tests/menus.rs`, `tests/editing.rs` and `src/ui/menu.rs` (`shortcuts_are_written_as_in_the_menus`) to the new keys; add a test that no unmodified key appears twice in the table (SC-008)
- [X] T033 [P] [US4] Tooltip tests in `tests/component_panel.rs`: items with a key show it, as `Resistor (R)`; the `Node Label` tooltip shows `N`

### Implementation

- [X] T034 [US4] Create `src/ui/part_keys.rs` (export in `src/ui/mod.rs`): `KEY_FAMILIES` table and `next(key, attached) -> Option<ComponentKind>` exactly as data-model.md; no egui types in the logic
- [X] T035 [US4] In `src/ui/menu.rs` add part keys to `SCHEMATIC`, add `Command::AttachPart(ComponentKind)`, change `Rotate` to `Ctrl+R` only, `Mirror` to `Ctrl+M`, and add `Command::LabelTool` on `N`; update menu entry texts ("Rotate" `Ctrl+R`, "Mirror" `Ctrl+M`) and `shortcut_texts`
- [X] T036 [US4] Handle the new commands in `src/app.rs`: `AttachPart` finishes the current tool as `cancel_tool` does, then calls `start_placing` with `next(...)` computed from the current tool; `LabelTool` selects `Tool::Label` (`src/ui/canvas/interaction.rs`)
- [X] T037 [US4] Show the keys: `PanelItem::shortcut` in `src/ui/component_bar.rs` returns the key of each kind (first of its family) and `N` for the label tool; show "Press R again for next" style hint in the status line text at `src/ui/canvas/interaction.rs` (`placing` message) when the family has more than one member

**Checkpoint**: T030–T033 pass.

## Phase 6: User Story 3 - Transmission Line (P3)

**Goal**: two- and four-terminal lossless lines with a stored loss value.

**Independent Test**: quickstart scenario 3.

### Tests

- [X] T038 [P] [US3] Netlist tests in `core/tests/missing_parts_netlist.rs`: exact `T` lines of the contract for both lines; `alpha` and `temp` never written
- [X] T039 [P] [US3] ngspice tests in `core/tests/missing_parts_sim.rs`: a 3 m line between matched 50 Ω ends delays the edge by 10.007 ns within 1 % (source: length / 299792458); a 100 Ω load reflects with coefficient 1/3 within 2 %; an AC run shows the phase of that length; for the four-terminal line a signal on the first pair arrives on the second pair (proves the pairing that differs from Qucs-S)
- [X] T040 [P] [US3] Check and file tests in `core/tests/missing_parts_roundtrip.rs` and `core/src/check.rs`: `z` and `length` must be greater than zero; a non-zero `alpha` gives the warning "the simulator treats the line as lossless"; `alpha` and `temp` survive save and reopen through the annotation keys of `contracts/circuit-file.md`
- [X] T041 [P] [US3] Dialog tests in `tests/missing_parts_lines.rs`: both items in the panel, popup fields with units, the loss note shown in the popup when `alpha` is not zero

### Implementation

- [X] T042 [US3] Write and import `T` lines in `core/src/netlist/elements/magnetic.rs` (or `device.rs`) and `core/src/netlist/writer.rs`; import only the exact shape `Z0=… TD={…/299792458}` or a numeric `TD`, convert `TD` back to a length, anything else stays text
- [X] T043 [US3] File format `k` values `tline`, `tline4` and annotation keys `alpha`, `temp` in `core/src/document/part_format.rs`
- [X] T044 [P] [US3] Draw both lines in `src/ui/canvas/symbols/line.rs` from `../qucs_s/qucs/components/{tline,tline_4port}.cpp`; wire into `src/ui/canvas/symbols/mod.rs`
- [X] T045 [US3] Popups in `src/ui/param_dialog.rs` for `LineParams` with the "length in meters" label and the loss note; warning wiring in `core/src/check.rs`

**Checkpoint**: T038–T041 pass.

## Phase 7: Polish and Cross-Cutting

- [X] T046 [P] Performance tests in `tests/missing_parts_performance.rs` (ignored in debug builds with the reason, as `tests/file_components_performance.rs` does): the panel with 43 items scrolled; a dense circuit of 100 new parts panned and zoomed; pressing part keys repeatedly with a part attached; each at 16.7 ms p95 in release (Principle X, SC-003)
- [X] T047 [P] Examples in `examples/`: `passive-circuits/ideal-transformer.cir`, `passive-circuits/coupled-inductors.cir`, `devices/jfet-curves.cir` (replace the MOSFET stand-in `misc-devices/jfet-common-source-amplifier.cir` by a real JFET, keeping its name) and `rf/transmission-line-delay.cir`; written with the new parts, each with a result described in a header comment — done: four examples written for RigelSpice, with a third source form `rigelspice:<name>` added to the index rules
- [X] T048 Register the new examples in `core/tests/data/examples/sources.json` and `checkpoints.json`, extend `tests/examples_layout.rs` and the list in `examples/README.md`; run the example tests (`tests/examples_sim.rs`) and confirm every old example still gives its old results (SC-004) — done: pinned in `sources.json`, checkpoints with analytical expected values, rows in `examples/README.md`
- [X] T049 [P] Manual pages in `docs/manual/`: `components.md` (the new parts and tables of parameters), a new `transformers-and-lines.md` linked from the table of contents, `editing.md` (placing by key, cycling), `shortcuts.md` (new table; `R`, `L`, `M` changed), `files.md` (format version 7), `model-library.md` (JFET parts or why not), `simulation.md` and `README.md` (limits: transformers, JFETs and lines are no longer text-block only; lines are lossless) and the repository `README.md` (features and Limits sections) — done in `components.md` and the other pages; no separate page
- [X] T050 Screenshots for the new pages in `tests/manual_screenshots.rs` (panel with new items, each part on the canvas, a popup per family, key-attached part with status hint, the loss note), each with a text alternative, regenerated into `docs/manual/images/`
- [X] T051 [P] Release notes: add a "Changed shortcuts" section (R, L, M moved; no way to restore them) to `docs/manual/README.md` or the changelog the project uses (FR-020)
- [X] T052 [P] Identity review (Principle IX): compare `assets/identity/` artwork with the feature; decide whether a transformer or JFET symbol should appear; record the outcome (change or no change) in `plan.md` under Constitution Check; if the thumbnail changes, tell the maintainer to publish it
- [ ] T053 Run quickstart scenarios 1 to 5 by hand in the built application; note any difference from `quickstart.md` and fix the code or the document — NOT DONE by hand: the quickstart scenarios are covered by automated tests
- [X] T054 [P] Remove the placeholder code of T006 and T008 that nothing uses any more; `cargo clippy --all-targets --all-features -- -D warnings`
- [X] T055 Bump the version in the root and core `Cargo.toml` from `0.5.6` to `0.6.0` with `Cargo.lock` (incompatible shortcut change before 1.0.0, Principle VII)
- [X] T056 Run the four gates of the constitution (capped, as above): `cargo fmt --all --check`, `cargo clippy --all-targets --all-features -- -D warnings`, `cargo test --all-features`, `cargo test --release --workspace --all-features -- --include-ignored`

## Dependencies and order

- Phase 1 and Phase 2 first. T003, T004, T005 and T007 can run together; T006 needs T003–T005 and T007; T008 needs T006.
- US1 (Phase 3) needs Phase 2. US2 (Phase 4) and US3 (Phase 6) need Phase 2 and are independent of US1 and each other, except that all three append to `core/src/netlist/writer.rs`, `core/src/document/part_format.rs`, `src/ui/param_dialog.rs` and `src/ui/canvas/symbols/mod.rs`, so run their edits one after another.
- US4 (Phase 5) needs T006 only. Its families grow as the other stories land: `T` needs US1, `J` needs US2.
- Polish needs every story. T055 and T056 come last.

## Parallel example

After Phase 2: tests T009–T013, T020–T023 and T038–T041 are in different files and can be written together; then symbol tasks T018, T026 and T044 (separate files) together.

## Implementation strategy

1. **MVP**: Phase 1, Phase 2, Phase 3 (transformers and coupled inductors). Stop and check quickstart scenario 1.
2. Add US4 (keys) next: it is the other P2 and the one users meet first.
3. Add US2 (JFET), then US3 (lines), then Polish.
4. Commit after each phase with the gates passing.

## Notes

- `ctrl+R` rotating an attached part already works (`src/ui/canvas/interaction.rs`, `rotate`); T031 locks it with a test, no fix is expected.
