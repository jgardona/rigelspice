# Implementation Plan: Qucs-S Component Model Library

**Branch**: `feature/bring-component-library-to-rigelspice` | **Date**: 2026-11-29 | **Spec**: [spec.md](spec.md)

**Input**: Feature specification from `/specs/010-qucs-component-library/spec.md`

## Summary

Ship a library of about 3,200 Qucs-S parts inside RigelSpice, let the component dialog of a diode,
transistor or op-amp pick one from a searchable list, show its model code, and save the used model
definitions inside the circuit file.

RigelSpice does not convert Qucs-S models itself. A generator, run by the maintainer, asks
Qucs-S to write each part as an ngspice netlist, corrects the values Qucs-S misreads, keeps the
parts that pass simulation checks, and writes data files that are committed and built into the
program ([research R1 to R7](research.md)). A part chosen for a component travels with that component:
through undo, copy and paste, and into the saved file ([R8 to R10](research.md)).

## Technical Context

**Language/Version**: Rust stable, edition 2024, `rust-version` 1.95

**Primary Dependencies**: existing, plus `serde` (with `derive`) in `rigelspice-core` for reading
the library data. It is already built for the application crate and is MIT OR Apache-2.0.

**Storage**: library data as JSON files in `crates/rigelspice-core/library/`, built into the
program; circuit files gain format version 4, written only when a library part is used

**Testing**: `cargo test`; `ngspice-tests` feature for simulations; `egui_kittest` for the dialog,
its frame times and the manual pictures

**Target Platform**: as the application (Linux desktop; ngspice-47 for recorded results)

**Project Type**: desktop application with a core library

**Performance Goals**: 95% of frames within 16.7 ms while opening, scrolling and searching the
longest list (1,295 N-channel MOS parts) and while showing model code

**Constraints**: building, testing and running need neither `../qucs_s` nor a Qucs-S program;
reading the library never blocks a frame; a saved circuit runs with ngspice alone

**Scale/Scope**: 3,222 parts from 20 Qucs-S libraries (398 diodes, 796 NPN, 547 PNP,
1,295 N-channel and 160 P-channel MOS, 26 op-amps); 2.8 MB of data
([source inventory](source-inventory.md)); the optimized program grew from about 40 MB to 44 MB

## Constitution Check

*GATE: constitution 2.2.0. Passes before Phase 0 and after Phase 1.*

| Principle | Status | How the design meets it |
|-----------|--------|-------------------------|
| I. English | Pass | code, data keys and messages in English; part descriptions are copied as Qucs-S has them |
| II. Rust | Pass | product and generator in Rust; no `unsafe`; `serde` justified above |
| III. Idiomatic | Pass | built-in, external and library models are enum variants; Qucs-S conversion code is not transliterated |
| IV. SOLID | Pass | the dialog reads the library through plain data; the generator takes the Qucs-S and ngspice program paths as inputs |
| V. Tests | Pass | unit and integration tests per layer; reference results with sources and tolerances |
| VI. Modular | Pass | new core module `library`; new interface module for the picker; the user interface depends on the core only |
| VII. Versioning | Pass | `0.4.0`: the public types of the core change incompatibly; one increment for each further commit |
| VIII. Manual | Pass | see below |
| IX. Identity | Pass | see below |
| X. Responsive | Pass | list draws visible rows only; library read away from the interface; frame test on the longest list |
| Reference source | Pass | sources cited in research and in the data files; Qucs-S not modified; build and tests independent of it |
| License | Pass | eleven parts with unclear terms are included on the maintainer's approval, recorded below |
| Workflow | Pass | specification and plan precede implementation; tasks include manual and identity work |

**Manual impact**: a new page `docs/manual/model-library.md` (choosing a part, searching, showing a
model, op-amp supplies, which families and libraries are covered) with screenshots of the list and
of the model window; updates to `components.md`, `files.md`, `troubleshooting.md`, the manual index
and the stated version.

**Identity review**: the icon and thumbnail show the star, the constellation and generic circuit
elements. A model list adds nothing they depict: expected outcome is no change.

Reviewed against the finished feature on 2026-11-29: `assets/identity/thumbnail.png` and the icon
show the name, a short description of the application, the constellation drawn as a circuit, a
resistor and a waveform. The model library makes none of this inaccurate or incomplete: **no
change**, so nothing needs to be published in the repository settings.

**License**: library data is derived from Qucs-S files distributed under GPL-2.0-or-later, so it is
usable under GPL-3.0-or-later. The data folder carries a notice naming the Qucs-S revision and
source files. Part descriptions and model comments keep their author, source and manufacturer
lines.

**Maintainer approvals** (jgardona, 2026-11-29). These parts have no stated license or origin of
their own ([research R6](research.md)). The maintainer approves including them because they are
distributed in Qucs-S, a GPL project:

