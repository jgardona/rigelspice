# Implementation Plan: Meters Without the Value Box

**Branch**: `enhancement/icon-probes` | **Date**: 2026-12-12 | **Spec**: [spec.md](spec.md) | **Research**: [research.md](research.md) | **Data model**: [data-model.md](data-model.md) | **Contract**: [contracts/ui.md](contracts/ui.md) | **Quickstart**: [quickstart.md](quickstart.md)

**Input**: Feature specification from `/specs/032-meter-no-value-box/spec.md`

**Note**: This template is filled in by the `/speckit-plan` command; its definition describes the execution workflow.

## Summary

The rectangle under the Voltmeter and Ammeter is no longer drawn, on the canvas and in the panel. The area it occupied stays as an undrawn value area: the value text, the hit area and the name keep their places. The palette icon gets its own body-only extent so the symbol is centered in its button. Nothing else about the symbol changes.

## Technical Context

<!--
  ACTION REQUIRED: Replace the content in this section with the technical details
  for the project. The structure here is presented in advisory capacity to guide
  the iteration process.
-->

**Language/Version**: Rust, edition 2024, stable. Version 0.6.7 -> 0.6.8 (Constitution VII, PATCH), `Cargo.lock` in the same commit.

**Primary Dependencies**: existing only (`eframe`/`egui`). None added.

**Storage**: none; file formats unchanged.

**Testing**: `cargo test`, capped (`-j2`, `RUST_TEST_THREADS=2`). Unit tests in `symbols/meter.rs` and `icons.rs`; `egui_kittest` tests in `tests/meters.rs` and `tests/component_panel.rs`.

**Target Platform**: Linux, macOS, Windows desktop.

**Project Type**: desktop application (crate plus `rigelspice-core`).

**Performance Goals**: p95 frame <= 16.7 ms (Constitution X); one shape less per meter, so no regression; `tests/meter_performance.rs` unchanged.

**Constraints**: value text position, size, bold style and shrink rule identical to today; hit area unchanged.

**Scale/Scope**: about 3 source files (`symbols/meter.rs`, `symbols/mod.rs`, `icons.rs`), 3 test files, 1 manual page plus screenshots.

## Constitution Check

*GATE: Must pass before Phase 0 research. Re-check after Phase 1 design.*

| Principle | Check |
| --- | --- |
| I. English | Pass. |
| II. Rust | No `unsafe`, no dependency. Pass. |
| III. Idiomatic | fmt and `clippy -D warnings`; new items documented. Pass. |
| IV. SOLID | Drawing, value placement and icon fitting stay separate; one small function added. Pass. |
| V. Tests | New tests: nothing stroked where the box was; value area unchanged; icon extent is the body and centered. Pass. |
| VI. Modular | UI only; no core change. Pass. |
| VII. Versioning | 0.6.7 -> 0.6.8 with `Cargo.lock`. Pass. |
| VIII. Manual | `meters.md` text and screenshots updated (see research R5). Planned in tasks. |
| IX. Visual identity | Icon and thumbnail do not show a meter: no change expected; recorded at acceptance. |
| X. Responsive UI | Fewer shapes drawn; existing performance test kept. Pass. |

No violation; no Complexity Tracking.

## Project Structure

### Documentation (this feature)

```text
specs/032-meter-no-value-box/
├── plan.md
├── research.md
├── data-model.md
├── quickstart.md
├── contracts/ui.md
└── tasks.md             # /speckit-tasks, not created here
```

### Source Code (repository root)

```text
src/ui/canvas/symbols/meter.rs   # stop stroking the box; value_box -> value_area; add body_extent
src/ui/canvas/symbols/mod.rs     # icon_half_extent / icon_center (body only for meters)
src/ui/canvas/meter.rs           # draw_values uses value_area
src/ui/icons.rs                  # fit uses the icon extent
tests/meters.rs, tests/component_panel.rs, tests/manual_screenshots.rs
docs/manual/meters.md (+ images)
```

**Structure Decision**: single crate, UI-only change.
