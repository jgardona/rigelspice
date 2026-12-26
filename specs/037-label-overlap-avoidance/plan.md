# Implementation Plan: Labels That Do Not Overlap

**Branch**: `enhancement/labels-overlapping` | **Date**: 2026-12-26 | **Spec**: [spec.md](spec.md)

**Input**: Feature specification from `specs/037-label-overlap-avoidance/spec.md`

## Summary

Component, meter and node label text is written today at one fixed place per item, so a wire can run
through it. A pure solver in `rigelspice-core` will choose, for every label, the first free place
from an ordered list of places around its owner. The application measures the text, describes the
drawing as boxes in grid units, and draws and hit-tests the labels where the solver puts them.
Designers can also drag a label; that place is kept relative to the owner and saved in the file.
Decisions are in [research.md](research.md).

## Technical Context

**Language/Version**: Rust, edition 2024, `rust-version` 1.95

**Primary Dependencies**: egui/eframe (drawing, text measurement), serde_json (file annotations). No
new dependency.

**Storage**: the `.cir` schematic file (annotation lines); see [contracts/file-format.md](contracts/file-format.md)

**Testing**: `cargo test`, including UI tests driven through `tests/common`, and release performance tests

**Target Platform**: desktop, as today

**Project Type**: desktop application: library crate `rigelspice-core` and the egui application

**Performance Goals**: 95th percentile frame time at most 16.7 ms with 200 components while placing,
dragging, panning and zooming (SC-003, Principle X)

**Constraints**: placement is deterministic and independent of zoom, pan, selection and theme

**Scale/Scope**: hundreds of labels per drawing; up to about 25 candidate places per label

## Constitution Check

| Principle | How the plan meets it | Result |
|-----------|-----------------------|--------|
| I English | All text in English | Pass |
| II Rust | Rust only, no `unsafe`, no new dependency | Pass |
| III Idiomatic | `Option<LabelOffset>` for automatic or hand-placed; documented public items | Pass |
| IV SOLID | The solver takes plain boxes; text measuring and symbol shapes are injected by the UI | Pass |
| V Tests | Unit tests for the solver and format; integration tests for the reported circuit, the examples, dragging and saving; a regression test for the image | Pass |
| VI Modular | Solver in the core, drawing in the UI; no new cycle | Pass |
| VII Versioning | 0.6.12 → 0.6.13 (backward-compatible feature before 1.0); `Cargo.lock` with it | Pass |
| VIII Manual | `docs/manual/editing.md` (new "Labels" section with illustrations), `meters.md`; screenshots regenerated | Pass |
| IX Visual identity | Reviewed: label placement changes neither what the icon nor the thumbnail shows. No change | Pass |
| X Responsive UI | New `tests/label_performance.rs`; layout is reused while its input is unchanged | Pass |

Qucs-S is not relied on. No gate is violated. Re-checked after Phase 1: unchanged.

## Project Structure

### Documentation (this feature)

```text
specs/037-label-overlap-avoidance/
├── plan.md
├── research.md
├── data-model.md
├── quickstart.md
└── contracts/
    ├── label-placement.md
    ├── interaction.md
    └── file-format.md
```

### Source Code (repository root)

```text
crates/rigelspice-core/src/
├── schematic/
│   ├── mod.rs            # LabelOffset; new field on Component and NodeLabel; content_eq
│   ├── edit.rs           # set label offsets
│   └── label_layout.rs   # new: the placement solver
└── document/format.rs    # "lb" key, format version 10

src/ui/
├── canvas/
│   ├── labels.rs         # new: measures text, builds the solver input, caches, draws
│   ├── interaction.rs    # hit testing, label dragging, draw order
│   └── symbols/
│       ├── mod.rs        # draw_component and draw_label no longer choose text places
│       └── meter.rs      # name placement moves to labels.rs
└── ...

tests/
├── labels.rs             # new: placement, dragging, undo, save and reopen
├── label_performance.rs  # new
└── examples_layout.rs    # extended for SC-002
```

**Structure Decision**: the existing two-crate layout. Placement is domain logic and goes in the
core; only text measurement and symbol geometry stay in the application.

## Complexity Tracking

No violations.
