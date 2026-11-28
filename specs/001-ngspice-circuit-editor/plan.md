# Implementation Plan: ngspice Circuit Editor

**Branch**: `001-ngspice-circuit-editor` | **Date**: 2026-11-27 | **Spec**: [spec.md](spec.md)

**Input**: Feature specification from `specs/001-ngspice-circuit-editor/spec.md`

## Summary

RigelSpice is a desktop schematic editor and frontend for ngspice, in the style of LTspice. Users
draw circuits from a right-hand component bar (R, C, L, DC and AC sources, voltage- and
current-controlled switches, ground, and text blocks), edit parameters in a popup, and run ngspice
as a batch child process. Results appear in an oscilloscope-style plot pane with X and Y cursors.
The plot pane is docked top by default and can move to bottom, left or right.

Documents are saved as plain ngspice netlists with the drawing kept in `*@rigel` comment
annotations, so every saved file runs directly in ngspice. Opening a hand-written netlist imports
it with automatic placement.

Technically, the work is split into a GUI-free core crate and the egui application crate:

- **Core crate**: schematic model, connectivity, netlist writer and reader, file format,
  pre-simulation checks, the simulator port with its ngspice adapter, the raw file reader, and
  measurement math.
- **Application crate** (`eframe`/`egui`, `egui_plot`): the user interface.

## Technical Context

**Language/Version**: Rust, edition 2024, stable toolchain (MSRV 1.95, set by eframe 0.37 and
egui_plot 0.38; development on 1.100.0)

**Primary Dependencies**:

- *Application crate*: `eframe` 0.37 (with the `persistence` feature), `egui` 0.37 (re-exported by
  eframe), `egui_plot` 0.38 and `rfd` 0.18
- *Core crate*: `serde_json` 1 and `thiserror` 2. The file annotations are built and read as
  `serde_json::Value`, so the core needs no `serde` derive (found during implementation; the
  unused dependency was removed).
- *App crate*: also `serde` 1.0.229 (the latest release, with `derive`), for `Settings`
  persistence.
- *Development*: `egui_kittest` 0.37

Justifications are in [research.md](research.md) R1, R2, R5, R11 and R12. The license review is in
R13.

**Storage**: documents are `.cir` files ([contracts/file-format.md](contracts/file-format.md)).
App settings (ngspice path, dock side, plot size) go to eframe persistence in the platform config
directory.

**Testing**: `cargo test`

- Core unit tests sit beside the code.
- Core integration tests use fixture files.
- The `ngspice-tests` feature runs end-to-end checks against a real ngspice (included in the
  `--all-features` gate).
- App UI tests use `egui_kittest` with a fake simulator and fake file dialogs.
- Timing tests (`crates/rigelspice-core/tests/performance.rs`) are ignored in debug builds with a
  reason and run in the gate with
  `cargo test --release -p rigelspice-core --test performance -- --include-ignored`.

**Target Platform**: Linux desktop (Wayland or X11) is the acceptance platform. Windows and macOS
are expected to work because eframe and rfd are cross-platform, but they are not gated.

**Project Type**: desktop application (Cargo workspace: core library crate plus app crate with a
thin binary)

**Performance Goals**:

- An editing action is visible within 100 ms for 200 components (SC-009).
- The UI responds within 100 ms during a run and while dragging cursors on 1,000,000 points
  (SC-006).
- Results appear within 1 s of ngspice exiting (SC-005).

**Constraints**:

- ngspice must run as a child process (user mandate). No `unsafe`, no FFI.
- The UI thread never blocks on I/O or on the simulator.
- Saved files must run unchanged in ngspice.
- Dependency licenses must be compatible with GPL-3.0-or-later (see the Constitution Check).

**Scale/Scope**:

- One document at a time
- 8 component kinds plus text blocks
- Schematics of up to a few hundred components
- Result sets of up to about 10⁶ points per vector

## Constitution Check

*GATE: Must pass before Phase 0 research. Re-check after Phase 1 design.*

