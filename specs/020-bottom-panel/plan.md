# Implementation Plan: Bottom Panel with Simulation and Compiler Tabs

**Branch**: `feature/bottom-panel` (spec directory `020-bottom-panel`) | **Date**: 2026-12-03 | **Spec**: [spec.md](spec.md)

## Summary

A retractable, resizable panel above the status bar with a Simulation tab (Simulate and Stop
buttons, status line, live log) and a placeholder Compiler tab. It reuses the existing Run and Stop
commands. The simulator port gains a non-blocking way to read output while a run is in progress,
and the output log window is removed in favor of the panel.

## Technical Context

**Language/Version**: Rust 2024, stable (rust-version 1.95)

**Primary Dependencies**: eframe/egui (existing). No new dependency.

**Storage**: two new fields in the persisted `Settings`

**Testing**: `cargo test`, egui_kittest harness with `FakeSimulator`, ngspice end-to-end tests

**Target Platform**: Linux desktop (Wayland, X11)

**Project Type**: desktop application plus core library crate

**Performance Goals**: 95th percentile frame time at most 16.7 ms with a 100,000-line log

**Constraints**: the interface never blocks on the simulator; new output visible within 0.5 s

**Scale/Scope**: one new UI module, one core trait method, one reader change

## Constitution Check

| Principle | Result | How |
|-----------|--------|-----|
| I English, II Rust, III Idiomatic | Pass | No `unsafe`, no new dependency |
| IV SOLID | Pass | Panel is its own module and returns `Command`s; the live log goes through the `RunHandle` port |
| V Tests | Pass | Unit tests for the output splitter and settings; integration tests per story |
| VI Modular | Pass | UI depends on core, not the reverse |
| VII Versioning | Pass | 0.5.1 → 0.5.2 (before 1.0, a compatible feature is PATCH) |
| VIII Manual | Pass | `simulation.md`, `interface.md`, `troubleshooting.md`, screenshots |
| IX Identity | Pass | Reviewed: the icon and thumbnail show no window layout, so no change |
| X Responsive | Pass | Log rows are virtualized; new release test `tests/bottom_panel_performance.rs` |

Post-design re-check: unchanged, no violations.

## Project Structure

```text
specs/020-bottom-panel/
├── plan.md, research.md, data-model.md, quickstart.md
└── contracts/ (run-output.md, bottom-panel.md)

crates/rigelspice-core/src/sim/
├── mod.rs            # LogUpdate, RunHandle::read_output
└── ngspice.rs        # carriage-return handling, incremental reads

src/
├── app.rs            # live log, panel wiring, Dialog::Log removed
├── settings.rs       # bottom_open, bottom_height
└── ui/
    ├── bottom_panel.rs   # NEW: tabs, toolbar, status line, log
    ├── icons.rs          # gear, stop square, status marks
    ├── dialogs.rs        # remove the log dialog
    └── mod.rs

tests/
├── bottom_panel.rs               # NEW
└── bottom_panel_performance.rs   # NEW
```

**Structure Decision**: existing two-crate layout; the panel is one module beside `dock.rs`.

## Risks

- **Existing UI tests and screenshots**: an expanded panel shrinks the canvas and plot, so tests
  that use fixed screen positions may fail, and every full-window manual screenshot changes.
  Test fixtures start with the panel retracted unless a test is about the panel; assertions are
  not weakened.
- **Changed test expectations**: `tests/simulate.rs`, `tests/dialogs.rs`,
  `tests/desktop_fonts.rs` and `tests/manual_screenshots.rs` refer to the removed log window.

## Complexity Tracking

No violations.

## Implementation notes

- **Identity review (T025)**: the icon and thumbnail show no window layout, so neither changed.
- The panel is drawn after the component bar, which keeps the full window height; drawn across
  the window, it pushed painting tools out of view.
- Besides the 60% limit, the panel leaves 260 points above it (or a top or bottom plot pane plus
  120), down to its own 120 minimum, so that a run does not hide the schematic or plot.
- Manual screenshots are taken with the panel retracted, except the log picture: the end of the
  log names temporary files, which would change the pictures on every run.
