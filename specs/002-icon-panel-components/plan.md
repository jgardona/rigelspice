# Implementation Plan: Icon Component Panel and Extended ngspice Components

**Branch**: `feature/complete_right_panel` | **Date**: 2026-11-28 | **Spec**: [spec.md](spec.md)

**Input**: Feature specification from `specs/002-icon-panel-components/spec.md`

## Summary

The right-hand component bar becomes a panel of 33 icon buttons in five groups, and RigelSpice
gains 21 component kinds: pulse and piecewise-linear voltage sources, four current sources, two
behavioral sources, four diodes, two bipolar and two MOS transistors, four controlled sources and an
ideal op-amp. The feature also fixes netlist errors that occur today when a value is a parameter
name without braces.

Approach:

- **Model**: extend the closed `ComponentKind` and `ComponentParams` enums, with shared parameter
  structs, `DeviceModel` for built-in or external models, and terminals taken from the parameters
  (the MOSFET bulk can be exposed).
- **Fix first**: line forms that ngspice accepts for parameter names (research R16), with
  regression tests.
- **Netlist**: new element lines, per-instance model and subcircuit definitions, and generated
  zero-volt sense sources for F and H, all through one collision-free name allocator.
- **Files and import**: format version 2 with two new annotation keys; the netlist stays the source
  of truth.
- **UI**: icons drawn by the same code as the canvas symbols, in a custom accessible button; popup
  controls for model choice, bulk, points and expressions.

Decisions and their ngspice evidence are in [research.md](research.md).

## Technical Context

**Language/Version**: Rust, edition 2024, stable toolchain (MSRV 1.95)

**Primary Dependencies**: unchanged (`eframe`/`egui` 0.37, `egui_plot` 0.38, `rfd` 0.18, `serde`,
`serde_json`, `thiserror`; `egui_kittest` for tests). **No new dependency.**

**Storage**: `.cir` documents, format version 2, reading versions 1 and 2
([contracts/file-format.md](contracts/file-format.md))

**Testing**: `cargo test`; core unit tests beside the code, integration tests with fixtures,
`ngspice-tests` end-to-end runs, `egui_kittest` UI tests, release-mode performance tests

**Target Platform**: Linux desktop (acceptance); Windows and macOS not gated

**Project Type**: desktop application (core library crate plus app crate with a thin binary)

**Performance Goals**: edits visible within 100 ms with 200 components of mixed kinds (SC-008)

**Constraints**: saved files run unchanged in ngspice; version 1 files open unchanged; no `unsafe`;
all 33 panel items visible at 1280 × 720 (SC-001)

**Scale/Scope**: 29 component kinds (8 today) plus text blocks and 3 tools

## Constitution Check

*GATE: Must pass before Phase 0 research. Re-check after Phase 1 design.*

| Principle | Status | Evidence |
|-----------|--------|----------|
| I. English | PASS | All artifacts, identifiers and UI text are in English. |
| II. Rust | PASS | Rust only, stable, edition 2024, no `unsafe`, no new dependency. |
| III. Idiomatic | PASS | `DeviceModel<P>`, `ModelName`, `Expression` and `FieldKind` make invalid states unrepresentable and remove the string special case on `control`. New errors are enum variants. Qucs-S geometry is re-expressed as Rust drawing code, not transliterated classes. |
| IV. SOLID | PASS | Closed sets stay enums with exhaustive matching. Growing modules are split by component family (SRP). Panel grouping and icons stay in the UI crate; the core has no presentation data beyond names. No new trait. |
| V. Tests | PASS | Each behavior has unit tests and, for the file format, import and UI, integration tests. Numeric expectations record their source (ngspice-47 on hand-written netlists, or analytical) and tolerance. Tests of superseded 001 behavior are updated with the reason. |
| VI. Modular | PASS | Logic stays in the core; dependencies still point from UI to core. No new crate. |
| VII. SemVer | PASS | The first commit writing format 2 moves to `0.2.0`; every other commit increments the patch number (research R15). This also applies to the commit that adds these planning documents. |
| Qucs-S reference | PASS | Symbols cite their Qucs-S files, keep copyright notices, and the files are GPL-2.0-or-later (research R14). Qucs-S is not modified or needed to build. |
| License | PASS | No dependency change. Translated geometry is license compatible. |
| Workflow gates | PASS | Listed in [quickstart.md](quickstart.md). |

