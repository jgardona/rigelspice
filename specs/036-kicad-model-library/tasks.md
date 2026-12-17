# Tasks: KiCad Model Library

**Input**: Design documents from `/specs/036-kicad-model-library/` (plan.md, spec.md, research.md,
data-model.md, contracts/, quickstart.md)

**Tests**: required by constitution Principle V. Write each story's tests first and see them fail.

**Paths**: `core/` below means `crates/rigelspice-core/`; `tool/` means
`crates/rigelspice-core/examples/kicad_library/`; `SRC` means the source library
`../../KiCad-Spice-Library` (relative to the repository root).

**Builds**: run every cargo build, clippy and test inside the memory-capped scope of
`docs/maintaining.md` (`systemd-run --user --scope -p MemoryMax=4G … env CARGO_BUILD_JOBS=2
RUST_TEST_THREADS=4 nice -n 10 cargo …`), long runs in the background. Every commit needs the four
gates of the constitution and a PATCH increment of `version` in the root `Cargo.toml` with
`Cargo.lock` (currently 0.6.11).

**Story map**: US1 = use a verified part (P1), US2 = trust that every bundled part works (P1), US3 =
learn the 555 from the manual (P2). US2 produces `models/`, so US1 and US3 come after it, even
though US1 is listed first in the spec.

## Phase 1: Setup

- [X] T001 Register the example in `core/Cargo.toml`: `[[example]] name = "kicad_library"`, `path = "examples/kicad_library/main.rs"`, `test = true` (as `model_library` is), and create `tool/main.rs` with module declarations for `scan`, `category`, `correct`, `circuit`, `runner`, `write` and a `main` that returns `Result<(), Box<dyn Error>>` and only parses options for now
- [X] T002 [P] Create `tool/excluded.txt` holding only a header comment explaining the format "one source path or `path:part` per line, reason after `#`" (contracts/maintainer-tool.md)
- [X] T003 [P] Add `models/** -diff linguist-vendored` and `models/** text eol=lf` to `.gitattributes` (create it if missing), so the generated library does not flood diffs or language statistics

## Phase 2: Foundational (blocks all stories)

- [X] T004 (Done in the tool instead, see plan outcome: `examples/kicad_library/toplevel.rs` reads them through `ModelFile::block`.) Add `ModelSummary { name: String, device_type: String, line: String }` and `pub fn models(&self) -> Vec<ModelSummary>` to `ModelFile` in `core/src/external/definition.rs`: top-level `.model` items in file order, `device_type` is the word after the name up to `(` or space, lower-cased; `line` is the logical line (continuations joined). `///` docs. Do not change `parts()` or `definition()` (research R2)
- [X] T005 (Tests in `toplevel.rs`.) Unit tests for `models()` beside it in `core/src/external/definition.rs`: two models with `+` continuation, a `.model` inside a `.subckt` is not listed, `D(` and `NPN (` both give the type, empty file gives an empty list

**Checkpoint**: `cargo test -p rigelspice-core` passes.

## Phase 3: User Story 2 - Trust That Every Bundled Part Works (P1) 🎯 MVP

**Goal**: the maintainer tool checks each source part in ngspice 47 and writes `models/` with only
passing parts, by category, with headers, `README.md` and `REPORT.csv`.

**Independent Test**: run the tool on `SRC`, then `--check`: exit 0; every source part appears once
in `REPORT.csv`; a second run changes nothing.

### Tests (unit tests beside each tool module, run by `cargo test` because `test = true`)