| Parts | Source file | What is unclear |
|-------|-------------|-----------------|
| `TL071` | `library/SpiceOpamp.lib` | names an outside author and web site, no license |
| `MAX495`, `ad822`, `OP491`, `LF356` | `library/SpiceOpamp.lib` | look like vendor macromodels; origin not stated |
| `TIP140`, `TIP141`, `TIP142`, `TIP145`, `TIP146`, `TIP147` | `library/BJT_Darlington.lib`, `library/BJT_Darlington/DarlingtonTIP14X.cir` | file says "From file TIP140.LIB"; origin not stated |

Remaining risk, accepted with the approval: distribution inside Qucs-S does not by itself show that
an original author granted GPL terms. If an owner objects, the part is added to the exclusions and
the data regenerated; circuits already saved keep their copy. The `TL071` author's site refused the
connection on 2026-11-29, so its terms could not be checked.

## Design

### Data flow

```text
Qucs-S library/*.lib ──► generator ──► qucs-s (netlist export) ──► ngspice (checks)
                              │
                              ▼
      crates/rigelspice-core/library/*.json  (committed, built in)
                              │
  component dialog ◄── library module ──► component ──► netlist and circuit file
```

### Order of delivery

1. Generator, data files, notice, exclusion record and data tests.
2. Core: library module, model variants, netlist and file format, proven with diodes (US1).
3. Dialog list with search and selection (US1).
4. "Show model" window (US2).
5. Zener, Schottky, LED, transistors, MOS and op-amp supply terminals (US3).
6. Reference comparisons, frame test, manual, identity review, version.

### Risks

| Risk | Response |
|------|----------|
| A part passes the generic check but behaves wrongly | the reference comparison covers each library; a reported part is corrected from a reliable source or excluded |
| An owner objects to an approved part | exclude it and regenerate (see License) |
| Another ngspice version rejects a part | the simulation test names it; recorded results state ngspice-47 |
| Qucs-S changes its libraries or export | data is committed; regenerate deliberately and review the difference |
| The op-amp's new terminals touch existing wires | they connect as any terminal does; the change is visible and one undo reverts it |
| Reading 3 MB of data is slow on a weak machine | read in the background; the dialog says it is loading |

## Project Structure

### Documentation (this feature)

```text
specs/010-qucs-component-library/
├── plan.md
├── research.md
├── data-model.md
├── source-inventory.md
├── quickstart.md
├── contracts/
│   ├── library-data.md
│   ├── circuit-file.md
│   └── ui.md
└── tasks.md             # created by /speckit-tasks
```

### Source Code (repository root)

```text
crates/rigelspice-core/
├── library/                       # new: NOTICE.md, EXCLUDED.md and one .json per Qucs-S library
├── examples/model_library/        # new: the generator (run by hand; unit tests enabled)
├── src/library/                   # new: catalog, built-in data, list rows, part status
├── src/schematic/component/       # part types; model variants; op-amp supply terminals
├── src/netlist/                   # element lines and definitions of library parts
├── src/document/format.rs         # version 4: part sections and placement keys
└── tests/
    ├── library.rs                 # new: data rules
    ├── library_circuit.rs         # new: netlists and file round trip
    ├── library_sim.rs             # new: every part, and reference comparisons
    └── data/library_reference/    # new: Qucs-S netlists and recorded results
src/ui/param_dialog.rs             # model choice, picker and "Show model"
src/ui/part_picker.rs              # new: search field and virtualized grouped list
src/ui/model_window.rs             # new: read-only model code
src/ui/canvas/symbols/             # op-amp supply stubs and bounds
tests/model_library.rs             # new: dialog behavior
tests/model_library_performance.rs # new: frame times (release)
docs/manual/model-library.md       # new
```

**Structure Decision**: the existing workspace of the application and `rigelspice-core`. The library
is domain data and belongs to the core; only the list and the window are interface code.

## As Implemented

Differences from the design above, none of which changes the specification:

- Further files: `src/app/library.rs` (the library read in the background),
  `crates/rigelspice-core/src/netlist/parts.rs` (names of parts in a netlist) and
  `crates/rigelspice-core/src/document/part_format.rs` (part sections of a file).
- The element name and the element line of a part are two functions, so that the netlist can make
  names unique between them.
- A part's definition may hold no `.include` or `.lib` line at any depth, not only at the top.
- The generator does not read the port positions of library symbols; Qucs-S's netlist gives the
  number of terminals.
- A library that cannot be read is reported in the status bar.
- After review on 2026-11-29 the model window shows the SPICE code only, wrapped to the window,
  and the library data no longer keeps the original Qucs-S code.

## Complexity Tracking

No violations.
