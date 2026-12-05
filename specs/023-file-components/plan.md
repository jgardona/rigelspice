# Implementation Plan: File Components

**Branch**: `feature/file-components-implementation` | **Date**: 2026-12-04 | **Spec**: [spec.md](spec.md)

**Input**: Feature specification from `/specs/023-file-components/spec.md`

## Summary

Four components whose behavior comes from a file or from typed entries (SPICE library device, SPICE
netlist file, SPICE generic device, XSPICE generic device), a "File components" panel section with
original icons, and a gallery of 28 symbols ported from Qucs-S for library devices.

The core reads a model file once, keeps only the definitions the chosen part needs, and wraps them
in a subcircuit of their own, so names from different files cannot clash (research R2). That text
is saved in the circuit. For a run it is handed to ngspice as an include file, so the "libraries"
compatibility modes still translate it (R3).

## Technical Context

**Language/Version**: Rust, edition 2024, stable, MSRV 1.95

**Primary Dependencies**: existing only (eframe/egui 0.37, rfd, serde_json, thiserror). No new one.

**Storage**: circuit files (`.cir` with annotations), new format version 6; model files read only

**Testing**: `cargo test`; ngspice tests behind `ngspice-tests`; egui_kittest; release frame-time tests

**Target Platform**: desktop; verified on Linux with ngspice 47

**Project Type**: desktop application over a GUI-free core library

**Performance Goals**: 95th percentile frame time at most 16.7 ms (SC-005)

**Constraints**: offline; model files are untrusted input; reading and parsing off the UI thread

**Scale/Scope**: files up to 16 MiB and thousands of parts; symbols of 40 pins and more; include
depth 10

## Constitution Check

| Principle | Status | How |
|-----------|--------|-----|
| I English | Pass | All artifacts and messages in English |
| II Rust | Pass | No `unsafe`, no new dependency |
| III Idiomatic | Pass | Typed errors; validated types with private fields; Qucs behavior re-expressed |
| IV SOLID | Pass | Parsing takes a file-reader trait, so the core has no hidden I/O and tests need no disk |
| V Tests | Pass | Unit tests beside modules; integration tests per component and for the file format |
| VI Modular | Pass | `external` and `gallery` modules in the core; GUI only draws and asks |
| VII Version | Pass | PATCH increment on each commit |
| VIII Manual | Pass | New page `docs/manual/file-components.md` with illustrations; panel, files and troubleshooting pages updated |
| IX Identity | Pass | Review: the artwork shows symbols and a waveform and names no component set, so no change is expected; confirm at the end |
| X Responsive | Pass | Background parsing; virtualized part list; tests for panel, dialog, list, 40-pin symbol, gallery |
| Reference source | Pass | Sources cited in the spec and research; gallery source and copyright recorded |
| License | Pass | Gallery symbols from GPL-2.0-or-later Qucs-S; no maker's model is distributed; test models are written for this project |

Re-checked after design: unchanged, no violations.

## Project Structure

### Documentation (this feature)

```text
specs/023-file-components/
├── plan.md  research.md  data-model.md  quickstart.md
├── contracts/   model-files.md, circuit-file.md, user-interface.md
└── tasks.md     (from /speckit-tasks)
```

### Source Code (repository root)

```text
crates/rigelspice-core/src/
├── external/          new: source.rs (read, decode, includes), parse.rs, closure.rs,
│                      safety.rs, definition.rs
├── gallery.rs         new: the 28 symbols (terminals and drawing primitives)
├── schematic/component/file.rs   new: parameters of the four components
├── schematic/component/mod.rs    kinds; terminals() borrows from self
├── netlist/           external sections, element lines
├── document/external_format.rs   new: sections and annotations, version 6
├── check.rs           missing definition, unconnected pins
└── sim/               RunRequest carries the include text
src/
├── ui/component_bar.rs, icons.rs      new group and icons
├── ui/file_component_dialog.rs        new
├── ui/symbol_gallery.rs               new
├── ui/canvas/symbols/{boxed,gallery}.rs  new drawing
└── platform/file_dialogs.rs           pick a model file
tests/ and crates/rigelspice-core/tests/   integration and performance tests, test model files
docs/manual/file-components.md
```

**Structure Decision**: the existing two-crate workspace.

## Delivery Order

1. Terminal refactor (no behavior change).
2. Core: model file reading, closure, safety, definitions (US1).
3. Component, netlist, include at run time, circuit file (US1).
4. Panel section, icons, dialog (US1, US2): first usable state.
5. Netlist file, generic and XSPICE generic devices (US3).
6. Gallery and pin assignment (US4).
7. Manual, identity review, performance tests.

## Risks

| Risk | Handling |
|------|----------|
| Real vendor files use syntax the closure does not recognize | Keep top-level `.param`/`.func`; report unresolved names; validate with files of three makers kept outside the repository (SC-002) |
| `terminals()` change touches drawing, wiring and netlists | Do it first, alone, with the existing tests unchanged |
| A saved PSpice-syntax model run by ngspice alone needs a netlist mode | Documented limit, as compatibility modes are not saved in files |

## Complexity Tracking

No violations.

## Outcome of Implementation (2026-12-04)

**Identity review (Principle IX)**: the thumbnail and icon show the constellation, a resistor and a
waveform and name no component set. They remain accurate; nothing changes.

**Differences from the design**

- External definitions are marked in the netlist by two comment lines and moved into
  `external.inc` by the ngspice adapter, so `RunRequest` has no new field.
- A netlist block is stored as an ordinary one-subcircuit definition and shares all the code of the
  library device.
- Inside a subcircuit only an allow-list of directives is copied, which is stricter than R5.
- The four component types, their netlists and their file format were built together, not story by
  story.

**Changes to earlier features**

- The component panel has less space between rows, so that all components stay visible at
  1280 × 720. The Paintings group now needs scrolling in windows lower than about 870 points
  (feature 007 FR-008 allows scrolling); its tests use a window 900 points high.
- Tests that enumerate every component kind leave out the file components, which need files.
- The newest file format version is 6.

**Not covered**: with a netlist block, the node list of an unusual element (for example `K`, `Y`
or `P`) is not recognized, so its nodes are not offered as terminals.