- [X] T006 [P] [US2] Tests in `tool/category.rs` for every rule of research R5, in order: `.model` device types (`d`→Diodes, `npn`/`pnp`/`lpnp`→Bipolar Transistors, `nmos`/`pmos`/`vdmos`→MOSFETs, `njf`/`pjf`→JFETs, `sw`/`csw`→Thyristors and Switches, XSPICE digital types→Digital Logic); source folders `Operational Amplifier`, `Optocoupler`, `Digital Logic`, `Diode`, `Transistor`; file-name keyword beats comment keyword; comment keyword above the part; single-device subcircuit; fallback Other; the returned rule names which one applied
- [X] T007 [P] [US2] Tests in `tool/correct.rs`: `mfg=OnSemi type=silicon` removed from `.model 1N4148 D(... mfg=OnSemi type=silicon)` leaving the rest byte-identical; quoted values `mfg="On Semi"` removed; `Iave`, `Vpk`, `Ipk`, `Vceo`, `Icrating` removed in any case; `Vds`, `Ron`, `Qg` removed only from `VDMOS` models and `Ron` kept in a `D` model; `LPNP(` → `PNP(`; each change returned as a `Correction`; a line needing none returns no corrections
- [X] T008 [P] [US2] Tests in `tool/circuit.rs`: the circuit for each `.model` type of research R3 instantiates the part by name; unknown type returns `None`; subcircuit circuit puts 1 MΩ on every pin, +5 V on pins named `VCC`, `VDD`, `V+`, `VP`, `VPOS`, −5 V on `VEE`, `VSS`, `V-`, `VN`, `VNEG` (case ignored); node names cannot clash with pin names; the netlist includes `ext.inc` and ends with `.op` and `.end`
- [X] T009 [P] [US2] Tests in `tool/runner.rs` with a fake output: the pass rule of research R3 (exit success and no line matching error, `unknown`, `undefined`, singular, no convergence, timestep too small) and the attempt order of R4 ("no mode raw, no mode corrected, then `ltps`, `ps`, `lt`, `hs` each raw then corrected"), first pass wins, exclusion reason taken from the first attempt
- [X] T010 [P] [US2] Tests in `tool/scan.rs` over small files written to a temp folder: subcircuit and model parts listed with source path relative to `Models/`; notice = leading comment lines up to the first definition; name with space/`=`/`(`/`)`/`,` → `unusable name`; second part of the same name in one file → `duplicate within file`; `.control` content never appears in a definition
- [X] T011 [P] [US2] Tests in `tool/write.rs`: the header of contracts/bundled-library.md exactly; mode in the file name `Stem (ltps).lib`; clash of stems adds the parent folder `Stem (Parent).lib`; a definition shared by two parts written once; `\n` line ends; `REPORT.csv` header `source,part,kind,outcome,category,mode,corrections,rule,reason`, RFC 4180 quoting, rows sorted by source then part; README totals per category, mode and reason; two writes of the same results are byte-identical

### Implementation

- [X] T012 [US2] `tool/scan.rs`: walk `SRC/Models` (sorted), read each file with `ModelFile::read` and `DiskReader` (feature 023 limits and safety apply), list `SourcePart { source, name, shape, definition, notice }` (data-model.md): subcircuits via `parts()` and `definition()`; models via `models()` plus the file's top-level `.param`/`.func` lines; files that fail to read become report rows with the error as reason; apply `excluded.txt` as `excluded by maintainer`
- [X] T013 [P] [US2] `tool/category.rs`: `enum Category` with the 12 categories and folder names of data-model.md in that order, `fn classify(part, source_path, comments) -> (Category, Rule)` per research R5
- [X] T014 [P] [US2] `tool/correct.rs`: `enum Correction { RemovedLabel(String), RenamedDevice { from, to } }`, `fn correct(lines) -> (Vec<String>, Vec<Correction>)` per research R4; no other change is allowed (FR-004)
- [X] T015 [P] [US2] `tool/circuit.rs`: test circuits of research R3 for `.model` and subcircuit parts
- [X] T016 [US2] `tool/runner.rs`: `trait Simulator { fn run(&self, include: &str, circuit: &str, mode: Option<&str>) -> Attempt }`; the ngspice implementation writes `ext.inc`, `t.cir` and, for a mode, `.spiceinit` with `set ngbehavior=<mode>` into a fresh temp folder, runs `ngspice -b t.cir` there with the time limit (`--timeout`, default 20 s, then kill → `time limit`); `fn verify(part) -> Outcome` with the attempt order of R4; check `ngspice --version` reports 47 and refuse otherwise
- [X] T017 [US2] `tool/write.rs`: group bundled parts by (category, source file, mode), write files per contracts/bundled-library.md, `REPORT.csv`, `README.md` (origin, licensing approval of 2026-12-17 from plan.md, ngspice version, date, source revision from `git -C SRC rev-parse --short HEAD`, totals)
- [X] T018 [US2] `tool/main.rs`: options `--source`, `--ngspice`, `--jobs` (4), `--out` (`models`), `--timeout` (20), `--check` per contracts/maintainer-tool.md; refuse to start without `SRC/Models`; run checks on `--jobs` threads, collect and sort results; write into `<out>.new` beside `--out` and rename over it only on success; print totals and duration
- [X] T019 [US2] `--check` mode in `tool/main.rs`: read every file under `--out` with `ModelFile`, re-run each part's circuit with the mode from its file name, include each file whole in a netlist and require a clean load; print failures; exit 1 if any (SC-001)
- [X] T020 [US2] Trial run on one folder (`SRC/Models/Transistor` copied to a temp `Models/`), inspect output and `REPORT.csv`, fix defects
- [X] T021 [US2] Full run in the background on `SRC` (about an hour): `cargo run --release -p rigelspice-core --example kicad_library -- --source ../../KiCad-Spice-Library`; then `--check`; then run again and confirm `git status models/` shows no change (FR-008)
- [X] T022 [US2] Review the result: read 20 rows per category rule in `models/REPORT.csv` and fix misplaced parts by adjusting keyword lists in `tool/category.rs`; compute the bundled share of the `Manufacturer`, `Diode`, `Transistor` and `Operational Amplifier` source folders (SC-003 target "at least 80 %"); record the totals and any shortfall in the "Outcome" section of `plan.md`; regenerate if rules changed
- [X] T023 [US2] Integration tests without ngspice in `core/tests/kicad_models.rs` (paths from `env!("CARGO_MANIFEST_DIR")/../../models`): every `.lib` under `models/` is read by `ModelFile::read` without error; its subcircuits and models are exactly the rows `REPORT.csv` marks bundled for that file; every file starts with the header lines of contracts/bundled-library.md; every row of `REPORT.csv` has a valid `outcome`, a category folder that exists when bundled, and a reason when excluded; no `(source, part)` appears twice; `models/README.md` names the KiCad SPICE Library and the approval; no bundled file contains `.control`, `.include`, `.lib ` or an analysis line (FR-005)
- [X] T024 [US2] `ngspice-tests` in `core/tests/kicad_models_sim.rs` (`#![cfg(feature = "ngspice-tests")]`): each bundled file included whole loads cleanly with the mode of its name; a fixed sample of 300 bundled parts (every n-th bundled row of `REPORT.csv`) passes its operating point using the tool's circuit rules (move shared circuit code to `core/tests/common/kicad.rs` if needed rather than depending on the example); runs in about two minutes (research R10)
- [X] T025 [US2] (One commit for the whole feature, after all four gates passed once.) Commit `models/` with T023–T024 passing and the four gates green; PATCH increment

