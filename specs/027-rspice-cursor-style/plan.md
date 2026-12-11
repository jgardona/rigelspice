# Implementation Plan: RSpice-Style Cursor Appearance

**Branch**: `enhancement/enhance-cursors-appearance` | **Date**: 2026-12-11 | **Spec**: [spec.md](spec.md)

**Input**: Feature specification from `/specs/027-rspice-cursor-style/spec.md`

## Summary

The plot cursors take on the look of RSpice's. The work has three parts:

1. **Colors**: a pair of opaque cursor colors per theme replaces the single white or black at 80% opacity. X1 and Y1 take the first color, X2 and Y2 the second. Three trace colors that read as the amber cursor are replaced: in the dark theme, violet `#943CFC` and lime `#B8F800`; in the light theme, teal `#14809C`.
2. **Marks**: cursor lines become one physical pixel wide and snapped to the pixel grid. Each X cursor gets a filled tab on the top edge. Each Y cursor gets a label with its name and level in its own color. With both Y cursors placed, a ΔY dimension mark is drawn at the right edge. The translucent name boxes go.
3. **Off-view tabs**: an X cursor outside the view gets a tab with an arrow at the edge it lies beyond. Clicking the tab centers the view on the cursor and keeps the width.

The painting moves out of `labels.rs` into a new `cursor_marks.rs` module in `src/ui/plot_pane/`. That module separates pure layout (rectangles and positions, unit-tested) from painting (`egui` painter calls). The oscilloscope plots and the spectrum plot both call it.

**RSpice is used only for implementation ideas** (maintainer decision, 2026-12-11). Its license ("RSpice Personal Use License 1.1", `../RSpice/LICENSE`) forbids distributing derivative works, and it is not compatible with GPL-3.0-or-later. We may study how it solves a problem, such as pixel-snapped hairlines, tabs on the plot edge or clickable off-view markers. We then design and write our own solution. No RSpice code, comment or text is copied or translated. The spec's Reference Design table states the look in our own words; the implementation works from that table and the color values (facts about a design, not code). See [research.md](research.md) R1.

## Technical Context

**Language/Version**: Rust, edition 2024, stable toolchain. Workspace version 0.6.2 → 0.6.3 (PATCH before 1.0.0, Constitution VII).

**Primary Dependencies**: existing only (`eframe`/`egui` 0.37, `egui_plot` 0.38). There is no new dependency, and no dependency on RSpice.

**Storage**: none. Color slots are stored by index, so signals keep their slots and show the new colors.

**Testing**: `cargo test`. Unit tests sit beside the code (`palette.rs`, `cursor_marks.rs`). Integration tests use `egui_kittest` in `tests/plot_cursors.rs` and `tests/plot_render.rs` (wgpu render, behind the `render-tests` feature). The release-only frame-time test is in `tests/plot_perf.rs`.

**Target Platform**: Linux desktop.

**Project Type**: desktop application; only the UI crate changes.

**Performance Goals**: 60 fps, with the 95th percentile at or under 16.7 ms while dragging a cursor and while zooming a plot that has all four cursors placed (Principle X).

**Constraints**: cursor marks are painted every frame and must add only a few shapes per cursor, with no allocation that grows with the data. Marks are painted, not added as plot items, so they stay out of the automatic bounds (spec 026, research).

**Scale/Scope**: about 6 source files in `plot_pane`, 3 integration test files, 1 manual page plus refreshed screenshots. No file format change.

## Constitution Check

| Principle | Status |
|-----------|--------|
| I English | Pass |
| II Rust | Pass: no `unsafe`, no new dependency |
| III Idiomatic | Pass: a `CursorColors` value instead of a `bool` per color; a `TabPlacement` enum for in-view and off-view tabs; documented items; clippy clean |
| IV SOLID | Pass: layout is pure functions over rectangles; painting is one function; callers apply a center request their own way (plot view or spectrum view). No new trait: there is one implementation |
| V Tests | Pass: unit tests for colors (contrast, hue and chroma rules, with expected values derived in research R3), tab layout, label placement and centering; integration tests for every acceptance scenario; render tests for line width; the existing cursor tests updated where the label text changes |
| VI Modular | Pass: new private module `cursor_marks.rs` with a small `pub(super)` API; `labels.rs` keeps only axis and pointer texts |
| VII Versioning | Pass: bump to 0.6.3 with `Cargo.lock` in the commit |
| VIII Manual | Planned: `docs/manual/measurements.md` describes the new look, the off-view tabs and the ΔY mark. Scene `cursors` is extended with an off-view tab, and every scene that shows a plot is regenerated because trace colors changed (`RIGELSPICE_UPDATE_ASSETS=1 cargo test --features render-tests --test manual_screenshots`). Text alternatives updated |
| IX Identity | Reviewed 2026-12-11 (T037): the icon and thumbnail show Orion, Rigel, a resistor and a green waveform. They show no plot cursor, and the green is trace slot 0, which this feature keeps. **No change**; `assets/identity/thumbnail.png` is not changed, so there is nothing for the maintainer to publish (T038) |
| X 60 fps | Planned: `tests/plot_perf.rs` gains a million-sample plot with four cursors and two off-view tabs, dragging X1 and zooming, asserting 16.7 ms at the 95th percentile |
| Reference source | RSpice is not Qucs-S and is not license-compatible: used only for implementation ideas, nothing copied (R1). Recorded here as the plan's citation |
| License | Pass: no dependency added |

No violations; Complexity Tracking is empty.

**Post-design re-check**: unchanged. The design adds one module, two small value types and one field on `SpectrumView` and on the plot frame; nothing breaks a principle.

## Project Structure

### Documentation (this feature)

```text
specs/027-rspice-cursor-style/
├── plan.md
├── spec.md
├── research.md
├── data-model.md
├── quickstart.md
├── contracts/
│   ├── cursor-marks.md     # how each mark looks and behaves (UI contract)
│   └── trace-colors.md     # the palettes; supersedes specs/004 contracts/trace-colors.md
└── checklists/requirements.md
```

### Source Code (repository root)

```text
src/ui/plot_pane/
├── cursor_marks.rs   # NEW: layout (tab rects, off-view tabs, Y label position, ΔY mark,
│                     #      centered window) and paint_cursor_marks(); replaces the two painters
├── palette.rs        # CursorColors per theme (first, second); three trace colors replaced;
│                     #   tests for contrast, hue gap, chroma and separation
├── labels.rs         # paint_cursor_lines / paint_cursor_labels removed (moved, redesigned)
├── draw.rs           # builds CursorMarks for each plot; tabs on the topmost plot of a stack;
│                     #   applies a center request with view.zoom_x
├── spectrum_plot.rs  # same marks; applies a center request through SpectrumView
├── spectrum_view.rs  # zoom_request: Option<(f64, f64)>, applied when the spectrum is drawn
└── mod.rs            # declares the module

tests/
├── plot_cursors.rs       # label text "Y1 …", colors per cursor, tabs, ΔY, off-view click, spectrum
├── plot_render.rs        # line is one device pixel at 1.0, 1.5 and 2.0 points per pixel; theme switch
├── plot_perf.rs          # four cursors + off-view tabs at a million samples
└── manual_screenshots.rs # cursors scene shows an off-view tab

docs/manual/
├── measurements.md       # the cursor section
└── images/*.png          # regenerated plot scenes
```

**Structure Decision**: a single new module inside `plot_pane`, beside the code that calls it. The marks need the plot transform and the painter and nothing else, so they do not deserve their own crate. The core crate is untouched.

## Complexity Tracking

No violations to justify.
