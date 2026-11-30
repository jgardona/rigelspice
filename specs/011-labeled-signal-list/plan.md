# Implementation Plan: Signal List of Labeled Signals

**Branch**: `feature/hide-signals-unused` | **Date**: 2026-11-30 | **Spec**: [spec.md](spec.md)

**Input**: Feature specification from `specs/011-labeled-signal-list/spec.md`

## Summary

Voltages of nodes the user did not name, and currents inside subcircuits, leave the results of
every analysis as the plot pane shows them.

Approach: instead of teaching each consumer to skip signals, the application takes the unlabeled
voltages out of the results once, when a run succeeds.

- **Core**: `Connectivity` and `Netlist` tell which node names were generated. A new
  `signal::unlabeled` module recognizes unlabeled voltages from the simulated netlist and removes
  them from every plot, with the internal currents. It returns the removed names, which the
  operating-point table uses for the signal stored as its scale.
- **App**: a run remembers the unlabeled nodes of its netlist. The list, the default signal, math
  signals, export and measurements then follow with no change of their own.
- **Math**: an expression that names a removed voltage is refused with a message that says the node
  needs a label.

Script signals need no detection: only names known to be unlabeled are removed. Decisions and
their evidence are in [research.md](research.md).

## Technical Context

**Language/Version**: Rust, edition 2024, stable toolchain (MSRV 1.95)

**Primary Dependencies**: `eframe`/`egui` 0.37, `egui_plot` 0.38; no new dependency

**Storage**: N/A; nothing new is saved in files or settings

**Testing**: `cargo test`; core unit tests, core tests against ngspice (feature `ngspice-tests`),
`egui_kittest` UI tests, release performance tests, manual screenshot scenes (feature
`render-tests`)

**Target Platform**: Linux desktop (acceptance); Windows and macOS not gated

**Project Type**: desktop application (core library crate plus app crate with a thin binary)

**Performance Goals**: 95th percentile frame time at most 16.7 ms while opening, scrolling,
filtering the signal list and opening, scrolling, typing in the **Math…** dialog, with 1 000
signals (SC-004)

**Constraints**: the simulated netlist, the saved file and the output log do not change;
no `unsafe`

**Scale/Scope**: 3 user stories; up to 1 000 signals

## Constitution Check

*GATE: Must pass before Phase 0 research. Re-check after Phase 1 design.*

| Principle | Status | Evidence |
|-----------|--------|----------|
| I. English | PASS | All artifacts, identifiers and UI text are in English. |
| II. Rust | PASS | Rust only, stable, no `unsafe`, no new dependency. |
| III. Idiomatic | PASS | `UnlabeledNodes` and `HiddenSignals` are types of their own; a new `MathError` variant replaces a message built from strings. |
| IV. SOLID | PASS | One module decides what is unlabeled. Consumers of results are unchanged. No new trait. |
| V. Tests | PASS | Core unit tests of the rule, tests against ngspice for the real names, a UI test per story, performance tests. |
| VI. Modular | PASS | The rule is in the core and depends on netlist and result types only; the app wires it. |
| VII. SemVer | PASS | Before 1.0.0 and files stay compatible: patch increment from 0.4.0 with each commit, including the commit of these documents. |
| VIII. Manual | PASS | Pages and screenshot scenes listed under Manual and Visual Identity. |
| IX. Visual identity | PASS | Reviewed: no change, see below. |
| X. 60 fps | PASS | Measured before design: p95 at most 7 ms with 1 000 signals ([research R6](research.md)). Tests enforce 16.7 ms. |
| Qucs-S reference | PASS | Not relied upon; no code or asset is taken from it. |
| License | PASS | No new dependency. |
| Workflow gates | PASS | Listed in [quickstart.md](quickstart.md). |

**Gate result**: PASS.

**Post-design re-check (after Phase 1)**: PASS. No crate, trait or dependency is added. Two rare
limitations of the rule are recorded in [research R3](research.md).

## Project Structure

### Documentation (this feature)

```text
specs/011-labeled-signal-list/
├── spec.md
├── plan.md              # This file
├── research.md          # Phase 0
├── data-model.md        # Phase 1
├── quickstart.md        # Phase 1
├── contracts/
│   └── listed-signals.md
├── checklists/requirements.md
└── tasks.md             # Phase 2 (/speckit-tasks)
```

### Source Code (repository root)

`+` new, `~` changed.

```text
crates/rigelspice-core/src/
├── connectivity.rs        ~ a net says whether its name was generated
├── netlist/writer.rs      ~ Netlist lists generated and labeled node names
├── signal/
│   ├── mod.rs             ~
│   ├── unlabeled.rs       + UnlabeledNodes, HiddenSignals
│   └── math.rs            ~ MathError::UnlabeledNode, shared name comparison
└── sim/results.rs         ~ PlotData::is_operating_point

crates/rigelspice-core/tests/
├── ngspice_e2e.rs         ~ divider, subcircuits (also of an included file) and script
└── examples_sim.rs        ~ every bundled example (SC-002)

src/
├── app.rs                 ~ remember unlabeled nodes at start, remove them on success
└── ui/plot_pane/
    ├── mod.rs             ~ operating-point test moves to the core
    ├── view.rs            ~ holds the hidden signals of the shown results
    └── math.rs            ~ refuse hidden voltages

tests/
├── signal_selector.rs     ~ the three stories
├── dock_and_plot.rs       ~ the fake sweep result gets a name that is not a generated one
├── plot_perf.rs           ~ signal list at 16.7 ms p95; Math dialog test
└── manual_screenshots.rs  ~ scenes whose signals change

docs/manual/               ~ see below
Cargo.toml, Cargo.lock     ~ version
```

**Structure Decision**: the existing two-crate workspace.

## Manual and Visual Identity

| Page | Change |
|------|--------|
| `plot-pane.md` | Which signals are listed and how to make a voltage appear |
| `math-and-spectrum.md` | Only listed signals can be used; the refusal message |
| `simulation.md` | Unlabeled nodes keep generated names in the netlist but are not listed |
| `troubleshooting.md` | New entry: a voltage is missing from the list |
| `README.md` | `Describes RigelSpice` version |

Screenshots: `signal-list.png` and `math-dialog.png`; any other picture that changes when the
scenes are regenerated is reviewed.

**Visual identity review**: the feature changes which entries a list shows. The icon and thumbnail
stay accurate and complete. **No change.**

## Delivery Order

Each step builds, passes the gates and can ship alone.

1. **Core**: generated and labeled names in `Netlist`; `unlabeled` module, test first.
2. **US1 and US2**: the app removes unlabeled voltages after a run; script signals are covered by
   tests of the same step.
3. **US3**: hidden signals in the plot view and the math refusal. The dialog's buttons and examples,
   and unavailable math signals, already follow from step 2 and get their tests here.
4. Core tests against ngspice and over the bundled examples.
5. Performance tests, manual, screenshots, quickstart validation.

## Risks

| Risk | Handling |
|------|----------|
| A named voltage is hidden by mistake | Only names known to be unlabeled are removed; labels win over every other rule |
| ngspice names internal nodes differently in another version | Tests against ngspice assert the exact names |
| A result is shared when the app edits it, forcing a copy | The run handle is dropped first; a copy is then at most a rare, single one |
| Tests that rely on generated names break | One fake result uses `v(n001)`; it is renamed in step 2 |

## Complexity Tracking

No constitution violations.