**Checkpoint**: quickstart scenarios 1–3 pass.

## Phase 4: User Story 1 - Use a Verified Part from the Bundled Library (P1)

**Goal**: the model file picker opens in `models/`; real parts simulate correctly.

**Independent Test**: with fake file dialogs, **Browse…** asks to start in `models/`; the 1N4148 and
LM358 circuits give the values of SC-005.

### Tests

- [X] T026 [P] [US1] In `tests/file_components.rs`: with the fake dialogs, a device with no file asks `pick_model_file` to start in the model folder; a device holding a file asks for that file's folder; when no model folder exists, it passes `None`
- [X] T027 [P] [US1] Unit tests in `src/platform/model_folder.rs`: the lookup order of research R7 ("`models` beside the executable, `../share/rigelspice/models` beside the executable, then the source tree's `models`"), first existing wins, none → `None`; candidates passed in so tests use temp folders
- [X] T028 [P] [US1] `ngspice-tests` in `core/tests/kicad_models_sim.rs` (SC-005, expected values from the 2026-12-17 ngspice-47 runs recorded in research): 1N4148 from `models/Diodes/` 5 V through 1 kΩ, diode voltage 0.6 V to 0.7 V; LM358 (`LM358/NS`) from `models/Op-Amps/` as a follower on 12 V, `SIN(6 2 1k)` input, output follows within 0.1 V between 4 V and 8 V; both loaded the way the SPICE library device does (`ModelFile::definition` for the subcircuit, `.include` for the model)

### Implementation

- [X] T029 [US1] Create `src/platform/model_folder.rs` (export in `src/platform/mod.rs`): `pub fn model_folder() -> Option<PathBuf>` using `std::env::current_exe()` and `env!("CARGO_MANIFEST_DIR")` with the order of research R7, and a testable inner function taking the candidate list
- [X] T030 [US1] Change `FileDialogs::pick_model_file(&mut self, start: Option<&Path>)` in `src/platform/file_dialogs.rs`: `RfdDialogs` calls `set_directory(start)` when given; update the fake in `tests/common/mod.rs` to record the start folder it was asked for
- [X] T031 [US1] In `src/ui/file_component_dialog.rs` (`file_rows`): pass the folder of `dialog.path` when it names an existing file, else `model_folder()`
- [X] T032 [US1] Commit with T026–T028 passing and the four gates green; PATCH increment

**Checkpoint**: quickstart scenario 4 passes by hand.

## Phase 5: User Story 3 - Learn to Use a 555 Timer from the Manual (P2)

**Goal**: a manual page on the bundled library with an SVG-illustrated 555 astable example.

**Independent Test**: following only the page, a user gets an oscillation within 15 % of the
simulated frequency it states.

### Tests

