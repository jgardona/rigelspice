# Implementation Plan: Simulation List in the Bottom Panel

**Branch**: `enhancement/simulation-types-to-bottom-panel` | **Date**: 2026-12-12 | **Spec**: [spec.md](spec.md) | **Research**: [research.md](research.md) | **Data model**: [data-model.md](data-model.md) | **Contract**: [contracts/ui.md](contracts/ui.md) | **Quickstart**: [quickstart.md](quickstart.md)

## Summary

The results drop-down (`plot_select`) leaves the plot pane. A new **Results** tab of the bottom panel, beside Simulation, holds a list of the results of the last run, one entry per plot of the result set, with the one shown marked; clicking an entry shows it. The plot pane keeps only oscilloscope controls, and while an operating point is the result shown the pane is not drawn at all (spec 029 kept it as a selector-only row; with no selector it would be empty). Nothing about results, probes, meters or export changes: they already read `PlotView::plot_index`, which stays the single source of truth for "the result shown".

Delivery in two phases, each shippable:

1. **List and its command** (User Stories 1 and 3): the list in the Results tab, a command that changes the result shown, the Operating Point tab switch. The drop-down is still in the pane.
2. **Plot pane without the selector** (User Story 2): remove the drop-down, hide the pane for an operating point, update tests and manual.

## Technical Context

**Language/Version**: Rust, edition 2024, stable. Version 0.6.5 -> 0.6.6 (Constitution VII: before 1.0.0 a backward-compatible change is a PATCH), with `Cargo.lock` in the same commit.

**Primary Dependencies**: existing only (`eframe`/`egui`). None added (Constitution II).

**Storage**: none. The result shown is not saved (spec assumption).

**Testing**: `cargo test`, capped (`-j2`, `RUST_TEST_THREADS=2`; memory `cap-heavy-cargo-builds`). Pure helpers in `#[cfg(test)]` modules; list, click and hidden pane with `egui_kittest` in `tests/`; a frame-time test beside `tests/bottom_panel_performance.rs`.

**Target Platform**: Linux, macOS and Windows desktop.

**Project Type**: desktop application (single crate plus `rigelspice-core`).

**Performance Goals**: 95th percentile frame <= 16.7 ms while the list is shown and clicked with 100 entries (Constitution X; far more than a run produces).

**Constraints**: the list only reads names from the result set, which stay owned by the application (`last_success`); no allocation per frame beyond the labels. The panel must keep Simulate and Stop visible at its minimum height.

**Scale/Scope**: 1 to about 10 results per run. Files touched: about six.

## What exists today (verified by reading)

| Piece | Where | Behavior relevant here |
| --- | --- | --- |
| Results selector | `src/ui/plot_pane/mod.rs` `show`, `ComboBox "plot_select"` | Shown when the run has several plots, or when the result is an operating point. Choosing an entry sets `view.plot_index`, `view.reset = true`, `view.last_x_range = None`. |
| Result shown | `PlotView::plot_index` (`src/ui/plot_pane/view.rs`) | Read by probes, meters, export and the plot. Clamped to 0 by `on_new_results` when out of range. |
| Retracted pane | `src/ui/dock.rs` `show_plot_panel(ui, settings, fit, ..)`; `src/app.rs` computes `fit` when the shown plot `is_operating_point()` | Spec 029: a non-resizable panel the size of its selector row, without touching `settings.plot_size`. |
| Simulation tab | `src/ui/bottom_panel.rs` `simulation(ui, report, commands)` | Simulate/Stop buttons, separator, status line, separator, log. |
| Bottom panel input | `RunReport` (Copy) and `OpPanel`; `bottom_panel::show` returns `Vec<Command>` | `Command::Run`, `Command::Stop` are handled in `src/app.rs` (~l.667); `Command` is in `src/ui/menu.rs`. |
| Operating Point tab selection | `src/app.rs` `show_operating_point_tab`, `BottomTab::OperatingPoint` | Opens after a run that has an operating point when the panel is open. |
| Plot pane visibility | `Settings::plot_visible`, F6 and the Simulation menu | When off, `show_plot_panel` returns without drawing. |

