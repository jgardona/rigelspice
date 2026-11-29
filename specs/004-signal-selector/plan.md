# Implementation Plan: Plot Pane Signal Selector

**Branch**: `feature/use_list_for_nodes` | **Date**: 2026-11-28 | **Spec**: [spec.md](spec.md)

**Input**: Feature specification from `specs/004-signal-selector/spec.md`

## Summary

The per signal check boxes of the plot header give way to a **Signals** button that opens a list
with a filter, groups and bulk actions. Trace colors come from two checked palettes of ten colors
and belong to a signal while it is displayed.

Approach:

- **Core**: a `Selection` type that holds the displayed signals and their color slots, and pure
  functions that group, order and filter the entries.
- **UI**: a popup in a new module of the plot pane; trace drawing takes the color from the slot and
  the theme.
- **App**: schematic keys are ignored while the list is open.

Decisions and their evidence are in [research.md](research.md).

## Technical Context

**Language/Version**: Rust, edition 2024, stable toolchain (MSRV 1.95)

**Primary Dependencies**: `eframe`/`egui` 0.37, `egui_plot` 0.38; no new dependency

**Storage**: N/A; the selection lasts for the session

**Testing**: `cargo test`; core unit tests, app unit tests, `egui_kittest` UI tests, offscreen
render tests (feature `render-tests`), release performance tests

**Target Platform**: Linux desktop (acceptance); Windows and macOS not gated

**Project Type**: desktop application (core library crate plus app crate with a thin binary)

**Performance Goals**: list opening, scrolling and filtering within 100 ms with 1 000 signals
(SC-003)

**Constraints**: every list control usable by keyboard; header height independent of the number of
signals; no `unsafe`

**Scale/Scope**: 3 user stories; hundreds to 1 000 signals

## Constitution Check

*GATE: Must pass before Phase 0 research. Re-check after Phase 1 design.*

| Principle | Status | Evidence |
|-----------|--------|----------|
| I. English | PASS | All artifacts, identifiers and UI text are in English. |
| II. Rust | PASS | Rust only, stable, no `unsafe`, no new dependency. |
| III. Idiomatic | PASS | `Selection` and `ColorSlot` encode the color rules in types, replacing a string vector and an index modulo the palette. |
| IV. SOLID | PASS | Selection, listing, palette and popup each have one module. No new trait. |
| V. Tests | PASS | Core unit tests for selection and listing; UI tests per story; regression test for schematic keys behind the list; palette contrast test; performance test. |
| VI. Modular | PASS | Rules in the core, drawing in the app, which depends on the core only. |
| VII. SemVer | PASS | Before 1.0.0 and nothing incompatible for users' files: each commit increments the patch number from the current 0.2.5, including the commit of these documents. The core gains public types; it has no outside users and ships with the app. |
| Qucs-S reference | PASS | Not relied upon; no code or asset is taken from it. |
| License | PASS | No new dependency. |
| Workflow gates | PASS | Listed in [quickstart.md](quickstart.md). |

**Gate result**: PASS.

**Post-design re-check (after Phase 1)**: PASS. No crate, trait or dependency is added. One known
limitation of color sharing across the plots of one result is recorded in research R5.

## Project Structure

### Documentation (this feature)

```text
specs/004-signal-selector/
├── spec.md
├── plan.md              # This file
├── research.md          # Phase 0
├── data-model.md        # Phase 1
├── quickstart.md        # Phase 1
├── contracts/           # Phase 1
│   ├── ui.md
│   └── trace-colors.md
├── checklists/requirements.md
└── tasks.md             # Phase 2 (/speckit-tasks)
```

### Source Code (repository root)

`+` new, `~` changed.

```text
crates/rigelspice-core/src/signal/
├── mod.rs                ~
├── selection.rs          + Selection, ColorSlot
└── listing.rs            + SignalGroup, SignalEntry, natural order, filter

src/
├── app.rs                ~ keyboard ownership while the list is open
├── ui/canvas/interaction.rs  ~ same for canvas keys
└── ui/plot_pane/
    ├── mod.rs            ~ header uses the selector
    ├── signal_list.rs    + button and popup
    ├── palette.rs        + the two palettes
    ├── view.rs           ~ Selection, filter, open flag
    ├── traces.rs         ~ traces carry a color slot
    ├── draw.rs           ~ color from slot and theme
    ├── spectrum_view.rs  ~ same
    ├── math.rs           ~ show, hide and rename through Selection
    └── export.rs         ~ queries Selection

tests/
├── signal_selector.rs    + the three stories, colors, keyboard
├── common/mod.rs         ~ helper that displays a signal through the list
├── dock_and_plot.rs      ~ select through the list
├── plot_view.rs          ~ same
├── plot_cursors.rs       ~ same
├── plot_measure.rs       ~ same
├── plot_perf.rs          ~ 1 000 signals
└── plot_render.rs        ~ coverage constant for the new green
README.md                 ~ feature list
```

**Structure Decision**: the existing two-crate workspace. The header code leaves `plot_pane/mod.rs`
for its own module.

## Delivery Order

Each step builds, passes the gates and can ship alone.

1. **Core**: `Selection`, then `listing`, test first.
2. **Adopt `Selection`** in the plot pane with the check boxes still in place.
3. **Colors**: palettes, slots in traces, render test constant.
4. **US1**: button and popup, keyboard ownership, existing tests moved to the list.
5. **US2**: filter. **US3**: groups, order, bulk actions.
6. Performance test, README and the quickstart validation.

Steps 1 to 4 solve the reported problem.

## Risks

| Risk | Handling |
|------|----------|
| 1 000 rows are too slow | Release performance test; fall back to virtualized rows (research R2) |
| Keys reach the schematic behind the list | Regression tests for Delete, W and Escape |
| Popup placement fails in a small or side-docked pane | UI tests at a small window size and each dock side |
| Legend covers the plot with many displayed signals | Unchanged behavior, out of scope |

## Complexity Tracking

No constitution violations.
