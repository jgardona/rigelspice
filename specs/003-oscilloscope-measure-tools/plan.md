# Implementation Plan: Oscilloscope and Measurement Tools

**Branch**: `feature/enhance-osciloscope-measure-tools` | **Date**: 2026-11-28 | **Spec**: [spec.md](spec.md)

**Input**: Feature specification from `specs/003-oscilloscope-measure-tools/spec.md`

## Summary

The plot pane gets an accurate, even waveform drawing, correct units on both vertical axes, richer
and snapping cursors, automatic measurements, stacked plots with single-axis zoom, math signals, a
spectrum view and export.

Approach:

- **Drawing**: the uneven line comes from the plotting library's band mode, which also draws noise
  inaccurately. Turn it off, draw at least 2 physical pixels wide, and reduce samples per physical
  pixel column keeping first, minimum, maximum and last.
- **Fix first**: the Y cursor unit and unordered or descending X, with regression tests.
- **Core**: measurements, snapping, math expressions, spectrum and CSV writing are pure functions
  in `rigelspice-core`, with analytical reference tests.
- **UI**: the plot pane is split into focused modules, then each story adds its controls.

Decisions and their evidence are in [research.md](research.md).

## Technical Context

**Language/Version**: Rust, edition 2024, stable toolchain (MSRV 1.95)

**Primary Dependencies**: `eframe`/`egui` 0.37, `egui_plot` 0.38, `rfd` 0.18, `serde`; core:
`serde_json`, `thiserror`. **One new direct dependency**: `png` 0.18 in the app crate for image
export (research R9). Dev: `egui_kittest` 0.37 gains its `wgpu` feature.

**Storage**: no change to circuit files; view state lasts for the session; export writes CSV and PNG

**Testing**: `cargo test`; core unit tests with analytical values, ngspice end-to-end tests,
`egui_kittest` UI tests, offscreen render tests (feature `render-tests`), release performance tests

**Target Platform**: Linux desktop (acceptance); Windows and macOS not gated

**Project Type**: desktop application (core library crate plus app crate with a thin binary)

**Performance Goals**: input handled within 100 ms with 1 000 000 samples (SC-006); spectrum of
1 000 000 samples within 2 s (SC-007)

**Constraints**: drawing never changes values; measurements use all samples; no `unsafe`

**Scale/Scope**: 9 user stories; traces up to 10 million samples as today

## Constitution Check

*GATE: Must pass before Phase 0 research. Re-check after Phase 1 design.*

| Principle | Status | Evidence |
|-----------|--------|----------|
| I. English | PASS | All artifacts, identifiers and UI text are in English. |
| II. Rust | PASS | Rust only, stable, no `unsafe`. The new dependency `png` is justified in research R9. |
| III. Idiomatic | PASS | `Unit`, `XOrder`, `Series` and `Unavailable` replace unit strings, order assumptions and missing values with types. Parser and export return `Result`. |
| IV. SOLID | PASS | One module per measurement family. Export writes to `io::Write`; file picking stays behind `FileDialogs`. No speculative traits. |
| V. Tests | PASS | Each story has core unit tests and UI integration tests; both defects get tests that fail first; expected values record their analytical or ngspice source and tolerance. CSV export has round-trip tests. |
| VI. Modular | PASS | Numeric behavior in the core; UI depends on core only. No new crate. |
| VII. SemVer | PASS | Before 1.0.0 and nothing incompatible for users' files, so each commit increments the patch number from 0.2.5, including the commit of these documents. The core's public measurement API changes; it has no outside users and ships with the app. |
| Qucs-S reference | PASS | Not relied upon; no code or asset is taken from it. |
| License | PASS | `png` is MIT OR Apache-2.0, compatible with GPL-3.0-or-later. |
| Workflow gates | PASS | Listed in [quickstart.md](quickstart.md). |

**Gate result**: PASS.

**Post-design re-check (after Phase 1)**: PASS. The design adds no crate, no trait and no
dependency beyond `png`. `cargo test --all-features` now needs a graphics adapter for the render
tests (research R10).

## Project Structure

### Documentation (this feature)

