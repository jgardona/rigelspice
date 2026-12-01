# Implementation Plan: ngspice Compatibility Modes in Simulation Settings

**Branch**: `feature/add-compatibility-mode` | **Date**: 2026-12-01 | **Spec**: [spec.md](spec.md)

**Input**: Feature specification from `specs/013-ngspice-compat-modes/spec.md`

## Summary

**Simulation → Settings…** gains a drop-down list of twelve compatibility modes. The choice is kept
with the settings and used by every run.

Approach:

- **Modes**: a core enum `CompatMode` holds each code, label and description in one place.
- **Run**: the run request carries the mode. For a mode other than **Not set**, the ngspice adapter
  writes a start-up file into its temporary run folder: the user's own start-up file followed by
  the mode. ngspice reads that file first, so the chosen mode wins and the user's other settings
  stay.
- **Settings**: stored as the code text, so an unknown value cannot lose the other settings.
- **Dialog**: the list and its description below the path controls; `Escape` closes the list, then
  the dialog.

Decisions and their evidence are in [research.md](research.md).

## Technical Context

**Language/Version**: Rust, edition 2024, stable toolchain (MSRV 1.95)

**Primary Dependencies**: `eframe`/`egui` 0.37, `serde`; ngspice 47 as a child process; no new
dependency

**Storage**: one new field in the persisted application settings; a file in the temporary run
folder. Circuit files do not change

**Testing**: `cargo test`; unit tests beside the code, `egui_kittest` UI tests, end-to-end tests
against ngspice (feature `ngspice-tests`), a release performance test, manual screenshot scenes
(feature `render-tests`)

**Target Platform**: Linux desktop (acceptance); Windows and macOS not gated

**Project Type**: desktop application (core library crate plus app crate with a thin binary)

**Performance Goals**: 95th percentile frame time at most 16.7 ms while opening the list, moving
through it and changing the entry (SC-005)

**Constraints**: with **Not set** a run is as today (FR-004); nothing is written outside the run
folder; no `unsafe`

**Scale/Scope**: 2 user stories; both crates change

## Constitution Check

*GATE: Must pass before Phase 0 research. Re-check after Phase 1 design.*

| Principle | Status | Evidence |
|-----------|--------|----------|
| I. English | PASS | All artifacts, identifiers and UI text are in English. |
| II. Rust | PASS | Rust only, stable, no `unsafe`, no new dependency. |
| III. Idiomatic | PASS | Modes are an enum matched exhaustively; I/O failures are `Result`; an unknown stored value is handled, not a panic. |
| IV. SOLID | PASS | The start-up file has its own module; the user interface still depends only on the `Simulator` port. No new trait. |
| V. Tests | PASS | Unit tests of codes, settings and file search; UI tests per acceptance scenario; end-to-end tests with the expected currents of SC-002 (analytical) and the mode reports of ngspice 47. |
| VI. Modular | PASS | Domain and ngspice handling in the core crate, list in the app; dependencies point inward. |
| VII. SemVer | PASS | Patch increment with each commit; see [research R8](research.md#r8-version) for the public field. |
| VIII. Manual | PASS | Pages and scenes listed under Manual and Visual Identity. |
| IX. Visual identity | PASS | Reviewed: no change, see below. |
| X. 60 fps | PASS | A release performance test drives the new list. |
| Qucs-S reference | PASS | Not relied upon; no code or asset is taken from it. |
| License | PASS | No new dependency. |
| Workflow gates | PASS | Listed in [quickstart.md](quickstart.md). |

**Gate result**: PASS.

**Post-design re-check (after Phase 1)**: unchanged. The design adds two core modules, one enum and
one field each to the run request, the settings and the dialog state; no crate, trait or
dependency.

## Project Structure

### Documentation (this feature)

```text
specs/013-ngspice-compat-modes/
├── spec.md
├── plan.md              # This file
├── research.md          # Phase 0
├── data-model.md        # Phase 1
├── quickstart.md        # Phase 1
├── contracts/
│   └── compatibility-mode.md
├── checklists/requirements.md
└── tasks.md             # Phase 2 (/speckit-tasks)
```

### Source Code (repository root)

`+` new, `~` changed.

```text
crates/rigelspice-core/
├── src/sim/
│   ├── compat.rs        + CompatMode
│   ├── startup.rs       + search for the user's start-up file; content of the generated one
│   ├── mod.rs           ~ RunRequest::compat_mode; re-export
│   └── ngspice.rs       ~ write the start-up file into the run folder
└── tests/
    ├── ngspice_e2e.rs   ~ modes, priority, kept settings, signal names
    └── examples_sim.rs  ~ the new field

src/
├── settings.rs          ~ compat_mode and its stored form
├── app.rs               ~ open, confirm and pass on the mode
└── ui/dialogs.rs        ~ the list, the description, Escape, the outcome

tests/
├── dialogs.rs           ~ the two stories, small window, performance test
├── desktop_fonts.rs     ~ the list at the largest text size
├── theme.rs             ~ the new field, if its dialog literals need it
└── manual_screenshots.rs ~ settings scenes

docs/manual/             ~ see below
README.md                ~ the feature in the list; the specification
Cargo.toml, Cargo.lock   ~ version
```

**Structure Decision**: the existing two-crate workspace.

## Manual and Visual Identity

| Page | Change |
|------|--------|
| `simulation.md` | New section on compatibility modes: choosing one, the entries, what circuit files do not record, priority over the ngspice configuration; picture of the open list |
| `getting-started.md` | The settings picture is retaken; link to the new section |
| `troubleshooting.md` | A failing run or an unexpected value may depend on the mode |
| `text-blocks.md` | Models and libraries: link to the section |
| `README.md` | The version described |

| Scene in `manual_screenshots.rs` | Change |
|----------------------------------|--------|
| `settings-dialog` | also checks **Compatibility mode** and **Not set** |
| `compatibility-list` (new) | the open list |

**Artwork review** (2026-12-01, on the finished feature): **no change**. The icon and thumbnail
show Orion, a resistor and a waveform, and the thumbnail's text names a schematic editor and
simulator frontend for ngspice; nothing depicts the settings dialog, so the maintainer has nothing
to publish.

## Complexity Tracking

No violation.
