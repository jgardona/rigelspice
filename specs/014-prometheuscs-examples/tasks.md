---
description: "Task list for the prometheuscs examples"
---

# Tasks: prometheuscs Examples

**Input**: Design documents in `specs/014-prometheuscs-examples/`

**Prerequisites**: [plan.md](plan.md), [spec.md](spec.md), [research.md](research.md),
[data-model.md](data-model.md), [contracts/examples.md](contracts/examples.md),
[quickstart.md](quickstart.md), [candidates.md](candidates.md)

**Tests**: included; the specification (FR-017) and the constitution (V) require them.

## Format: `[ID] [P?] [Story] Description`

`[P]`: can run in parallel (different files, no unfinished dependency). `[USn]`: user story.

## Conventions

- Paths are relative to the repository root. `../prometheuscs` is read only.
- No change under `src/` or `crates/rigelspice-core/src/` (SC-008).
- Heavy Cargo commands run memory-capped:
  `systemd-run --user --scope --quiet -p MemoryMax=4G -p MemorySwapMax=512M -p OOMPolicy=continue env CARGO_BUILD_JOBS=2 RUST_TEST_THREADS=4 nice -n 10 cargo …`
- A circuit name such as `lrc` means `../prometheuscs/assets/circuits/lrc.txt`, whose index
  source is `circuits/lrc.txt`.

## Porting Procedure

For each circuit of a porting task:

1. Convert it with `target/prometheus-port/convert`. The file is
   `examples/<topic folder>/<name>.cir`: "unique; lower case, words joined by `-`", descriptive
   (from the menu title), folder from the topic table of the contract.
2. Choose the analyses ([research R5](research.md)): one `.control` section that "ends with
   `quit`", a duration or sweep that shows the behavior, timed switch actions where the click is
   the point.
3. Write the title ("not empty") and a description that "says what it shows and which signals to
   look at". Label the nodes it names. Reword instructions about clicking or sliders. Keep a
   text that credits an author. Printable ASCII outside paintings, text block lines of at most
   90 characters.
4. Record at least one checkpoint from prometheuscs ([research R7](research.md)): 1% for
   circuits of only resistors, capacitors, inductors and independent sources, 5% otherwise.
5. Correct the layout: no overlaps, orthogonal wires, diagonal parts redrawn.
6. Add the *Ported* row (category, file, description, analysis, source, differences) and the
   pin; every replaced part, fixed position, added load or ground, and solver setting is under
   differences.
7. Run quickstart steps 1 to 3. A circuit that cannot meet the contract is not delivered: add a
   *Not ported* row whose reason begins with `Missing part:`, `No simulation:`,
   `Does not simulate:` or `License:`.

## Phase 1: Setup

- [X] T001 Set `version = "0.4.7"` under `[workspace.package]` in `Cargo.toml` and update `Cargo.lock`. Every later commit increments the patch number again (constitution VII).
- [X] T002 Run `cargo test -p rigelspice-core --test examples` and `cargo test -p rigelspice-core --features ngspice-tests --test examples_sim` (memory-capped, see Conventions) and confirm that both pass before any change; they cover `crates/rigelspice-core/tests/examples.rs` and `crates/rigelspice-core/tests/examples_sim.rs`.
- [X] T003 Create the converter crate `target/prometheus-port/convert/Cargo.toml` and `target/prometheus-port/convert/src/main.rs`: its own `[workspace]`, edition 2024, path dependencies on `../../../crates/rigelspice-core` and the absolute path of `../prometheuscs`, plus `serde_json`. Reuse the loading code of `target/prometheus-port/probe/src/main.rs`. It must build with `cargo build --manifest-path target/prometheus-port/convert/Cargo.toml`; nothing of it is committed.

## Phase 2: Foundational (blocking prerequisites)

**Goal**: the checks accept examples of both origins. All existing examples keep passing.

