# Implementation Plan: KiCad Model Library

**Branch**: `feature/integrate-kicad-library` | **Date**: 2026-12-17 | **Spec**: [spec.md](spec.md)

**Input**: Feature specification from `/specs/036-kicad-model-library/spec.md`

## Summary

A maintainer tool checks each of the 65,824 parts of the KiCad SPICE Library on its own in
ngspice 47. It uses the same code that the SPICE library device (feature 023) uses to copy a part,
tries the part without a mode, then with recorded mechanical corrections, then in ngspice's
library compatibility modes, and writes the parts that pass into `models/<Category>/` with their
notices, a header and a report of every part. In a 1,200-part sample, 80 % passed (research R3).

The parts are used only through the SPICE library device (subcircuits) or a text block's
`.include` (`.model` lines). The one application change: the model file picker opens in `models/`.
A new manual page explains the library, gives the folder's path for `.include`, and works through a
555 astable with the library's `LM555`, with SVG schematics.

## Technical Context

**Language/Version**: Rust, edition 2024, stable, MSRV 1.95

**Primary Dependencies**: existing only (eframe/egui 0.37, rfd, serde, serde_json, thiserror). The
tool runs ngspice as a child process, as the feature 010 generator does. No new dependency.

**Storage**: plain model files and a CSV report under `models/`; no change to the circuit file
format

**Testing**: `cargo test` (files, report, headers, manual rules); `ngspice-tests` feature for
ngspice runs; egui_kittest with a fake file dialog for the picker start folder

**Target Platform**: desktop; verified on Linux with ngspice 47

**Project Type**: desktop application over a GUI-free core library, plus a maintainer tool

**Performance Goals**: no drawn element changes, so no new frame-time budget; whole verification about an hour with four jobs (R10); test-time ngspice checks about two minutes

**Constraints**: source files are untrusted input (feature 023 R5 safety rules apply unchanged);
no network; the build and tests must not need the source library

**Scale/Scope**: 1,984 source files, 65,824 parts; tens of megabytes of bundled text; 12 categories

## Constitution Check

*Checked before research and again after design.*

| Principle | Status | How |
|-----------|--------|-----|
| I English | Pass | Artifacts, messages and the manual in English; source notices are copied unchanged as third-party text (some Spanish or Russian comments), not project text |
| II Rust | Pass | Tool and changes in Rust; no `unsafe`; no new dependency |
| III Idiomatic | Pass | Closed sets (`Category`, `Correction`, `Outcome`) as enums; typed errors; the tool returns `Result` from `main` |
| IV SOLID | Pass | Classification, corrections, test circuits and the ngspice runner are separate modules; the runner is a trait so the tool's unit tests need no ngspice; the core change is one read-only method |
| V Tests | Pass | Unit tests for classification, corrections, names and report writing; integration tests over `models/` without ngspice; `ngspice-tests` for whole-file loads, a 300-part sample, SC-005 and SC-006 circuits with recorded expected values (R9, R10) |
| VI Modular | Pass | Generation is an example of the core crate; the core library is not changed (R2); the GUI only passes a start folder and shows a path |
| VII Version | Pass | PATCH increment on each commit |
| VIII Manual | Pass | New page `kicad-models.md` with two SVG figures and one screenshot; `file-components.md`, `model-library.md`, README and `docs/maintaining.md` updated |
| IX Identity | Pass | Review: the icon and thumbnail show the constellation, symbols and a waveform and name no part set; expected unchanged; to be confirmed at the end |
| X Responsive | Pass | No element is added or drawn differently; the picker is native and outside the frame loop. Recorded: no new frame-time test is needed |
| Reference source | Pass | Qucs-S not involved; the 023 behavior reused is RigelSpice's own |
| License | Pass with approval | The models have no single license. The maintainer approved including them on 2026-12-17 (spec Assumptions, R12); recorded here as the constitution requires. Notices kept per file; exclusion list for objections |

Re-checked after design: unchanged, no violations.

## Project Structure

### Documentation (this feature)

```text
specs/036-kicad-model-library/
├── plan.md  research.md  data-model.md  quickstart.md
├── contracts/   maintainer-tool.md, bundled-library.md, user-interface.md
└── tasks.md     (from /speckit-tasks)
```

### Source Code (repository root)

```text
models/                                   new: generated bundled library, README.md, REPORT.csv
crates/rigelspice-core/
├── examples/kicad_library/               new maintainer tool
│   ├── main.rs        options, orchestration, output folder swap
│   ├── scan.rs        source parts, notices
│   ├── category.rs    R5 rules
│   ├── correct.rs     R4 corrections
│   ├── circuit.rs     R3 test circuits
│   ├── runner.rs      ngspice runs behind a trait, time limit, pass rule
│   ├── write.rs       bundled files, REPORT.csv, README.md
│   └── excluded.txt   maintainer exclusions
├── tests/kicad_models.rs                 new: files, headers, report (no ngspice)
├── tests/kicad_models_sim.rs             new: ngspice-tests checks (R10)
└── tests/data/kicad/                     555 astable, 1N4148 and LM358 netlists, expected values
src/
├── platform/file_dialogs.rs              pick_model_file(start folder)
├── platform/model_folder.rs              new: find the model folder (R7)
└── ui/file_component_dialog.rs           pass the start folder
tests/file_components.rs                  picker start folder (fake dialogs)
docs/manual/kicad-models.md, images/kicad-555-astable.svg, images/kicad-555-waveform.svg,
images/kicad-device-lm555.png
```

**Structure Decision**: the existing two-crate workspace plus a top-level `models/` data folder.

## Delivery Order

