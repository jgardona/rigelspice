# Implementation Plan: Cursor Toggle Buttons

**Branch**: `enhancement/buttons_cursors` | **Date**: 2026-12-04 | **Spec**: [spec.md](spec.md)

**Input**: Feature specification from `/specs/021-cursor-toggle-buttons/spec.md`

## Summary

X1, X2, Y1 and Y2 become toggle buttons in the waveform and spectrum views. A button's state is
derived from whether its cursor exists, so no new state is stored. See [research.md](research.md).

## Technical Context

**Language/Version**: Rust, edition 2024, stable toolchain

**Primary Dependencies**: egui / eframe 0.37, egui_plot (no new dependency)

**Storage**: N/A

**Testing**: `cargo test`, `egui_kittest` integration tests in `tests/`

**Target Platform**: Desktop (Linux and the other eframe targets already supported)

**Project Type**: Desktop application with a library crate

**Performance Goals**: 95th percentile frame time at most 16.7 ms while using the buttons

**Constraints**: Cargo commands run in a memory-capped scope (see [quickstart.md](quickstart.md))

**Scale/Scope**: Four buttons in two views; results of up to a million samples

## Constitution Check

Checked before research and again after design.

| Principle | Result | Note |
|-----------|--------|------|
| I. English | Pass | |
| II. Rust | Pass | No `unsafe`, no new dependency |
| III. Idiomatic code | Pass | `rustfmt` and Clippy gates; documented helper |
| IV. SOLID | Pass | One button helper shared by both views |
| V. Tests | Pass | Integration tests for every acceptance scenario |
| VI. Modular architecture | Pass | Changes stay in the plot pane module |
| VII. Versioning | Pass | 0.5.2 → 0.5.3 |
| VIII. User manual | Pass | Cursor pages and screenshots updated |
| IX. Visual identity | Pass | Icon and thumbnail reviewed: no change |
| X. Responsive UI | Pass, with a limit | New frame time test; see Complexity Tracking |

## Project Structure

### Documentation (this feature)

```text
specs/021-cursor-toggle-buttons/
├── spec.md
├── plan.md
├── research.md
├── data-model.md
├── quickstart.md
├── contracts/ui.md
└── tasks.md             # created by /speckit-tasks
```

### Source Code (repository root)

```text
src/ui/plot_pane/
├── cursors.rs           # new button helper
├── mod.rs               # waveform header buttons; repaint after Y cursor pruning
└── spectrum_view.rs     # spectrum header buttons

tests/
├── plot_cursors.rs      # waveform toggle behavior
├── plot_view.rs         # spectrum toggle behavior
├── plot_perf.rs         # frame time while toggling
└── manual_screenshots.rs

docs/manual/
├── measurements.md
├── math-and-spectrum.md
└── images/
```

**Structure Decision**: The existing single application layout; no new files in `src/`.

## Complexity Tracking

| Violation | Why Needed | Simpler Alternative Rejected Because |
|-----------|------------|-------------------------------------|
| The Principle X test selects no measurements | Removing or adding an X cursor changes the measurement window, and measurements are recalculated within the frame. This predates the feature and is covered by the 100 ms deviation recorded for spec 003 | Moving measurements off the interface thread is the follow-up feature named in the constitution's migration note, and is outside this change |

If the new test exceeds 16.7 ms even without measurements, that is reported to the maintainer;
the limit is not loosened.

## Outcome

- Icon and thumbnail reviewed on 2026-12-04: a change in how cursor buttons behave makes neither
  inaccurate or incomplete. No change.
- The frame time test sends the pointer events of a click one per frame, because
  `egui_kittest`'s `click` makes a single step run three frames.
- Gates on 2026-12-04: format, Clippy and the debug tests pass. In the release run, with one test
  thread, the only failure is `measuring_a_million_points_is_fast` in `rigelspice-core`
  (37 ms against 30 ms). This feature changes no source in that crate.
- The same test fails on the code before this feature (commit 10e2ee6): 37 to 38 ms in three
  runs, against 37 to 39 ms with it. The maintainer completed the check by hand (T016).
