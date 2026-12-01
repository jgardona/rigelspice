# Implementation Plan: Probe Tool

**Branch**: `feature/add-probe-by-clicking` | **Date**: 2026-12-01 | **Spec**: [spec.md](spec.md)

**Input**: Feature specification from `specs/015-probe-tool/spec.md`

## Summary

A **Probe** tool lets the designer click a net, a pin or an element of a simulated circuit and see
its voltage or current in the plot, with no new simulation and no label.

Approach, with the evidence in [research.md](research.md):

- **Keep the data**: specification 011 deletes the unlabeled voltages from the results. They are
  now kept, per plot, inside the `HiddenSignals` that `remove_from` already returns, so that the
  last run's data is still there to probe (R1).
- **Core**: a new `signal::probe` module holds the `ProbeSet`: probes, their anchors, signal names
  and the rules for adding, toggling, pruning and re-resolving them. It is plain data with no UI.
- **Plot**: the plot pane reads an *effective plot*, the results plus the vectors that probes
  reveal, cached by generation, so traces, cursors, measurements and export need no change (R5). A
  differential probe is a math signal (R6). The signal list gains a **Probed** group.
- **Canvas**: a `Tool::Probe` with a Single and a Differential mode, key `P`, a panel icon and
  markers drawn in the trace color. A click becomes a `CanvasOutput` request that the app
  resolves, because only the app holds the results (R9).
- **Consistency**: a probe is made only while the drawing generates the netlist that was
  simulated (R4), and messages name every reason a click adds nothing.
- **Session only**: the `ProbeSet` lives in `App`, outside `Document`, the file writer and the
  undo history (R8).

## Technical Context

**Language/Version**: Rust, edition 2024, stable toolchain (MSRV 1.95)

**Primary Dependencies**: `eframe`/`egui` 0.37, `egui_plot` 0.38; no new dependency

**Storage**: N/A; probes are kept in memory only and nothing new is written to files or settings

**Testing**: `cargo test`; core unit tests; core tests against ngspice (feature `ngspice-tests`);
`egui_kittest` UI tests; release performance tests; manual screenshot scenes (feature
`render-tests`)

**Target Platform**: Linux desktop (acceptance); Windows and macOS not gated

**Project Type**: desktop application over a core library crate

**Performance Goals**: 95th percentile frame time of 16.7 ms while probing and drawing markers
with 40 displayed signals and 20 probes (Principle X, SC-006)

**Constraints**: the saved file is byte-identical with or without probes (FR-012); no new
simulation when a probe is added (FR-003); probes are outside the undo history (FR-015)

**Scale/Scope**: results of tens of thousands of samples per signal; up to tens of probes

## Constitution Check

*GATE: passed before Phase 0; re-checked after Phase 1 design.*

| Principle | Result |
|-----------|--------|
| I. English language | Pass. All artifacts, identifiers and messages are English. |
| II. Rust | Pass. No `unsafe`, no new dependency. |
| III. Idiomatic code | Pass. The mode and the probe kinds are enums; failures are a `ProbeError` enum with messages; public items are documented. |
| IV. SOLID | Pass. `ProbeSet` is a closed set of kinds in an enum with exhaustive matching. Resolving a click to a signal is a pure function of connectivity and a result lookup trait, so the canvas does not depend on simulation code. |
| V. Tests | Pass. Unit tests beside `signal::probe`; integration tests in `tests/probe_tool.rs` and the core `tests/probe_ngspice.rs` (see Test plan); expected numbers are cited. |
| VI. Modular architecture | Pass. Logic is in `rigelspice-core::signal::probe`; the canvas module `src/ui/canvas/probe.rs` only draws and reports clicks. |
| VII. Semantic versioning | Pass. The change is a backward-compatible feature before 1.0.0: version 0.4.7 becomes 0.4.8 in `Cargo.toml` and `Cargo.lock` in the same commit. |
| VIII. Illustrated manual | Pass. New page `docs/manual/probe.md` and updates, with screenshots from `tests/manual_screenshots.rs`; see Manual below. |
| IX. Visual identity | Pass. Reviewed: the icon and the thumbnail show the Orion circuit and a waveform, and a probe marker adds nothing they depict. **No change**; no report to the maintainer. |
| X. Responsive UI | Pass, with a test. `tests/probe_perf.rs` measures the 95th percentile frame time while probing, with 40 displayed signals of a thousand samples and 20 probes, in release builds; the plot with 100 signals of five thousand samples takes 36 to 86 ms by itself, a deviation that the constitution records for the plot pane (Principle X, migration note). |
| Reference source (Qucs-S) | Not relied upon. Qucs-S has no probe tool of this kind; nothing is copied. |
| License | Pass. No dependency is added. |

**Deviation record**: none. The one widening of the spec, a probe refused while the circuit's
netlist differs from the simulated one, is written into spec FR-011 and User Story 4.

## Project Structure

### Documentation (this feature)

```text
specs/015-probe-tool/
├── plan.md              # This file
├── research.md          # Phase 0
├── data-model.md        # Phase 1
├── quickstart.md        # Phase 1
├── contracts/
│   └── probe-ui.md      # Phase 1: the user-facing contract
├── checklists/
│   └── requirements.md
└── tasks.md             # Created by /speckit-tasks
```

### Source code