1. Reading top-level `.model` lines through `ModelFile::block`, with tests.
2. Tool modules with unit tests and a fake runner; then real runs on one source folder.
3. Full generation; review `REPORT.csv` (category sample, exclusion reasons); commit `models/`.
4. Integration tests over `models/`; `ngspice-tests` checks.
5. Model folder lookup and picker start folder, with tests.
6. Manual page, SVG figures, screenshot scene; links from other pages; README and maintaining.md.
7. Identity review; record the outcome here.

## Risks

| Risk | Handling |
|------|----------|
| SC-003 (80 % in named folders) not reached | The sample shows 96 % for Transistor and 95 % for Manufacturer but 68 % for Diode (25 parts); measure after step 2 on those folders; add corrections only of the two allowed kinds, else report and discuss lowering the target |
| Category rules put parts in the wrong folder | Rule recorded per part; review a sample of each rule's output in step 3; adjust keyword lists |
| Repository grows by tens of megabytes | Accepted in the spec; deterministic output keeps later diffs small |
| A part passes the operating point but misbehaves in real circuits | Stated in the manual; the report lets a user see how it was checked; functional tests for the parts the manual and success criteria use |
| ngspice version other than 47 | The tool refuses to run; the test-time checks state the version they expect |
| Parts that need a definition from another file | Excluded with the name of what is missing; cross-file resolution is out of scope |

## Complexity Tracking

No violations.

## Outcome of Implementation (2026-12-17)

**Generation** (KiCad SPICE Library `3d7c89f`, ngspice-47, four to six jobs, about 12 minutes):

| | Parts |
|--|------:|
| In the source (2,073 files) | 63,993 |
| Bundled | 51,669 (80.7 %) |
| … with no mode | 46,089 |
| … with `ltps` | 5,578 |
| … with `ps` | 2 |
| Excluded: fails in ngspice | 7,963 |
| Excluded: needs a definition from another file | 3,025 |
| Excluded: unknown model type (mostly PSpice `ako:`) | 531 |
| Excluded: duplicate within file | 452 |
| Excluded: cannot be copied | 306 |
| Excluded: refused content | 36 |
| Excluded: time limit | 9 |
| Excluded: unusable name | 2 |

Bundled by category: Diodes 10,081; Bipolar Transistors 7,842; MOSFETs 7,892; JFETs 2,238; Op-Amps
5,007; Comparators 203; Timers 14; Voltage Regulators 63; Optocouplers 70; Digital Logic 433;
Thyristors and Switches 2,979; Other 14,847. `models/` holds 2,114 files, 38 MB.

**SC-003**: of the parts in the source folders `Manufacturer`, `Diode`, `Transistor` and
`Operational Amplifier`, 6,942 of 7,376 (94.1 %) are bundled. Per folder: Manufacturer 98.6 %,
Transistor 99.3 %, Operational Amplifier 4 of 4, Diode 76.6 %. The Diode folder's shortfall is real:
360 parts of `Diode/zener.lib` lack their `DR` model, which the file itself marks "Probably corrupt
model".

**SC-001**: `--check` ran 53,783 times (2,114 whole files and the 51,669 bundled parts) with no
failure.

**Category review (T022)**: the first generation left 21,393 parts in Other. Three changes moved
6,546 of them: reading up to 16 comment lines above a part (vendor op-amp headers run to 10 lines),
the keyword `inverting` (the pin legend of PSpice macro-models) and pieces of file names
(`StThyrTriac`, `CoolMOSsimp`, `LTC_ampliop`, `transil`). AMP Incorporated connector libraries
(`OPPINRA.LIB`, `amp.lib`) were checked and stay in Other. Other now holds mainly passive parts
(Würth capacitors and inductors, resistors, thermistors, varistors), connectors and the mixed IC
libraries of Linear Technology and Fairchild, whose parts carry no keyword.

**Differences from the design**

- Bundled file headers carry no date, so that a second generation changes nothing; the date of the
  generation is in `models/README.md` only.
- `REPORT.csv` also has rows of kind `file` for files that could not be read or hold no part, and a
  name defined twice in a file has a second row, "duplicate within file".
- When a source file defines one sub-circuit name twice, the definition copied by the SPICE library
  device (feature 023) holds both; ngspice uses the first. The tool checks the part as copied, and
  `--check` runs each name once.
- Source text is read with every line end written `\n`; one source file uses bare `\r`.
- The model folder is also found beside the executable and in `../share/rigelspice/models`, for a
  future package; today `cargo run` and `cargo install --path .` use the source tree's.

- The top-level `.model`, `.param` and `.func` lines are read by the tool (`toplevel.rs`, through
  `ModelFile::block`), not by a new `ModelFile::models()` in the core. With `models()` in the core,
  the release test `measuring_a_million_points_is_fast` (feature 003) took about 39 ms instead of
  15 ms against its 30 ms limit, although it never calls it. An empty function in its place changed
  nothing; one codegen unit, aligned branches, `#[cold]` and a rewrite did not help. The cause is not
  known; the measuring loops are sensitive to unrelated code in the crate. The tests include
  `toplevel.rs` by path.
- The release test `the_signal_list_keeps_60_fps_with_1000_signals` (feature 004) opens the list
  in 17 to 18 ms against 16.7 ms on this machine, also at `HEAD` before this feature; it is not
  changed here.

**Not covered**: parts that need a definition from another file of the source library (3,025) are
excluded; resolving them across files is future work.

**Identity review (Principle IX)**: the icon and the thumbnail show the Orion constellation drawn as
a circuit, with resistor and waveform elements, and name no part set or library. A model library
does not make them inaccurate or incomplete; nothing changes.