**Gate result**: PASS.

**Post-design re-check (after Phase 1)**: PASS. The data model and contracts add no dependency,
crate or trait.

## Project Structure

### Documentation (this feature)

```text
specs/002-icon-panel-components/
├── spec.md
├── plan.md              # This file
├── research.md          # Phase 0
├── data-model.md        # Phase 1
├── quickstart.md        # Phase 1
├── contracts/           # Phase 1: changes to the 001 contracts
│   ├── file-format.md
│   ├── netlist-generation.md
│   ├── netlist-import.md
│   └── ui.md
├── checklists/requirements.md
└── tasks.md             # Phase 2 (/speckit-tasks)
```

### Source Code (repository root)

`+` new, `~` changed, `>` split into a directory module.

```text
crates/rigelspice-core/src/
├── schematic/
│   ├── component/            > from component.rs
│   │   ├── mod.rs              ComponentKind, ComponentParams, ParamMeta, Terminal
│   │   ├── passive.rs          R, C, L, switches, ground
│   │   ├── source.rs           independent and behavioral sources, PwlPoint, Expression
│   │   ├── semiconductor.rs    DeviceModel, ModelName, diode, BJT, MOSFET
│   │   └── controlled.rs       E, G, F, H, op-amp
│   ├── designator.rs         ~ (next_free callers pass all taken names)
│   ├── mod.rs                ~ taken designators
│   ├── edit.rs               ~ paste and rename rules
│   └── validate.rs           ~ new field errors
├── connectivity.rs           ~ terminals from parameters
├── check.rs                  ~ three new warnings, wider control check
├── netlist/
│   ├── names.rs              + generated-name allocator, defined `.param` and `.model` names
│   ├── writer.rs             ~ new lines and definitions, letter order
│   ├── elements/             > from elements.rs: mod, source, device, controlled, model
│   ├── import.rs             ~ model absorption, sense sources, hints
│   └── layout.rs             ~ terminals from parameters
└── document/format.rs        ~ version 2, `k` and `bulk`, reconstruction

crates/rigelspice-core/tests/
├── file_roundtrip.rs         ~ every kind, version 1 fixture
├── import.rs                 ~
├── ngspice_e2e.rs            ~
├── performance.rs            ~
└── data/{netlists/equiv,import,files}/   + fixtures

src/
├── app.rs                    ~ panel wiring only if signatures change
└── ui/
    ├── component_bar.rs      ~ groups, items, icon buttons
    ├── icons.rs              + tool icons and fitting a symbol into a button
    ├── canvas/
    │   ├── symbols/          > from symbols.rs: mod, passive, source, semiconductor, controlled
    │   └── interaction.rs    ~ ghost preview, hit boxes
    └── param_dialog.rs       ~ draft state and new controls

tests/
├── component_panel.rs        + panel layout, highlight, click and drag
├── param_dialog.rs           ~ new controls
└── editing.rs, simulate.rs   ~
README.md                     ~ feature list
```

**Structure Decision**: the existing two-crate workspace. The three splits keep each module to one
reason to change as the number of kinds more than triples.

## Delivery Order

Each step builds and passes the gates, following the story priorities.

0. **Defect fix**: parameter names (FR-025) for the existing components, with regression tests that
   fail first. It is a separate patch commit that can ship alone. New kinds follow the same rules
   as they are added.
1. **Preparation**: split modules, move terminals to the parameters, add the name allocator, with no
   behavior change.
2. **US1 icon panel** with the existing 8 kinds. Usable on its own.
3. **Format version 2** and the shared file round-trip scaffolding.
4. **US2 semiconductors**, then **US3 sources**: for each family, model, symbol and icon, popup,
   writer, loader and tests.
5. **US4** controlled sources, behavioral sources and op-amp, with the new checks.
6. **US5 import** of foreign netlists, then the README and quickstart validation.

## Risks

| Risk | Handling |
|------|----------|
| Icons hard to tell apart at 40 points | Check M1 after step 2 and again after each family; adjust geometry or button size while keeping SC-001 |
| Loader rules for models, sense sources and op-amps interact | Round-trip tests per kind from the first family onward, including hand-edited files |
| The R, C and L line form depends on text blocks | Golden tests for parameter, model reference and undefined name |
| A large change touches every `match` on kinds | Step 1 isolates the refactoring; the compiler lists missed cases |

## Complexity Tracking

No constitution violations.
