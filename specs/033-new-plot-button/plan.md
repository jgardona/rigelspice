# Implementation Plan: New Plot Button in Signal List

**Branch**: `enhancement/move-new-plot` | **Date**: 2026-12-13 | **Spec**: [spec.md](spec.md) | **Research**: [research.md](research.md) | **Data model**: [data-model.md](data-model.md) | **Contract**: [contracts/ui.md](contracts/ui.md) | **Quickstart**: [quickstart.md](quickstart.md)

**Input**: Feature specification from `/specs/033-new-plot-button/spec.md`

## Summary

A **New plot** button joins **Show listed** and **Hide all** in the signal list's action row. It adds an empty plot, held as one optional pending slot in `PlotView`; signals are then sent to it through their plot menus. The "New plot" entry leaves the per-signal menu.

## Technical Context

**Language/Version**: Rust, edition 2024, stable. Version 0.6.8 -> 0.6.9 (Constitution VII, PATCH), `Cargo.lock` in the same commit.

**Primary Dependencies**: existing only (`eframe`/`egui`). None added.

**Storage**: none; the pending empty plot is session state and is not saved.

**Testing**: `cargo test`, capped (`-j2`, `RUST_TEST_THREADS=2`). Unit tests in `plot_pane/placement.rs`; `egui_kittest` in `tests/plot_axes_and_cursors.rs`.

**Target Platform**: Linux, macOS, Windows desktop.

**Project Type**: desktop application.

**Performance Goals**: p95 frame <= 16.7 ms (Constitution X); one extra empty plot at most; existing performance tests unchanged.

**Constraints**: all existing placement behaviour unchanged (FR-006); at most one empty plot.

**Scale/Scope**: about 4 source files (`signal_list.rs`, `placement.rs`, `view.rs`, `axes.rs`), 1 test file plus unit tests, 1 manual page.

## Constitution Check

| Principle | Check |
| --- | --- |
| I. English | Pass. |
| II. Rust | No `unsafe`, no dependency. Pass. |
| III. Idiomatic | `Option<PlotSlot>` encodes "at most one empty plot"; fmt and clippy; new items documented. Pass. |
| IV. SOLID | Placement state stays in `placement.rs`; the list only calls it. Pass. |
| V. Tests | New tests: add empty plot, refuse a second, refuse when full, send a signal in clears the marker, empty plot is drawn, menu has no "New plot"; existing test at `tests/plot_axes_and_cursors.rs:247` updated. Pass. |
| VI. Modular | UI only; no core change. Pass. |
| VII. Versioning | 0.6.8 -> 0.6.9 with `Cargo.lock`. Pass. |
| VIII. Manual | `plot-pane.md` text (about line 110) rewritten; screenshot of the action row added. Planned in tasks. |
| IX. Visual identity | No icon/thumbnail change; recorded at acceptance. |
| X. Responsive UI | Negligible cost. Pass. |

No violation; no Complexity Tracking. Re-checked after design: unchanged.

## Project Structure

```text
specs/033-new-plot-button/
├── plan.md  research.md  data-model.md  quickstart.md
├── contracts/ui.md
└── tasks.md             # /speckit-tasks

src/ui/plot_pane/
├── signal_list.rs   # button in actions(); entry removed from placement_controls
├── placement.rs     # add_empty_plot, free_slot, send_to_plot, SignalPlacement
├── view.rs          # pending_slot field; plot_plans keeps the pending plot
└── axes.rs          # build_plots adds the pending slot
tests/plot_axes_and_cursors.rs
docs/manual/plot-pane.md, docs/manual/images/
```

**Structure Decision**: the existing plot-pane modules; no new files.