- [X] T004 Create `crates/rigelspice-core/tests/data/examples/sources.json` from the two tables of `examples/README.md`: `{"ported": {"<example path>": "<source>"}, "not_ported": ["<source>"]}`, with all 46 ported and 63 not ported `.sch` sources.
- [X] T005 In `crates/rigelspice-core/tests/common/example_rules.rs`: make `check_index` take the parsed pins as a parameter. I2: "Ported and Not ported rows hold exactly the sources of `sources.json`", each once, and exactly 109 of them end in `.sch`; any other source must have the form `circuits/<name>.txt`. I3: "a Ported row's source equals the source pinned for its file in `sources.json`". I1 and I4 stay as they are.
- [X] T006 In `crates/rigelspice-core/tests/common/example_rules.rs`: remove rule E4 (the `Source: Qucs-S` line), `SOURCE_PREFIX` and `source_of`; E5 becomes "at least one text painting holds the title and description" (a non-empty title and a non-empty text painting).
- [X] T007 Update `crates/rigelspice-core/tests/examples.rs`: drop the E4 tests and the source text of `valid()`, build pins for `index_failures`, and rewrite the I2 and I3 tests (source missing from the pins, source listed twice, 108 `.sch` sources, a row whose source differs from its pin, a source of an unknown form).
- [X] T008 In `crates/rigelspice-core/tests/examples_sim.rs`: read an optional `tolerance` field of a checkpoint (default 0.01; accept only 0.01 and 0.05, anything else is an error) and use it in `passes`; add unit tests for the default, 0.05 and a rejected value.
- [X] T009 In `crates/rigelspice-core/tests/examples_sim.rs`: run `every_example_simulates_and_matches_the_original` on 4 worker threads with `std::thread::scope`, keeping failures sorted by file and the 30 s limit per example.
- [X] T010 In `examples/README.md`: add to `## License` a paragraph for CircuitJS1 (copyright Paul Falstad and Iain Sharp, GPL-2.0-or-later, distributed here under GPL-3.0-or-later, without warranty) and its prometheuscs port (Julio C. B. Gardona), as recorded in `../prometheuscs/assets/ATTRIBUTION.md`; keep the Qucs-S paragraph unchanged. Add before `## Ported` a sentence saying that `.sch` sources are Qucs-S schematics and `circuits/*.txt` sources are prometheuscs circuits.
- [X] T011 Run the checks of `crates/rigelspice-core/tests/examples.rs` and `crates/rigelspice-core/tests/examples_sim.rs`; both pass with the 46 existing examples.

**Checkpoint**: new examples can be added without a source line on the drawing.

## Phase 3: User Story 1 - Open an Adapted Circuit and Simulate It (Priority: P1)

**Goal**: prometheuscs circuits open as readable drawings, simulate, and match prometheuscs.

**Independent test**: open one new example in the application, run it, and see the described
signals; the file, layout and simulation checks pass for it.

### Converter (not committed)

