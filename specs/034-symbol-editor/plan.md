# Implementation Plan: Symbol Editor

**Branch**: `feature/symbol-editor` (spec directory `034-symbol-editor`) | **Date**: 2026-12-14 | **Spec**: [spec.md](spec.md)

**Input**: Feature specification from `/specs/034-symbol-editor/spec.md`

## Summary

Add a symbol model to the core crate, a `.rsym` file format, a **Symbol Editor** view beside the
schematic, and **From file…** in the symbol gallery. An existing symbol collection is converted to
`.rsym` files once, outside the repository. Coordinates are integers in 1/100 of a grid step. A
circuit embeds a copy of each applied symbol; the netlist is unaffected.

## Technical Context

**Language/Version**: Rust, edition 2024, stable toolchain

**Primary Dependencies**: `eframe`/`egui` 0.37, `serde`, `serde_json`, `thiserror`, `rfd`; no new
dependency

**Storage**: `.rsym` files (JSON); symbols embedded in `.cir` circuit files as annotation lines

**Testing**: `cargo test`, `egui_kittest` UI tests, release-only frame time tests

**Target Platform**: Linux desktop, as today

**Project Type**: desktop application with a GUI-free core crate

**Performance Goals**: 95th percentile frame time at most 16.7 ms with a 500-item, 64-pin symbol

**Constraints**: every cargo build and test runs memory-capped with two jobs (16 GB machine)

**Scale/Scope**: 1228 symbols to migrate; at most 26 pins among them, 64 allowed

## Constitution Check

| Principle | Result | How |
|-----------|--------|-----|
| I English | Pass | all artifacts in English |
| II Rust | Pass | no new dependency |
| III Idiomatic | Pass | symbol items and symbol choice are enums; limits checked in constructors |
| IV SOLID | Pass | model, format and geometry in core; file access through the existing `FileDialogs` trait and injected reader |
| V Tests | Pass | unit tests per module; integration tests for format, circuit file, and UI with fixtures written for this project |
| VI Modular | Pass | `rigelspice_core::symbol` has no GUI code; UI in `src/ui/symbol_editor` |
| VII Version | Pass | 0.6.9 → 0.6.10 and up, one per commit; circuit format 9 only for files with a file symbol |
| VIII Manual | Planned | new page `symbol-editor.md`; update `interface.md`, `file-components.md`, `shortcuts.md`, `files.md`; retake window screenshots, which all gain the tabs |
| IX Identity | Planned | review icon and thumbnail; expected unchanged (they show no window layout), outcome recorded in the tasks |
| X Responsive | Planned | `tests/symbol_editor_performance.rs`: draw, drag, zoom, tab switch, apply a symbol |

**Source reference**: Qucs-S is not the model for this editor. No Qucs-S code is copied.

**License**: converted symbols live outside the repository and are not shipped. Test fixtures are
written for this project.

No violations. Re-checked after design: unchanged.

**Identity review (2026-12-14)**: the icon and thumbnail show the constellation, a resistor, a
waveform and the program's name and purpose, and no window layout. Both stay accurate; neither was
changed.

## Project Structure

### Documentation (this feature)

```text
specs/034-symbol-editor/
├── plan.md
├── research.md
├── data-model.md
├── quickstart.md
├── contracts/
│   ├── symbol-file.md
│   ├── circuit-file.md
│   └── user-interface.md
└── tasks.md             # /speckit-tasks
```

### Source Code (repository root)

```text
crates/rigelspice-core/
├── src/symbol/
│   ├── mod.rs           # Symbol, Pin, Item, validation
│   ├── format.rs        # .rsym text <-> Symbol
│   ├── geometry.rs      # drawing primitives and bounds
│   └── edit.rs          # add, delete, move, turn, resize, hit test, clipboard
├── src/history.rs       # History<T = Schematic>
├── src/schematic/component/file.rs      # SymbolChoice: box, gallery, file
└── src/document/symbol_format.rs        # embedded symbols in circuit files

src/
├── app.rs                               # active view, command routing, quit guard
├── app/symbols.rs                       # editor document: open, save, dirty, history
├── platform/file_dialogs.rs             # pick_symbol, pick_symbol_save
└── ui/
    ├── view_tabs.rs                     # Schematics | Symbol Editor
    ├── symbol_editor/{mod,canvas,tools,dialogs}.rs
    ├── canvas/symbols/custom.rs         # draws a Symbol with the Pen
    └── symbol_gallery.rs, file_component_dialog.rs   # From file…

tests/
├── symbol_editor.rs
├── symbol_from_file.rs
└── symbol_editor_performance.rs
```

**Structure Decision**: the existing two crates; a new core module and a new UI module.

## Delivery order

1. Core model, geometry and `.rsym` format.
2. One-time conversion, outside the repository, so real symbols exist early for visual checks.
3. **From file…** and the embedded copy in circuits.
4. Tabs and the Symbol Editor.
5. Performance tests, manual, identity review.

Steps 2 and 3 come before the editor although the editor is priority P1 in the spec: they are
small, they test the format on 1228 real inputs, and the editor then has content to open.

## Complexity Tracking

No constitution violations to justify.