| Principle | Status | Evidence |
|-----------|--------|----------|
| I. English | PASS | All artifacts, identifiers and UI text are in English. |
| II. Rust | PASS | Rust only, stable toolchain, edition 2024. No `unsafe`, because the child-process design avoids FFI. Each new dependency is justified in research.md. |
| III. Idiomatic | PASS | Invariants are encoded in types: `Segment::new` enforces orthogonality, plus the `Designator` and `NodeName` newtypes, the `ComponentParams` enum per kind, and the `RunStatus` state machine. Errors use `thiserror` enums, and core code has no `unwrap` on input. Gates are fmt and clippy `-D warnings`. |
| IV. SOLID | PASS | **SRP**: one module per concern (see the structure below). **OCP**: the component kinds form a closed set, so an enum with exhaustive matching is used, which the constitution allows. **LSP**: the `Simulator`/`RunHandle` contract is documented in [contracts/simulator.md](contracts/simulator.md) and shared by the fake and the real adapter. **ISP**: two small traits (`Simulator`, `RunHandle`) plus the app-side `FileDialogs`. **DIP**: the UI depends on `dyn Simulator` and `dyn FileDialogs`, which are injected in `main.rs`. Core domain modules do not depend on `sim::ngspice` or on egui. Every trait has a second implementation (a test fake), so none is speculative. |
| V. Tests | PASS | Unit tests sit beside the code. `tests/` holds integration tests for the file format reader and writer, import, the raw reader and UI flows. Tests that need ngspice are behind the `ngspice-tests` feature, so unit tests stay free of external processes. Every numeric test records the source of its expected value (analytical, or ngspice-47 on a hand-written netlist) and its tolerance. |
| VI. Modular | PASS | All logic is in library crates. `src/main.rs` only wires `NgspiceSimulator`, `RfdDialogs` and `eframe::run_native`. Dependencies are acyclic: app → core, and inside core `sim::ngspice` → `sim` port. The core is a separate crate because it has different dependencies (no egui), and the compiler then enforces the boundary (Principle VI, SHOULD). |
| VII. SemVer | PASS | Both crates take their version from `[workspace.package] version`. Every commit increments it. The first commit establishes `0.1.0`. |
| Qucs-S reference | PASS | Component parameters were checked against `../qucs_s/qucs/components/{resistor,capacitor,inductor,volt_dc,volt_ac,switch,ground}.cpp`, and simulator integration against `../qucs_s/qucs/extsimkernels/ngspice.cpp`. No Qucs-S code is copied. |
| License | PASS | The project license changed to **GPL-3.0-or-later** by maintainer decision on 2026-11-27 (constitution 2.0.0; `Cargo.toml` and `LICENSE` updated). The direct dependencies are MIT or MIT/Apache dual-licensed. The Apache-2.0-only transitive crates from the eframe/winit stack (research R13) are compatible with GPL-3.0, so no further approval is needed. |
| Workflow gates | PASS | fmt, clippy, `test --all-features` and the version bump are listed in [quickstart.md](quickstart.md). |

**Gate result**: PASS on every principle. The license blocker was resolved by moving the project to GPL-3.0-or-later.

**Post-design re-check (after Phase 1)**: unchanged. The data model, contracts and structure add no
new dependencies or violations.

## Project Structure

### Documentation (this feature)

```text
specs/001-ngspice-circuit-editor/
├── plan.md              # This file
├── research.md          # Phase 0
├── data-model.md        # Phase 1
├── quickstart.md        # Phase 1
├── contracts/           # Phase 1
│   ├── file-format.md
│   ├── netlist-generation.md
│   ├── netlist-import.md
│   ├── simulator.md
│   └── ui.md
└── tasks.md             # Phase 2 (/speckit-tasks)
```

### Source Code (repository root)

