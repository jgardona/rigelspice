# Implementation Plan: Ground Kinds

**Branch**: `enhancement/ground-kinds` | **Date**: 2026-12-27 | **Spec**: [spec.md](spec.md)

**Input**: Feature specification from `/specs/038-ground-kinds/spec.md`

## Summary

Add chassis and digital ground as two new component kinds that behave as the existing ground (all
are node `0`) and differ in symbol and name. `G` cycles through the three with the existing
part-key mechanism. The circuit file records the kind on the ground's annotation line, under a new
format version.

## Technical Context

**Language/Version**: Rust 2024, stable

**Primary Dependencies**: existing only (egui/eframe, serde_json); none added

**Storage**: circuit file, format version 11 for files with a new ground kind

**Testing**: `cargo test`, `egui_kittest`, ngspice end-to-end tests, release performance tests

**Target Platform**: Linux desktop

**Project Type**: desktop application over a core library crate

**Performance Goals**: 95th percentile frame time at most 16.7 ms (Principle X)

**Constraints**: existing files open, save and simulate unchanged

**Scale/Scope**: two component kinds

## Constitution Check

Checked before research and again after design: **pass**, no deviations.

| Principle | How it is met |
|-----------|---------------|
| I. English | All artifacts in English |
| II. Rust | No new dependency, no `unsafe` |
| III. Idiomatic | Enum variants with exhaustive matches; one `is_ground()` predicate |
| IV. SOLID | Core owns the meaning, UI only draws and places |
| V. Tests | Unit, file round-trip, ngspice and UI tests (see [quickstart.md](quickstart.md)) |
| VI. Modular | Changes stay in existing modules |
| VII. Versioning | 0.6.13 → 0.6.14 (check the version at commit time) |
| VIII. Manual | `components.md`, `shortcuts.md`, `first-circuit.md`, and screenshots that show the panel |
| IX. Identity | Reviewed 2026-12-27 after implementation: the thumbnail shows no ground symbol; icon and thumbnail stay accurate, no change |
| X. Responsive | New `tests/ground_kinds_performance.rs`: cycle `G` and move over a large circuit |

Qucs-S has one ground symbol (`../qucs_s/qucs/components/ground.cpp`); nothing is taken from it.

## Project Structure

### Documentation (this feature)

```text
specs/038-ground-kinds/
├── plan.md  research.md  data-model.md  quickstart.md
├── contracts/   ui.md, circuit-file.md
└── tasks.md     (/speckit-tasks)
```

### Source Code (repository root)

```text
crates/rigelspice-core/src/
├── schematic/component/mod.rs   # the two kinds, is_ground(), names, terminals
├── connectivity.rs  check.rs    # use is_ground()
├── schematic/edit.rs            # no label offset for any ground
├── document/format.rs           # write and read the kind; version 11
└── netlist/writer.rs            # no element lines
src/ui/
├── part_keys.rs                 # G family of three
├── component_bar.rs             # panel slots
└── canvas/
    ├── symbols/{mod,passive}.rs # drawings, bounds, drawn extent
    ├── labels.rs                # no label text
    └── interaction.rs           # no parameter dialog
tests/  crates/rigelspice-core/tests/  docs/manual/
```

**Structure Decision**: the existing core library and desktop crate; no new module.