```text
specs/003-oscilloscope-measure-tools/
├── spec.md
├── plan.md              # This file
├── research.md          # Phase 0
├── data-model.md        # Phase 1
├── quickstart.md        # Phase 1
├── contracts/           # Phase 1
│   ├── ui.md
│   ├── measurements.md
│   ├── math-expressions.md
│   └── export.md
├── checklists/requirements.md
└── tasks.md             # Phase 2 (/speckit-tasks)
```

### Source Code (repository root)

`+` new, `~` changed, `>` split into a directory module.

```text
crates/rigelspice-core/src/
├── measure/                  > from measure.rs
│   ├── mod.rs                  AxisScale, interpolate, deltas, XOrder, Series, Window
│   ├── decimate.rs           ~ M4 per column
│   ├── amplitude.rs          +
│   ├── timing.rs             + period, duty, edges, delay, phase
│   ├── step.rs               + overshoot, settling
│   ├── response.rs           + AC peak, cutoffs, bandwidth
│   └── features.rs           + peaks, valleys, zero crossings
├── signal/
│   ├── unit.rs               + Unit and its algebra
│   └── math.rs               + expression parser and evaluation
├── spectrum.rs               +
├── export.rs                 + CSV writer
└── sim/results.rs            ~ complex arithmetic

crates/rigelspice-core/tests/
├── ngspice_e2e.rs            ~ measurement accuracy on simulated circuits
├── export.rs                 + CSV round trip
└── performance.rs            ~ decimation, measurements, spectrum

src/
├── app.rs                    ~ export requests, screenshot, status messages
├── platform/file_dialogs.rs  ~ export file picker
└── ui/plot_pane/             > from plot_pane.rs
    ├── mod.rs                  show(), re-exports of today's public items
    ├── view.rs                 PlotView state and its change rules
    ├── traces.rs               trace and point caches
    ├── axes.rs                 unit assignment, axis maps, axis zoom
    ├── draw.rs                 lines, markers, cursor labels, pointer readout
    ├── cursors.rs              placement, dragging, snapping, readout
    ├── measure_panel.rs      +
    ├── math_dialog.rs        +
    ├── spectrum_view.rs      +
    └── export.rs             + CSV and PNG actions

tests/
├── dock_and_plot.rs          ~
├── plot_cursors.rs           +
├── plot_measure.rs           +
├── plot_view.rs              + stacked, zoom, math, spectrum, export
└── plot_render.rs            + SC-001, SC-002, SC-003 on pixels
Cargo.toml                    ~ png, render-tests feature
README.md                     ~ feature list
```

**Structure Decision**: the existing two-crate workspace. `plot_pane.rs` (about 1 150 lines) and
`measure.rs` become directory modules before they grow, keeping today's public paths.

## Delivery Order

Each step builds, passes the gates and can ship alone.

1. **Y unit fix** (FR-007, FR-007a, FR-007b): failing test first, in the current module.
2. **Drawing fix** (US1): render test that fails today, band mode off, line width.
3. **Preparation**: split `plot_pane.rs` and `measure.rs`, add `Unit`, `XOrder` and `Series`; the
   descending-sweep test fails first, then passes. No other behavior change.
4. **US1 remainder**: M4, physical columns, markers.
5. **US2** cursor readouts and labels. **US3** amplitude and timing. **US4** snapping.
6. **US5** step, pair and AC measurements. **US6** stacked plots and axis zoom.
7. **US7** math signals. **US8** spectrum. **US9** export.
8. README and the quickstart validation.

Stories 1 to 4 are the first useful release.

## Risks

| Risk | Handling |
|------|----------|
| A library update changes line drawing again | Render tests measure the criteria on pixels |
| No graphics adapter where tests run | Render tests are behind one feature; document a software adapter |
| Measurements too slow while dragging on 1 000 000 samples | Cache by window; release performance test from US3 on; precompute running sums only if it fails |
| Spectrum misses 2 s | Performance test in US8; reduce the zero padding for the largest sizes if SC-007 accuracy still holds |
| Right-axis zoom conflicts with the library's gestures | Isolated in `axes.rs` with UI tests |
| Image export needs a real window | Cropping and encoding tested with a synthetic screenshot; capture checked manually |

## Complexity Tracking

No constitution violations.