```text
Cargo.toml                       # [workspace] + [workspace.package] version + root package `rigelspice`
src/                             # app crate `rigelspice` (lib + thin bin)
├── main.rs                      # wire NgspiceSimulator + RfdDialogs, run eframe
├── lib.rs
├── app.rs                       # RigelApp: eframe::App, frame orchestration, run polling
├── settings.rs                  # Settings, DockSide (persisted)
├── platform/
│   └── file_dialogs.rs          # FileDialogs trait + rfd implementation
└── ui/
    ├── menu.rs                  # File / Edit / Simulation menus + shortcuts
    ├── component_bar.rs         # right-hand palette
    ├── canvas/
    │   ├── mod.rs               # view transform, pan/zoom, grid
    │   ├── symbols.rs           # symbol drawing per ComponentKind
    │   ├── interaction.rs       # place, wire, select, move, rotate, label tools
    │   └── text_block.rs        # in-canvas text editing
    ├── param_dialog.rs          # parameter popup
    ├── plot_pane.rs             # egui_plot view, signal list, cursors, readouts
    ├── dock.rs                  # plot pane docking (Top/Bottom/Left/Right)
    └── dialogs.rs               # unsaved changes, errors, import report, warnings, log, netlist view
tests/                           # app UI integration tests (egui_kittest)
├── common/mod.rs                # FakeSimulator, FakeDialogs, harness()
├── simulate.rs
├── menus.rs
├── editing.rs
├── param_dialog.rs
└── dock_and_plot.rs

crates/rigelspice-core/
├── Cargo.toml                   # features: ngspice-tests
├── src/
│   ├── lib.rs
│   ├── units.rs                 # Value, SI parsing, engineering formatting
│   ├── geometry.rs              # GridPoint, Orientation, Segment
│   ├── schematic/
│   │   ├── mod.rs               # Schematic, ids
│   │   ├── component.rs         # ComponentKind, ComponentParams, param metadata, terminals
│   │   ├── designator.rs        # Designator, NodeName, auto-numbering
│   │   ├── validate.rs          # parameter and designator validation for the popup
│   │   └── edit.rs              # pure editing ops (place, move, rotate, delete, paste)
│   ├── history.rs               # snapshot undo/redo
│   ├── connectivity.rs          # union-find nets, node naming
│   ├── check.rs                 # pre-simulation warnings
│   ├── netlist/
│   │   ├── writer.rs            # generate()
│   │   ├── reader.rs            # line reader (continuations, comments, .control blocks)
│   │   ├── elements.rs          # element-line parsing → ComponentParams
│   │   ├── import.rs            # foreign netlist → Schematic + ImportReport
│   │   └── layout.rs            # deterministic auto-placement
│   ├── document/
│   │   ├── mod.rs               # Document state: schematic, path, dirty, history (no I/O)
│   │   ├── format.rs            # pure &str ↔ Schematic with *@rigel annotations (no fs)
│   │   └── io.rs                # atomic save (tmp + rename) and read; delegates to format
│   ├── sim/
│   │   ├── mod.rs               # Simulator, RunHandle, RunStatus, SimError
│   │   ├── results.rs           # ResultSet, PlotData, Vector, Complex64
│   │   ├── rawfile.rs           # raw reader (binary/ASCII, real/complex, multi-plot)
│   │   └── ngspice.rs           # child-process adapter
│   └── measure.rs               # interpolation, cursor readouts, min/max decimation
└── tests/
    ├── file_roundtrip.rs
    ├── import.rs
    ├── rawfile.rs
    ├── ngspice_e2e.rs           # #![cfg(feature = "ngspice-tests")]
    ├── performance.rs           # timing tests; ignored in debug builds, run with --release
    └── data/
        ├── netlists/equiv/      # hand-written per-kind reference netlists (SC-002)
        ├── import/              # foreign netlist fixtures (SC-010)
        └── raw/                 # ngspice-47 raw files
```

**Glossary** (the spec's terms on the left, the plan's and code's terms on the right):

- *editor space* = **canvas** (`ui::canvas`)
- *oscilloscope* = **plot pane** (`ui::plot_pane`)
- *visual netlist* = **schematic** (`Schematic`)
- *right bar* = **component bar** (`ui::component_bar`)
- *text box component* = **text block** (`TextBlock`)

**Structure Decision**: a two-crate Cargo workspace. `rigelspice-core` holds every behavior that
can be tested without a GUI. It is a separate crate because it has a different dependency set and
because that lets the compiler enforce "domain does not depend on UI" (constitution VI). The root
package `rigelspice` is the egui application. Its `main.rs` stays a thin entry point and all UI
logic is in its `lib`, so `egui_kittest` integration tests can drive it.

## Complexity Tracking

| Violation | Why Needed | Simpler Alternative Rejected Because |
|-----------|------------|-------------------------------------|
| *(none: the Apache-2.0-only dependency question was resolved by moving to GPL-3.0-or-later)* | | |
| Second crate in the workspace | The compiler enforces that the core has no GUI dependency; the two crates have different dependency sets | A single crate with module discipline only, rejected because nothing would stop a domain module from importing egui. |