- [X] T033 [P] [US3] Put the astable netlist in `core/tests/data/kicad/ne555_astable.cir` (VCC 9 V, RA 1 kΩ, RB 10 kΩ, C 100 nF, CTRL 10 nF, 1 kΩ load, `LM555` pins "1 GND, 2 TRIG, 3 OUT, 4 RESET, 5 CTRL, 6 THR, 7 DIS, 8 VCC" from `models/Timers/timers.lib`, `.tran 1u 12m`) and an `ngspice-tests` test in `core/tests/kicad_models_sim.rs`: frequency measured between rising crossings of 4.5 V after 5 ms equals the value the manual states within 2 % (simulated 739 Hz on 2026-12-17) and lies within 15 % of the textbook 1.44 / ((RA + 2·RB)·C) = 686 Hz; output high above 7 V (SC-006)
- [X] T034 [P] [US3] Extend `tests/manual.rs` if needed so that `kicad-models.md` is reached from the table of contents and from `file-components.md` and `model-library.md`, and its images exist and have text (existing rules already cover links, anchors and alt text; add only what is missing)

### Implementation

- [X] T035 [US3] Draw `docs/manual/images/kicad-555-astable.svg` by hand: the 555 as a box with pin numbers and names, RA, RB, C, CTRL capacitor, load and supply with values, ground symbols, node labels `out`, `thr`, `dis`; style of RigelSpice's symbols; readable in light and dark (dark strokes on a white background); `<title>` and `<desc>` elements
- [X] T036 [US3] Draw `docs/manual/images/kicad-555-waveform.svg` from the T033 simulation data: `v(out)` and `v(thr)` over two periods after settling, axes in ms and V, the period and the 1/3 and 2/3 VCC thresholds marked
- [X] T037 [US3] Add a screenshot scene in `tests/manual_screenshots.rs` (beside `file_component_scenes`) showing the SPICE library device with `LM555` of `models/Timers/timers.lib` chosen; generate `docs/manual/images/kicad-device-lm555.png` with `RIGELSPICE_UPDATE_ASSETS=1 cargo test --features render-tests --test manual_screenshots`
- [X] T038 [US3] Write `docs/manual/kicad-models.md` per contracts/user-interface.md: origin; categories; `(ltps)` file names and how to set the mode (link to `simulation.md#compatibility-modes`); using a subcircuit part with the SPICE library device (Browse… opens in `models/`); using a `.model` part with `.include "<RigelSpice folder>/models/Diodes/DIODE2.lib"` and **External**; the report and its reasons; limits (operating-point check only); the 555 example: why `LM555` (no NE555 of the source runs in ngspice 47; same die and pins), steps, the two SVG figures, expected frequency and duty cycle by formula and as simulated, tolerance 15 %; text alternatives on every image; no example circuit file (FR-021)
- [X] T039 [US3] Link the page: table of contents in `docs/manual/README.md` (after Model library), a paragraph in `docs/manual/file-components.md` and in `docs/manual/model-library.md`; a line in the Features list of `README.md`
- [X] T040 [US3] Commit with T033–T034 and the manual tests passing and the four gates green; PATCH increment

**Checkpoint**: quickstart scenario 5 passes.

## Phase 6: Polish & Cross-Cutting Concerns

- [X] T041 [P] Add a section "Generating the KiCad model library" to `docs/maintaining.md`: prerequisites (source clone, ngspice 47), the generate and `--check` commands, run time, reviewing `REPORT.csv`, the exclusion list for objections, "a second run changes nothing"
- [X] T042 [P] Identity review (Principle IX): compare `assets/identity/` icon and thumbnail with the feature; record the outcome, expected "no change", in an "Outcome of Implementation" section of `specs/036-kicad-model-library/plan.md`
- [X] T043 Record in that section the final totals (parts, bundled, excluded by reason, by category and mode), SC-003 figures, differences from the design and anything not covered
- [X] T044 Run all four gates and every quickstart scenario; final commit with PATCH increment

## Dependencies

- Phase 1 → Phase 2 → US2 (Phase 3) → US1 (Phase 4) and US3 (Phase 5) → Phase 6.
- US1 and US3 both need `models/` from US2; they do not depend on each other except T037 (screenshot of the device) which is easier after T031.
- Within US2: T006–T011 before T012–T019; T013–T015 in parallel; T016 before T018; T020 → T021 → T022 → T023/T024 → T025.

## Parallel Examples

- US2 tests: T006, T007, T008, T009, T010, T011 together (separate files).
- US2 modules: T013, T014, T015 together.
- US1: T026, T027, T028 together.
- US3: T033 and T034 together; T035 alongside T033 (the schematic does not need simulation data).
- Polish: T041 and T042 together.

## Implementation Strategy

1. **MVP = Phases 1–3 (US2)**: the verified `models/` folder with its report is already usable
   through **Browse…** and `.include`, with no change to the application.
2. **US1**: the picker opens in `models/`, plus the functional checks of SC-005.
3. **US3**: the manual page with the 555 example.
4. Polish and the identity review; merge after the constitution's acceptance conditions hold.
