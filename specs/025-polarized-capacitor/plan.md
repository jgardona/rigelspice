# Implementation Plan: Polarized Capacitor Symbol

**Branch**: `feature/missing-capacitor-polarized-icon` | **Date**: 2026-12-07 | **Spec**: [spec.md](spec.md)

**Input**: Feature specification from `/specs/025-polarized-capacitor/spec.md`

## Summary

Add a second capacitor kind, `PolarizedCapacitor`, that is drawn with a straight plate, a curved
plate and a `+` at pin 1, and writes exactly the netlist line of a plain capacitor. It is listed
in the component panel, reached by pressing `C` a second time, saved with a `"k":"polcap"` hint
in a new file format version (8, written only when such a part is present), and imported only
when that hint is present. The approach and its alternatives are in [research.md](research.md).

## Technical Context

**Language/Version**: Rust, edition 2024, stable toolchain (workspace version 0.6.0 → 0.6.1)

**Primary Dependencies**: existing only (egui for the UI, the `rigelspice-core` crate for the
model, netlist and file format); no new dependency

**Storage**: circuit files (ngspice netlist with `*@rigel` comment lines)

**Testing**: `cargo test` — unit tests beside the code, integration tests in `tests/` and
`crates/rigelspice-core/tests/`; ngspice-based tests as in `missing_parts_sim.rs`

**Target Platform**: Linux desktop (also the platforms the app already supports)

**Project Type**: desktop application with a core library crate

**Performance Goals**: constitution X: 95th percentile frame time ≤ 16.7 ms for the panel and
canvas with the new item and symbol

**Constraints**: older builds must refuse a file with the new part; files without it keep their
current versions; run heavy test builds capped (`-j 2`), per the maintainer's note on OOM kills

**Scale/Scope**: one new component kind in about 10 existing places (list in Project Structure)

## Constitution Check

| Principle | Status |
|-----------|--------|
| I English | Pass: all artifacts in English |
| II Rust | Pass: Rust only, no `unsafe`, no new dependency |
| III Idiomatic | Pass: follows existing kind pattern; docs on new public items; clippy clean |
| IV SOLID | Pass: reuses `CapacitorParams`; no new abstraction |
| V Tests | Pass: tests in the same change (see below); expected values from analytical equality with the plain capacitor, recorded in the tests |
| VI Modular | Pass: model and file code in `rigelspice-core`, symbol and keys in the UI |
| VII Versioning | Pass: bump to 0.6.1 with `Cargo.lock` in the commit |
| VIII Manual | Pass: components, shortcuts and files pages, plus the updated panel screenshot with text alternative |
| IX Identity | Review planned: icon and thumbnail show a generic circuit theme; expected no change, outcome recorded in tasks |
| X 60 fps | Pass: existing frame-time tests for the panel and canvas include the new kind |
| Qucs-S reference | Cited in research R7 (`capacitor.cpp`); no code copied |

No violations; Complexity Tracking is empty. Post-design re-check: unchanged.

## Project Structure

### Documentation (this feature)

```text
specs/025-polarized-capacitor/
├── plan.md
├── research.md
├── data-model.md
├── quickstart.md
├── contracts/
│   ├── circuit-file.md
│   └── keyboard-shortcuts.md
├── checklists/requirements.md
└── tasks.md            # created by /speckit-tasks
```

### Source Code (repository root)

```text
crates/rigelspice-core/
├── src/schematic/component/mod.rs   # ComponentKind, ComponentParams, ALL list, letter, name, pins, meta, values, label
├── src/document/format.rs           # needs_format_8, FORMAT_VERSION 8, "polcap" extra, kind_fits('C')
├── src/netlist/writer.rs            # same element line for both kinds
├── src/netlist/elements/mod.rs      # import: hint "polcap" → PolarizedCapacitor
└── tests/polarized_capacitor.rs     # new: round trip, import, netlist equality, ngspice equality
src/ui/
├── canvas/symbols/passive.rs        # polarized_capacitor drawing
├── canvas/symbols/mod.rs            # pin extents and symbol dispatch
├── component_bar.rs                 # Passives order
├── icons.rs                         # panel icon
└── part_keys.rs                     # Key::C family [Capacitor, PolarizedCapacitor]
tests/                               # part_keys, component_panel, performance additions
docs/manual/                         # components.md, shortcuts.md, files.md, images/component-panel.png
specs/024-missing-parts/contracts/keyboard-shortcuts.md   # `C` row
Cargo.toml, Cargo.lock               # 0.6.1
```

**Structure Decision**: single workspace with a core library and the application crate, as
today; no new crate or module.

## Complexity Tracking

None.