- [X] T012 [US1] In `target/prometheus-port/convert/src/load.rs`: load a circuit with `prometheuscs::format::parser::parse` and `Simulation::analyze`, and return its elements with class name, post positions, node numbers, `dump_xml` plus `dump_xml_state` attributes and model attributes (as `target/prometheus-port/probe/src/main.rs` does).
- [X] T013 [US1] In `target/prometheus-port/convert/src/map.rs`: map resistors, capacitors (state `vd` as `ic`, series resistance as a resistor), inductors (state `i` as `ic`), sources (DC, SIN, PULSE for square, triangle, sawtooth and pulse; variable source as DC at attribute `fr`; logic input as DC), diodes, Zeners, LEDs, bipolar transistors and MOSFETs to RigelSpice components with `.model` values taken from `target/prometheus-port/convert.py`. Use the model library part where it equals the model (test `no_example_declares_a_model_that_the_library_has`). A part outside the substitution table of `specs/014-prometheuscs-examples/contracts/examples.md` is an error that names it.
- [X] T014 [US1] In `target/prometheus-port/convert/src/substitute.rs`: the substitutions of the contract table — ammeter (0 V source), potentiometer (two resistors), switch and selector (wire or open end, or a voltage-controlled switch with a pulse source at given times), analog switch, op-amp (behavioral source with the `tanh` limit of `convert.py`, or the ideal op-amp with 1 Tohm input and 1 mohm output when no analysis reaches a limit), transformer (leakage and magnetizing inductors, E source, 0 V source, F source), JFET (depletion MOSFET and diode), frequency sweep and tunnel diode (behavioral sources).
- [X] T015 [US1] In `target/prometheus-port/convert/src/layout.rs`: place components with 8 original drawing units per grid unit, rotate to the nearest orientation, join pins with wire stubs, keep original wires, turn labeled nodes and outputs into node labels, keep text and shapes, add a 1 Gohm load on every open end and a ground where there is none, and add `option rshunt=1e12` when a part floats. Report each diagonal part for hand redrawing.
- [X] T016 [US1] In `target/prometheus-port/convert/src/emit.rs`: confirm that the nodes of the schematic are equivalent to the nodes of the original (same elements, one-to-one node mapping, substitutions expanded); save with the core document writer to `examples/<topic folder>/<kebab-case menu title>.cir` with the title, a description draft and a default `.control` section (`tran` with `uic` from the circuit's time step, ending in `quit`); print the index row, the pin and the "Differences" text.
- [X] T017 [US1] In `target/prometheus-port/convert/src/reference.rs`: run the circuit in prometheuscs with its time step divided by 20, applying the example's timed switch actions, and print checkpoints for given elements (`example`, `plot`, `signal`, `measure`, `x`, `expected`, `origin` starting with `prometheuscs:`; `"tolerance": 0.05` unless the circuit holds only resistors, capacitors, inductors and independent sources; `frequency` and `peak_to_peak` for oscillators).

### First slice: one example per topic and substitution (MVP)

- [X] T018 [US1] Apply the Porting Procedure to `voltdivide`, `lrc`, `pot`, `ohms` in `examples/basics/`: a DC operating point, a timed switch, a potentiometer and a DC sweep of a variable source. Update `examples/README.md`, `crates/rigelspice-core/tests/data/examples/sources.json` and `crates/rigelspice-core/tests/data/examples/checkpoints.json`.
- [X] T019 [US1] Apply the Porting Procedure to `capac`, `filt-lopass` in their topic folders under `examples/` (ac-circuits/, passive-filters/): a sine source and a frequency sweep. Update `examples/README.md`, `crates/rigelspice-core/tests/data/examples/sources.json` and `crates/rigelspice-core/tests/data/examples/checkpoints.json`.
- [X] T020 [US1] Apply the Porting Procedure to `3way`, `wheatstone`, `transformer` in `examples/passive-circuits/`: a selector switch, an ammeter with a diagonal bridge and a transformer. Update `examples/README.md`, `crates/rigelspice-core/tests/data/examples/sources.json` and `crates/rigelspice-core/tests/data/examples/checkpoints.json`.
- [X] T021 [US1] Apply the Porting Procedure to `rectify`, `zeneriv`, `ceamp`, `cmosinverter` in their topic folders under `examples/` (devices/diodes/, devices/transistors/ and devices/mosfets/): diode, Zener, bipolar and MOS models and a logic input. Update `examples/README.md`, `crates/rigelspice-core/tests/data/examples/sources.json` and `crates/rigelspice-core/tests/data/examples/checkpoints.json`.
- [X] T022 [US1] Apply the Porting Procedure to `amp-invert`, `allpass1` in their topic folders under `examples/` (general-electronics/op-amps/ and general-electronics/active-filters/): the two op-amp forms. Update `examples/README.md`, `crates/rigelspice-core/tests/data/examples/sources.json` and `crates/rigelspice-core/tests/data/examples/checkpoints.json`.
- [X] T023 [US1] Apply the Porting Procedure to `jfetamp`, `tdosc` in `examples/misc-devices/`: a JFET and a tunnel diode. Update `examples/README.md`, `crates/rigelspice-core/tests/data/examples/sources.json` and `crates/rigelspice-core/tests/data/examples/checkpoints.json`.
- [X] T024 [US1] Apply the Porting Procedure to `conv-boost`, `nmosinverter`, `swtreedac`, `lissa` in their topic folders under `examples/` (power-electronics/, logic-families/, analog-digital/, scope-figures/): a converter, a logic gate, analog switches and a figure of two signals. Update `examples/README.md`, `crates/rigelspice-core/tests/data/examples/sources.json` and `crates/rigelspice-core/tests/data/examples/checkpoints.json`.
- [X] T025 [US1] Render the slice with `RIGELSPICE_RENDER_EXAMPLES=1 cargo test --features render-tests --test examples_layout`, review each picture in `target/example-renders/`, fix `map.rs`, `substitute.rs` or `layout.rs` under `target/prometheus-port/convert/src/` for every systematic fault, and run quickstart steps 1 to 3. Where RigelSpice rejects a substitution, change the contract table or list the circuit as not ported; do not change `src/` or `crates/rigelspice-core/src/`.

**Checkpoint (MVP)**: 21 new examples pass every check. Commit.

### Remaining verified circuits (one commit per task)

- [X] T026 [US1] Apply the Porting Procedure to `cap`, `induct`, `norton`, `potdivide`, `resistors`, `thevenin` (Basics) in `examples/basics/`. Update `examples/README.md`, `crates/rigelspice-core/tests/data/examples/sources.json` and `crates/rigelspice-core/tests/data/examples/checkpoints.json`.
- [X] T027 [US1] Apply the Porting Procedure to `capmultcaps`, `capmultfreq`, `impedance`, `indmultfreq`, `indmultind`, `inductac`, `res-par`, `res-series` (A/C Circuits) in `examples/ac-circuits/`. Update `examples/README.md`, `crates/rigelspice-core/tests/data/examples/sources.json` and `crates/rigelspice-core/tests/data/examples/checkpoints.json`.
- [X] T028 [US1] Apply the Porting Procedure to `bandpass`, `besselbutter`, `butter10hi`, `butter10lo`, `butterbandstop`, `filt-hipass` (Passive Filters, part 1 of 2) in `examples/passive-filters/`. Update `examples/README.md`, `crates/rigelspice-core/tests/data/examples/sources.json` and `crates/rigelspice-core/tests/data/examples/checkpoints.json`.
- [ ] T029 [US1] Apply the Porting Procedure to `filt-hipass-l`, `filt-lopass-l`, `notch`, `ringing`, `twint` (Passive Filters, part 2 of 2) in `examples/passive-filters/`. Update `examples/README.md`, `crates/rigelspice-core/tests/data/examples/sources.json` and `crates/rigelspice-core/tests/data/examples/checkpoints.json`.
- [ ] T030 [US1] Apply the Porting Procedure to `3phasewye`, `4way`, `cappar`, `capseries`, `coupled1`, `coupled2`, `coupled3`, `cube`, `currentsrcelm` (Other Passive Circuits, part 1 of 3) in `examples/passive-circuits/`. Update `examples/README.md`, `crates/rigelspice-core/tests/data/examples/sources.json` and `crates/rigelspice-core/tests/data/examples/checkpoints.json`.
- [ ] T031 [US1] Apply the Porting Procedure to `diff`, `grid`, `grid2`, `indpar`, `indseries`, `inductkick`, `inductkick-snub`, `ladder`, `longdist` (Other Passive Circuits, part 2 of 3) in `examples/passive-circuits/`. Update `examples/README.md`, `crates/rigelspice-core/tests/data/examples/sources.json` and `crates/rigelspice-core/tests/data/examples/checkpoints.json`.
- [ ] T032 [US1] Apply the Porting Procedure to `lrc-critical`, `phaseseq`, `powerfactor1`, `powerfactor2`, `transformerdc`, `transformerdown`, `transformerup` (Other Passive Circuits, part 3 of 3) in `examples/passive-circuits/`. Update `examples/README.md`, `crates/rigelspice-core/tests/data/examples/sources.json` and `crates/rigelspice-core/tests/data/examples/checkpoints.json`.
- [ ] T033 [US1] Apply the Porting Procedure to `dcrestoration`, `diodeclip`, `diodecurve`, `diodelimit`, `diodevar`, `fullrect`, `fullrectf`, `inductkick-block` (Diodes, part 1 of 2) in `examples/devices/diodes/`. Update `examples/README.md`, `crates/rigelspice-core/tests/data/examples/sources.json` and `crates/rigelspice-core/tests/data/examples/checkpoints.json`.
- [ ] T034 [US1] Apply the Porting Procedure to `sinediode`, `spikegen`, `voltdouble`, `voltdouble2`, `voltquad`, `volttriple`, `zenerref`, `zenerreffollow` (Diodes, part 2 of 2) in `examples/devices/diodes/`. Update `examples/README.md`, `crates/rigelspice-core/tests/data/examples/sources.json` and `crates/rigelspice-core/tests/data/examples/checkpoints.json`.
- [ ] T035 [US1] Apply the Porting Procedure to `colpitts`, `currentsrc`, `currentsrcramp`, `darlington`, `eclosc`, `follower`, `gilbertcell`, `hartley`, `mirror`, `npn` (Transistors, part 1 of 2) in `examples/devices/transistors/`. Update `examples/README.md`, `crates/rigelspice-core/tests/data/examples/sources.json` and `crates/rigelspice-core/tests/data/examples/checkpoints.json`.
- [ ] T036 [US1] Apply the Porting Procedure to `phasesplit`, `pnp`, `pushpull`, `pushpullxover`, `rmsconverter`, `trans-diffamp`, `trans-diffamp-common`, `trans-diffamp-cursrc`, `transrectifier`, `transswitch` (Transistors, part 2 of 2) in `examples/devices/transistors/`. Update `examples/README.md`, `crates/rigelspice-core/tests/data/examples/sources.json` and `crates/rigelspice-core/tests/data/examples/checkpoints.json`.
- [ ] T037 [US1] Apply the Porting Procedure to `cmosinverterslow`, `delayrc`, `invertamp`, `leadingedge`, `moscurrentramp`, `moscurrentsrc` (MOSFETs, part 1 of 2) in `examples/devices/mosfets/`. Update `examples/README.md`, `crates/rigelspice-core/tests/data/examples/sources.json` and `crates/rigelspice-core/tests/data/examples/checkpoints.json`.
- [ ] T038 [US1] Apply the Porting Procedure to `mosfetamp`, `mosfollower`, `mosmirror`, `mosswitch`, `nmosfet`, `pmosfet` (MOSFETs, part 2 of 2) in `examples/devices/mosfets/`. Update `examples/README.md`, `crates/rigelspice-core/tests/data/examples/sources.json` and `crates/rigelspice-core/tests/data/examples/checkpoints.json`.
- [ ] T039 [US1] Apply the Porting Procedure to `amp-dfdx`, `amp-diff`, `amp-follower`, `amp-fullrect`, `amp-integ`, `amp-noninvert`, `amp-rect`, `amp-schmitt` (Op-Amps, part 1 of 4) in `examples/general-electronics/op-amps/`. Update `examples/README.md`, `crates/rigelspice-core/tests/data/examples/sources.json` and `crates/rigelspice-core/tests/data/examples/checkpoints.json`.
- [ ] T040 [US1] Apply the Porting Procedure to `amp-sum`, `capmult`, `chaos1`, `chaos2`, `chua`, `classd`, `gyrator`, `howland` (Op-Amps, part 2 of 4) in `examples/general-electronics/op-amps/`. Update `examples/README.md`, `crates/rigelspice-core/tests/data/examples/sources.json` and `crates/rigelspice-core/tests/data/examples/checkpoints.json`.
- [ ] T041 [US1] Apply the Porting Procedure to `itov`, `jerk`, `nic-r`, `opamp`, `opampfeedback`, `opint`, `opint-current`, `opint-invert-amp` (Op-Amps, part 3 of 4) in `examples/general-electronics/op-amps/`. Update `examples/README.md`, `crates/rigelspice-core/tests/data/examples/sources.json` and `crates/rigelspice-core/tests/data/examples/checkpoints.json`.
- [ ] T042 [US1] Apply the Porting Procedure to `opint-slew`, `phaseshiftosc`, `relaxosc`, `rossler`, `sine`, `triangle`, `vilnius` (Op-Amps, part 4 of 4) in `examples/general-electronics/op-amps/`. Update `examples/README.md`, `crates/rigelspice-core/tests/data/examples/sources.json` and `crates/rigelspice-core/tests/data/examples/checkpoints.json`.
- [ ] T043 [US1] Apply the Porting Procedure to `allpass2`, `filt-vcvs-hipass`, `filt-vcvs-lopass` (Active Filters) in `examples/general-electronics/active-filters/`. Update `examples/README.md`, `crates/rigelspice-core/tests/data/examples/sources.json` and `crates/rigelspice-core/tests/data/examples/checkpoints.json`.
- [ ] T044 [US1] Apply the Porting Procedure to `conv-buckboost`, `conv-cuk`, `conv-sepic` (Power Converters) in `examples/power-electronics/`. Update `examples/README.md`, `crates/rigelspice-core/tests/data/examples/sources.json` and `crates/rigelspice-core/tests/data/examples/checkpoints.json`.
- [ ] T045 [US1] Apply the Porting Procedure to `3-cgand`, `3-cgor`, `3-f211`, `3-f220`, `3-f221`, `3-invert`, `cmosff`, `cmosnand`, `cmosnor`, `dtlinverter` (Logic Families, part 1 of 2) in `examples/logic-families/`. Update `examples/README.md`, `crates/rigelspice-core/tests/data/examples/sources.json` and `crates/rigelspice-core/tests/data/examples/checkpoints.json`.
- [ ] T046 [US1] Apply the Porting Procedure to `dtlnand`, `dtlnor`, `fanout`, `nmosinverter2`, `nmosinverter3`, `nmosnand`, `ttlinverter`, `ttlnand`, `ttlnor` (Logic Families, part 2 of 2) in `examples/logic-families/`. Update `examples/README.md`, `crates/rigelspice-core/tests/data/examples/sources.json` and `crates/rigelspice-core/tests/data/examples/checkpoints.json`.
- [ ] T047 [US1] Apply the Porting Procedure to `jfetcurrentsrc`, `jfetfollower`, `jfetfollower-nooff`, `lambda-diode`, `lambda-diode-osc`, `tdiode`, `tdrelax`, `volume` (Misc Devices) in `examples/misc-devices/`. Update `examples/README.md`, `crates/rigelspice-core/tests/data/examples/sources.json` and `crates/rigelspice-core/tests/data/examples/checkpoints.json`.
- [ ] T048 [US1] Apply the Porting Procedure to `dac` (Analog/Digital) in `examples/analog-digital/`. Update `examples/README.md`, `crates/rigelspice-core/tests/data/examples/sources.json` and `crates/rigelspice-core/tests/data/examples/checkpoints.json`.
- [ ] T049 [US1] Apply the Porting Procedure to `analogrecip` (Not in menu) in the folder under `examples/` that fits its content. Update `examples/README.md`, `crates/rigelspice-core/tests/data/examples/sources.json` and `crates/rigelspice-core/tests/data/examples/checkpoints.json`.

### Circuits to fix

- [ ] T050 [US1] Port `rtlinverter`, `rtlnor`, `rtlnand`, `eclnor` with the Porting Procedure into their topic folders under `examples/` (transistor logic differs by about 50%; compare the transistor model and the logic input levels with `../prometheuscs/src/elements/transistors.rs`). A circuit that still cannot meet its checkpoints gets a `Not ported` row `Does not simulate: <observation>` in `examples/README.md` and an entry in `crates/rigelspice-core/tests/data/examples/sources.json`.
- [ ] T051 [US1] Port `multivib-a`, `multivib-bi`, `multivib-mono` with the Porting Procedure into their topic folders under `examples/` (multivibrators differ; the starting state decides which transistor conducts, so set initial conditions from the saved state). A circuit that still cannot meet its checkpoints gets a `Not ported` row `Does not simulate: <observation>` in `examples/README.md` and an entry in `crates/rigelspice-core/tests/data/examples/sources.json`.
- [ ] T052 [US1] Port `logconvert`, `opamp-regulator`, `schmitt`, `sawtooth` with the Porting Procedure into their topic folders under `examples/` (results differ; check the op-amp limit, its current limit and the solver settings). A circuit that still cannot meet its checkpoints gets a `Not ported` row `Does not simulate: <observation>` in `examples/README.md` and an entry in `crates/rigelspice-core/tests/data/examples/sources.json`.
- [ ] T053 [US1] Port `cc2imp`, `cc2impn`, `r2rladder`, `crossover` with the Porting Procedure into their topic folders under `examples/` (results differ; check the variable and selector source values and the compared elements). A circuit that still cannot meet its checkpoints gets a `Not ported` row `Does not simulate: <observation>` in `examples/README.md` and an entry in `crates/rigelspice-core/tests/data/examples/sources.json`.
- [ ] T054 [US1] Port `conv-buck`, `joule-thief`, `crystalosc2` with the Porting Procedure into their topic folders under `examples/` (results differ in a converter, a transformer oscillator and a crystal oscillator; try a smaller time step and initial conditions). A circuit that still cannot meet its checkpoints gets a `Not ported` row `Does not simulate: <observation>` in `examples/README.md` and an entry in `crates/rigelspice-core/tests/data/examples/sources.json`.
- [ ] T055 [US1] Port `peak-detect`, `trianglevco`, `vco` with the Porting Procedure into their topic folders under `examples/` (ngspice stops with a time step too small; try `method=gear`, relaxed tolerances or a smoother limit). A circuit that still cannot meet its checkpoints gets a `Not ported` row `Does not simulate: <observation>` in `examples/README.md` and an entry in `crates/rigelspice-core/tests/data/examples/sources.json`.

### Circuits not yet tried (substitutions to add)

- [ ] T056 [US1] In `target/prometheus-port/convert/src/substitute.rs` add controlled sources: translate an expression of present input values into a controlled or behavioral source; an expression with `dvdt`, `lastoutput` or `timestep` gets `Missing part: controlled source with memory`. Then port `cs-currentadder`, `cs-diff`, `cs-fullrectifier`, `cs-integrator`, `cs-multiplier`, `cs-opamp` into `examples/controlled-sources/` with the Porting Procedure. List each circuit that cannot be ported under `Not ported` in `examples/README.md` with its reason, and pin its source in `crates/rigelspice-core/tests/data/examples/sources.json`.
- [ ] T057 [US1] Port, in the same way, `cs-opamprail`, `cs-ramp`, `cs-resistor`, `cs-varicap`, `cs-varinduct`, `cs-varyresistor` into `examples/controlled-sources/` with the Porting Procedure. List each circuit that cannot be ported under `Not ported` in `examples/README.md` with its reason, and pin its source in `crates/rigelspice-core/tests/data/examples/sources.json`.
- [ ] T058 [US1] In `target/prometheus-port/convert/src/substitute.rs` add the current conveyor as controlled sources, then port `cc2`, `cc2n`, `ccdiff`, `cciamp`, `ccinductor`, `ccint`, `ccitov`, `ccvccs` into `examples/misc-devices/` with the Porting Procedure. List each circuit that cannot be ported under `Not ported` in `examples/README.md` with its reason, and pin its source in `crates/rigelspice-core/tests/data/examples/sources.json`.
- [ ] T059 [US1] In `target/prometheus-port/convert/src/substitute.rs` add the gyrator (controlled sources) and the varactor (diode with junction capacitance), then port `gyratorelm`, `varactor`, `varactorvco` into `examples/misc-devices/` with the Porting Procedure. List each circuit that cannot be ported under `Not ported` in `examples/README.md` with its reason, and pin its source in `crates/rigelspice-core/tests/data/examples/sources.json`.
- [ ] T060 [US1] In `target/prometheus-port/convert/src/substitute.rs` add the antenna (behavioral source) and the tapped transformer (inductors and controlled sources), then port `amdetect`, `ringmod` into `examples/devices/diodes/` with the Porting Procedure. List each circuit that cannot be ported under `Not ported` in `examples/README.md` with its reason, and pin its source in `crates/rigelspice-core/tests/data/examples/sources.json`.
- [ ] T061 [US1] In `target/prometheus-port/convert/src/map.rs` add the source series resistance and custom transistor models, then port `cmosinvertercap`, `early` into their topic folders under `examples/` with the Porting Procedure. List each circuit that cannot be ported under `Not ported` in `examples/README.md` with its reason, and pin its source in `crates/rigelspice-core/tests/data/examples/sources.json`.

**Checkpoint**: every circuit of the `Verified`, `Needs work` (except `blank`) and `Not tried` tables of `candidates.md` is an example or has a `Not ported` row.

## Phase 4: User Story 2 - One Collection of Examples (Priority: P2)

**Goal**: no circuit file mentions Qucs; credits stay in the index.

**Independent test**: `grep -rliE "qucs|circuitjs|prometheuscs" examples --include=*.cir` prints
nothing, and the index still holds both license paragraphs and every source.

This phase needs only Phase 2, so it can be done before Phase 3. All its tasks go in one commit.

- [X] T062 [US2] In `crates/rigelspice-core/tests/common/example_rules.rs` add the new E4: "no file ending in `.cir` holds `qucs`, `circuitjs` or `prometheuscs`, in any letter case, `_{_}` read as `_`"; in `crates/rigelspice-core/tests/examples.rs` add tests that a drawing with each word, in mixed case and with `qucs_{_}s`, breaks E4. Confirm that the repository check now fails on the existing files.
- [X] T063 [P] [US2] In `examples/b-sources/` and `examples/devices/*.cir`: delete the whole `Source: Qucs-S …` text painting line from every file (remove the line, change nothing else, so that rule E2 still holds). In `devices/diode-sweep.cir` remove the `spice4qucs` sentence and the Qucs mention of its note, keeping the DC sweep instructions; in `devices/bjt-temperature-sweep.cir` remove the text holding the `qucs_s/pull/925` address, keeping any technical statement.
- [X] T064 [P] [US2] In `examples/general-electronics/*.cir` and its existing subfolders (files from Qucs-S only): delete the whole `Source: Qucs-S …` text painting line from every file (remove the line, change nothing else, so that rule E2 still holds). In `waveform-generation/current-source-generator.cir` and `waveform-generation/triangle-wave-generator.cir` replace the heading `For Qucs-S:` and keep the rest of the note.
- [X] T065 [P] [US2] In `examples/ngspice-features/*.cir` and `examples/power-electronics/preregulator.cir`: delete the whole `Source: Qucs-S …` text painting line from every file (remove the line, change nothing else, so that rule E2 still holds).
- [X] T066 [P] [US2] In `examples/rf/`: delete the whole `Source: Qucs-S …` text painting line from every file (remove the line, change nothing else, so that rule E2 still holds). In `miscellaneous/rcl-resonance.cir` and `amplifiers/q2n2222a/bjt-amplifier.cir` reword the notes that name Qucs, Qucsator or Xyce comparison, keeping what the circuit demonstrates.
- [X] T067 [US2] Run `crates/rigelspice-core/tests/examples.rs` and `crates/rigelspice-core/tests/examples_sim.rs` and the grep of quickstart step 4: no mention is left, all checkpoints in `crates/rigelspice-core/tests/data/examples/checkpoints.json` pass unchanged, and `git diff examples/` shows only painting lines changed. Also reword in `examples/README.md` the sentence `Every file names the schematic it comes from`: the index names it.

## Phase 5: User Story 3 - Find a Circuit and Know What Was Left Out (Priority: P3)

**Goal**: the one index accounts for all 109 Qucs-S and 374 prometheuscs sources.

**Independent test**: any entry of the prometheuscs example menu is found in the index as a file
or with a reason. Needs Phase 3 to be complete.

- [ ] T068 [US3] In `examples/README.md` add a `Not ported` row for each circuit of the `Left out` table of `specs/014-prometheuscs-examples/candidates.md` (140 rows, reason `Missing part: …`; `circuits/neon-relaxosc.txt` is among them) and `circuits/blank.txt` with `No simulation: an empty circuit`; add each source to `not_ported` in `crates/rigelspice-core/tests/data/examples/sources.json`.
- [ ] T069 [US3] Add to `crates/rigelspice-core/tests/common/example_rules.rs` the completeness part of I2, "109 Qucs-S and 374 prometheuscs, each once": exactly 374 sources of the form `circuits/<name>.txt`; update the index tests in `crates/rigelspice-core/tests/examples.rs`.
- [ ] T070 [US3] Rewrite `## Candidates for later features` of `examples/README.md` to count the missing parts over the `Not ported` rows of both origins, most frequent first.
- [ ] T071 [US3] Rewrite the introduction and the category list above the `## Ported` table of `examples/README.md`: every topic folder with its example count, rows ordered by folder; descriptions say what each circuit shows, so that a topic is found from folder names and the index alone.
- [ ] T072 [US3] Check ten entries picked across the menu in `../prometheuscs/assets/setuplist.txt` against `examples/README.md`: each is found as a file or with a reason (US3 scenarios 1 and 2).

## Phase 6: User Story 4 - Examples Stay Working (Priority: P4)

**Goal**: damaging any example, old or new, is reported by file.

**Independent test**: damage a copy of a new example; the checks name it.

- [ ] T073 [US4] In `crates/rigelspice-core/tests/examples.rs` extend the damaged-copy tests (`an_example_that_lost_a_wire_is_reported` and the like) to one prometheuscs example: lost wire, added `circuitjs` text and swapped source pins are each reported with the file.
- [ ] T074 [US4] In `crates/rigelspice-core/tests/examples_sim.rs` add a damaged-copy test with a 5% checkpoint: a changed component value of a prometheuscs example is reported with the file.
- [ ] T075 [US4] Run `cargo test -p rigelspice-core --features ngspice-tests --test examples_sim` and record the slowest example and the total time in `specs/014-prometheuscs-examples/research.md`; every example is under 30 s.
- [ ] T076 [US4] Confirm that no committed file refers to `../prometheuscs` as a path used by the build or tests: search `crates/rigelspice-core/tests/`, `tests/` and `Cargo.toml`, and record the result in `specs/014-prometheuscs-examples/research.md`.
- [ ] T077 [US4] Run `tests/examples_layout.rs` over all examples, then the render review of every picture in `target/example-renders/`, and fix crowded or wrong drawings in `examples/`.

## Final Phase: Polish and Cross-Cutting Concerns

- [ ] T078 Update `docs/manual/example-circuits.md`: both origins (keep the Qucs-S credit and add CircuitJS1 and prometheuscs), the topic folders, how a timed switch reads, and that replaced parts are listed in the index.
- [ ] T079 In `tests/manual_screenshots.rs` regenerate `docs/manual/images/example-circuit.png` (the Schmitt trigger lost its source text) and add a scene of a new example saved as `docs/manual/images/example-basics.png`; embed it with a text alternative in `docs/manual/example-circuits.md` and update `tests/manual.rs` if it lists the images.
- [ ] T080 Update the `## Examples` section of `README.md` for the two origins and the new topics, update the version stated in `README.md` and `docs/manual/README.md`, and list `specs/014-prometheuscs-examples/` where `README.md` names specifications.
- [ ] T081 Review the application icon and the repository thumbnail against this feature and record the outcome under **Identity review** in `specs/014-prometheuscs-examples/plan.md`; report a changed thumbnail to the maintainer.
- [ ] T082 Run every step of `specs/014-prometheuscs-examples/quickstart.md`, including the hand checks and `git diff --stat master -- src crates/rigelspice-core/src` printing nothing; set the status in `specs/014-prometheuscs-examples/spec.md`.
- [ ] T083 Run the five quality gates of `.specify/memory/constitution.md` (fmt, clippy, tests, release tests with ignored ones) memory-capped, and set the final version in `Cargo.toml` and `Cargo.lock`.

## Dependencies and Execution Order

- **Setup** (T001–T003) → **Foundational** (T004–T011) → user stories.
- **US1** needs Foundational. Converter tasks come before porting; the first slice and its review
  come before the remaining circuits.
- **US2** needs only Foundational; it is independent of US1.
- **US3** needs US1 complete, since every circuit must be an example or have a reason.
- **US4** needs US1 and US2.
- **Polish** needs all stories.

Porting tasks of US1 share `examples/README.md`, `sources.json` and `checkpoints.json`, so they
run one after another and carry no `[P]`.

## Parallel Opportunities

- US2: the four file-editing tasks (marked `[P]`) touch different folders.
- US2 as a whole can run beside the US1 converter tasks.
- Inside one porting task, drawings and descriptions of different circuits can be finished side
  by side; the three shared files are edited at the end.

## Implementation Strategy

1. **MVP**: Setup, Foundational and the US1 first slice: 21 examples that exercise every topic
   and substitution. Stop, open a few in the application, and commit.
2. Add US2 (small and self-contained).
3. Port the remaining circuits, one commit per task. Work can pause after any task with all
   checks passing; the feature is complete only when US3's completeness check passes.
4. US3, US4, polish.
