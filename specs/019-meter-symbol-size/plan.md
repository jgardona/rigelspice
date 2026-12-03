# Implementation Plan: Meter Symbols Sized Like Sources

**Branch**: `refactor/enhance-probes-icon-size` | **Date**: 2026-12-03 | **Spec**: [spec.md](spec.md)

## Summary

Reduce the meter circle from radius 1.2 to the source radius of 0.9 grid units, with one shared
constant so the two cannot drift apart. The leads, letter, `+` and bounding box follow. Pins and the
value box size do not change. Decisions: [research.md](research.md).

## Technical Context

**Language/Version**: Rust 2024, stable (MSRV 1.95)

**Primary Dependencies**: eframe/egui 0.37; no new dependency

**Storage**: unchanged; the file format does not record symbol sizes

**Testing**: cargo test, egui_kittest, manual screenshots (`render-tests` feature)

**Target Platform**: desktop (Linux first)

**Project Type**: desktop application with a core library crate

**Performance Goals**: 95th percentile frame time at most 16.7 ms with 20 meters

**Constraints**: pin positions unchanged

**Scale/Scope**: two source files, their tests and the manual images

## Constitution Check

| Principle | Status |
|---|---|
| I English, II Rust | Pass; no dependency, no `unsafe` |
| III Idiomatic, IV SOLID | Pass; one shared radius constant |
| V Tests | Pass; unit tests for radius and for clearances in all eight orientations |
| VI Modular | Pass; drawing only, core untouched |
| VII Versioning | 0.5.0 to 0.5.1 |
| VIII Manual | Meter and panel screenshots regenerated; text is unaffected |
| IX Identity | Icon and thumbnail show no meter; confirm and record, no change expected |
| X Responsive | No new element; `tests/meter_performance.rs` is run in release |
| Qucs-S | Not consulted; this is proportion within RigelSpice |

No violations. Re-checked after design: unchanged.

## Project Structure

```text
specs/019-meter-symbol-size/
├── spec.md, plan.md, research.md, data-model.md, quickstart.md, comparison.svg
└── contracts/ui.md

src/ui/canvas/symbols/
├── source.rs    # the circle radius becomes a named constant
├── meter.rs     # radius, leads, letter, `+`, extent; tests
└── mod.rs       # shared radius; meter entry of `bounds`
docs/manual/images/   # regenerated
Cargo.toml, Cargo.lock   # version
```

**Structure Decision**: the existing workspace.

## Implementation order

1. Tests of the new geometry (they fail first).
2. Shared radius and meter drawing.
3. Screenshots, identity review, version, quality gates.

## Risks

- The component panel scales each symbol by its largest half extent. The meter stays 4 units wide,
  so its button keeps the scale of the source buttons; a test asserts this.
- Regenerating screenshots may rewrite unrelated images; commit only those that visibly changed.

## Complexity Tracking

None.

## Implementation outcome (2026-12-03)

- **Identity (T008)**: the icon and thumbnail show a constellation, a resistor and a wave, and no
  meter. Neither changed; nothing to publish.
- **Manual (T007)**: images regenerated; those with the component panel, meters or the version
  number changed. The text of `docs/manual/meters.md` is unaffected.
- **Gates (T010)**: fmt, Clippy and the debug tests pass. In release, every test passes except
  `measuring_a_million_points_is_fast` in the core crate, which takes about 37 ms against a limit of
  30 ms on this machine. This feature does not change the core sources.
