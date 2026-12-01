# Implementation Plan: Linear Option and Compact View List for AC Results

**Branch**: `feature/linear-option-for-bode` | **Date**: 2026-11-30 | **Spec**: [spec.md](spec.md)

**Input**: Feature specification from `specs/012-ac-linear-option/spec.md`

## Summary

AC results gain a linear magnitude, alone or with the phase, and the three view buttons become one
drop-down list with the entries dB, Linear, Phase, dB + Phase and Linear + Phase.

Approach: describe the views in one place and let the existing rules for units do the rest.

- **Views**: a new module holds `AcMode` with its two new variants and `AcQuantity`, which gives a
  trace its suffix, unit, value and export heading. Trace building and export use it instead of
  repeating the cases.
- **Names**: keeping measurements across runs and renaming math signals learn the `mag` suffix from
  the same list.
- **Axes**: a view change refits the Y axes and keeps the frequency range.
- **List**: a drop-down of fixed width replaces the buttons.

Axes, cursors, markers, measurements and stacked plots already follow the unit of a trace and need
no change. Decisions and their evidence are in [research.md](research.md).

## Technical Context

**Language/Version**: Rust, edition 2024, stable toolchain (MSRV 1.95)

**Primary Dependencies**: `eframe`/`egui` 0.37, `egui_plot` 0.38; no new dependency

**Storage**: N/A; nothing new is saved in files or settings

**Testing**: `cargo test`; unit tests beside the plot pane code, `egui_kittest` UI tests, release
performance tests, manual screenshot scenes (feature `render-tests`)

**Target Platform**: Linux desktop (acceptance); Windows and macOS not gated

**Project Type**: desktop application (core library crate plus app crate with a thin binary)

**Performance Goals**: 95th percentile frame time at most 16.7 ms while opening the list and
changing views with 8 signals of 20 000 samples, and while panning and dragging a cursor in
Linear + Phase with 4 signals of 100 000 samples (SC-005, [research R6](research.md))

**Constraints**: the netlist, saved files and settings do not change; the traces of the existing
views do not change (FR-006); no `unsafe`

**Scale/Scope**: 2 user stories; the core crate is not changed

## Constitution Check

*GATE: Must pass before Phase 0 research. Re-check after Phase 1 design.*

| Principle | Status | Evidence |
|-----------|--------|----------|
| I. English | PASS | All artifacts, identifiers and UI text are in English. |
| II. Rust | PASS | Rust only, stable, no `unsafe`, no new dependency. |
| III. Idiomatic | PASS | Views and quantities are enums matched exhaustively; trace suffixes stop being repeated strings. |
| IV. SOLID | PASS | One module says what each view draws. A closed set as enums, as the principle allows. No new trait. |
| V. Tests | PASS | Unit tests of values with analytic expectations, a UI test per acceptance scenario, a regression test for the Y refit, performance tests. |
| VI. Modular | PASS | The new module is inside the plot pane; no new dependency between modules. |
| VII. SemVer | PASS | Patch increment with each commit, including the commit of these documents; see [research R8](research.md) for the public enum. |
| VIII. Manual | PASS | Pages and screenshot scenes listed under Manual and Visual Identity. |
| IX. Visual identity | PASS | Reviewed: no change, see below. |
| X. 60 fps | DEVIATION | Interaction meets 16.7 ms; the frame that rebuilds the traces of a very large result does not. See Complexity Tracking. |
| Qucs-S reference | PASS | Not relied upon; no code or asset is taken from it. |
| License | PASS | No new dependency. |
| Workflow gates | PASS | Listed in [quickstart.md](quickstart.md). |

**Gate result**: PASS with one deviation, which needs the maintainer's acceptance.

**Post-design re-check (after Phase 1)**: unchanged. The design adds one module, one method and one
private field; no crate, trait or dependency.

## Project Structure

### Documentation (this feature)

```text
specs/012-ac-linear-option/
├── spec.md
├── plan.md              # This file
├── research.md          # Phase 0
├── data-model.md        # Phase 1
├── quickstart.md        # Phase 1
├── contracts/
│   └── ac-views.md
├── checklists/requirements.md
└── tasks.md             # Phase 2 (/speckit-tasks)
```

### Source Code (repository root)

`+` new, `~` changed.

```text
src/ui/plot_pane/
├── ac.rs                + AcMode (moved), AcQuantity, the AC view list
├── mod.rs               ~ the list replaces the buttons; re-export
├── view.rs              ~ set_ac_mode, refit_y, suffixes on new results
├── draw.rs              ~ refit the Y axes after a view change
├── traces.rs            ~ one trace per quantity of the view
├── export.rs            ~ one column per quantity of the view
├── math.rs              ~ suffixes from AcQuantity
└── cursors.rs           ~ tests: renamed variant, new views

tests/
├── common/mod.rs        ~ helper that chooses an AC view through the list
├── plot_view.rs         ~ the two stories, export, list width
├── plot_measure.rs      ~ linear measurements, kept across runs
├── plot_perf.rs         ~ the performance tests above
├── desktop_fonts.rs     ~ the list at the largest text size
└── manual_screenshots.rs ~ AC scenes

docs/manual/             ~ see below
docs/guide/              ~ two sentences, see below
Cargo.toml, Cargo.lock   ~ version
```

**Structure Decision**: the existing two-crate workspace.

## Manual and Visual Identity

| Page | Change |
|------|--------|
| `plot-pane.md` | AC results: the list, the five views, units on the axes, stacked plots for currents with phase; picture of the open list |
| `measurements.md` | Linear traces offer minimum and maximum measurements; frequency response stays on dB |
| `export.md` | AC export in the linear views |
| `README.md` | The version described |

| Scene in `manual_screenshots.rs` | Change |
|----------------------------------|--------|
| `ac-plot` | uses `DbPhase`; checks the list's value instead of the button texts |
| `ac-view-list` (new) | the open list over a Linear + Phase plot |
| others | regenerate and review; any that show an AC header change |

Outside the manual, `docs/guide/simulation-techniques.md` changes its two sentences about AC views,
its three AC pictures are retaken and its PDF is printed again; see [research R9](research.md).

**Artwork review** (2026-11-30, on the finished feature): **no change**. The thumbnail and the
icon show Orion, a resistor and a waveform; nothing in them describes the plot header or the AC
views, so the maintainer has nothing to publish.

## Complexity Tracking

| Violation | Why Needed | Simpler Alternative Rejected Because |
|-----------|------------|-------------------------------------|
| Principle X: on a very large AC result, the single frame that rebuilds the traces after a view change takes more than 16.7 ms (18 ms at 4 × 100 000 samples, 105 ms at 2 × 1 000 000) | The traces are derived from all samples on the interface thread. This is so today for a view change or for showing a signal, and this feature does not make it slower | Building them in the background changes signal selection, math and caching as well, which is a feature of its own; the constitution already asks for such a performance follow-up. Caching every view's traces leaves the first change slow and multiplies memory use |