Key findings:

- **One source of truth already exists.** Everything downstream reads `plot_index`; the list only has to write it through one method, so probes, meters, export and the table need no change.
- **A hidden plot pane would hide a chosen plot.** `plot_visible` is a user setting. Choosing a plot from the list while the pane is hidden must show it (decision R3).
- **`fit` loses its purpose.** With the selector gone, the selector-only row is an empty bar; the `fit` branch of `show_plot_panel` becomes "do not draw".

## Constitution Check

*GATE: passes before Phase 0; re-checked after Phase 1.*

| Principle | Check |
| --- | --- |
| I. English | All text and identifiers in English. Pass. |
| II. Rust | Rust only, stable, no `unsafe`, no new dependency. Pass. |
| III. Idiomatic | New public items documented; a command variant instead of a flag; `fmt` and `clippy -D warnings` run. Pass. |
| IV. SOLID | The list is a pure view of names plus one command; the change of result is one `PlotView` method. No new abstraction. Pass. |
| V. Tests | Unit tests for the method; kittest tests for the list, the click, the hidden pane; existing tests that assumed the drop-down are rewritten, not disabled. Pass. |
| VI. Modular | UI stays in `src/ui`; no core change. The list receives plain names, so the bottom panel knows nothing of results (as for `OpPanel`). Pass. |
| VII. Versioning | 0.6.5 -> 0.6.6 with `Cargo.lock`. Pass. |
| VIII. Manual | `docs/manual/simulation.md` and `plot-pane.md` updated, `interface.md` checked; screenshots regenerated by `tests/manual_screenshots.rs` with text alternatives. Planned in tasks. |
| IX. Visual identity | Icon and thumbnail reviewed: the change is internal layout; neither shows the drop-down or the plot pane header. No update expected; the outcome is recorded when the feature is accepted. |
| X. Responsive UI | A frame-time test with a long list, clicking entries (`tests/bottom_panel_performance.rs`). Pass. |

No deviation, so no Complexity Tracking.

## Project Structure

### Documentation (this feature)

```text
specs/030-simulation-list-tab/
├── plan.md
├── research.md
├── data-model.md
├── quickstart.md
├── contracts/
│   └── ui.md
├── checklists/
│   └── requirements.md
└── tasks.md              # /speckit-tasks, not created here
```

### Source Code (repository root)

```text
src/
├── app.rs                      # builds the list for the panel, handles Command::ShowResult, hides the pane for an operating point
├── ui/
│   ├── menu.rs                 # Command::ShowResult(usize)
│   ├── bottom_panel.rs         # BottomTab::Results, ResultsList, the list in its tab; the tab strip keeps its arrow in view
│   ├── dock.rs                 # show_plot_panel: `hide` replaces `fit`
│   └── plot_pane/
│       ├── mod.rs              # drop-down removed
│       └── view.rs             # PlotView::select_plot
tests/
├── bottom_panel.rs             # the list and its click
├── bottom_panel_performance.rs # frame time with a long list
├── op_table.rs                 # spec 029 pane tests rewritten for the hidden pane
└── manual_screenshots.rs       # pictures for the manual
docs/manual/
├── simulation.md
├── plot-pane.md
└── images/                     # regenerated pictures
```

**Structure Decision**: single crate as today; the change is confined to the UI layer.

## Phase 1 re-check

The design adds one command variant, one struct for the list, and one method; Principles IV and VI hold. No violation.

## Identity review (Constitution IX), 2026-12-12

The icon (`assets/identity/`) and the repository thumbnail show the star Rigel, the Orion constellation, waveforms and component symbols; neither shows the results drop-down or the plot pane header. Reviewed against this feature: no change, so no thumbnail to report to the maintainer.