```text
crates/rigelspice-core/
├── src/signal/
│   ├── mod.rs               # + pub mod probe
│   ├── probe.rs             # NEW: ProbeSet, Probe, ProbeKind, ProbeError, resolve_*
│   ├── unlabeled.rs         # CHANGED: HiddenSignals keeps the removed vectors; reveal()
│   └── listing.rs           # CHANGED: SignalGroup::Probed
└── tests/
    └── probe_ngspice.rs     # NEW: probes against real ngspice results

src/
├── app.rs                   # CHANGED: owns the ProbeSet; handles the probe click; version of
│                            #   run_netlist compared with the drawing; prunes after edits
├── ui/
│   ├── component_bar.rs     # CHANGED: ToolKind::Probe
│   ├── icons.rs             # CHANGED: the Probe tool icon
│   ├── canvas/
│   │   ├── interaction.rs   # CHANGED: Tool::Probe, key P, status line, CanvasOutput::probe_click
│   │   ├── probe.rs         # NEW: markers, the mode switch, the first-click state
│   │   └── mod.rs           # CHANGED: draws markers after the schematic
│   └── plot_pane/
│       ├── view.rs          # CHANGED: effective plot cache, emphasized signal
│       ├── signal_list.rs   # CHANGED: Probed group
│       ├── math.rs          # CHANGED: MathSignal owner flag for probe-owned signals
│       └── draw.rs          # CHANGED: thicker stroke for the emphasized trace

tests/
├── probe_tool.rs            # NEW: UI scenarios of all six user stories
├── probe_perf.rs            # NEW: release frame time test (Principle X)
└── manual_screenshots.rs    # CHANGED: probe scenes

docs/manual/
├── probe.md                 # NEW
├── plot-pane.md, editing.md, components.md, shortcuts.md,
│   troubleshooting.md, README.md           # CHANGED
└── images/                  # NEW: probe screenshots
```

**Structure Decision**: logic in the core crate, drawing and input in the application crate, as
the project already splits them (Principle VI). One new module per crate, no new crate.

## Design notes

- **Click resolution** (in `App`, because it needs results): the canvas reports the clicked grid
  point, whether `Shift` was held, and the active mode. The app then (1) refuses with a message if
  there is no result or the generated netlist differs from `run_netlist`; (2) builds
  `Connectivity` of the drawing; (3) finds a terminal, wire, junction or label for a net, or a
  component body for a current; (4) asks `ProbeSet` to toggle or start a probe. Errors are
  `ProbeError` values whose `Display` is the message of the contract.
- **Re-resolving**: after each successful run, and after an edit, `ProbeSet::refresh` recomputes
  each probe's signal name from its anchor, so a label added later turns `v(n001)` into `v(out)`
  without a second probe, and a probe whose anchor is gone is removed (FR-014).
- **Effective plot**: `PlotView::effective_plot(plot_index)` returns the results' plot with the
  withheld vectors of the probes appended; it is cached by `generation` and by the probe set's own
  revision counter. `HiddenSignals::reveal` makes `Expression` accept exactly the probed names.
- **Colors and emphasis**: a marker takes the color of its signal's slot in the displayed
  selection and a neutral color when the signal is not displayed; the plot's emphasized signal
  comes from selecting a trace or a marker.

## Test plan

- **Core unit** (`signal::probe`, `signal::unlabeled`, `signal::listing`): toggling a probe;
  a differential probe's name and its sides; `Esc` and same-net handling; refresh after a label is
  added; pruning; withheld vectors survive `remove_from` and `reveal` exposes only the probed name;
  `Probed` group order. Expected values are computed by hand and recorded in each test.
- **Core against ngspice** (`tests/probe_ngspice.rs`, feature `ngspice-tests`): a divider with an
  unlabeled net: the probed `v(n001)` equals the analytical divider value; a differential probe
  equals `v(a) − v(b)` sample for sample (SC-003); a source current and an inductor current are
  present; a resistor current is absent without `.save` and present with it, and the message says
  so.
- **UI** (`tests/probe_tool.rs`, `egui_kittest`): one scenario per acceptance scenario of the six
  user stories, including the messages of User Story 4, the pending state of the differential
  probe, `Shift`, removal from either marker, that no simulation starts, and that saving with
  probes gives the same bytes as without.
- **Performance** (`tests/probe_perf.rs`, release, `--include-ignored`): 95th percentile frame time
  at most 16.7 ms while adding and removing probes and moving the pointer over 20 probes with 40
  displayed signals of a thousand samples.
- **Existing tests**: spec 011 tests keep passing unchanged except where `HiddenSignals` lost
  `Eq`.

## Manual and identity

- **Manual** (Principle VIII): new page `docs/manual/probe.md` with the tool, the shortcut, the
  Single and Differential modes, `Shift`, current probes, the messages, and that probes are not
  saved. Updated: `plot-pane.md` (the Probed group and the sentence that says to add a label),
  `editing.md` and `components.md` (the tool), `shortcuts.md` (`P`, `Shift`+click),
  `troubleshooting.md` (the new messages) and `README.md`. Illustrations come from
  `tests/manual_screenshots.rs`: a single probe, a differential probe in its first-click state, a
  differential probe done, a current probe and a message. Every image has a text alternative.
- **Identity** (Principle IX): reviewed, no change to the icon or the thumbnail.

## Complexity Tracking

No violations to justify.
