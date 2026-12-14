# Implementation Plan: Missing Parts and Part Shortcuts

**Branch**: `feature/add-missing-parts` | **Date**: 2026-12-06 | **Spec**: [spec.md](spec.md)

**Input**: Feature specification from `/specs/024-missing-parts/spec.md`

## Summary

Eight new components (ideal and symmetrical transformer, two and three mutual inductors, n- and
p-channel JFET, two- and four-terminal transmission line) with symbols, popups, netlist lines,
import, file format version 7 and examples, plus one-key placement of the common parts
(`R C L G D Q M J T V I`) with cycling, in the style of other simulators.

The transformer has no ngspice element, so its Qucs-S helper subcircuit is written into the netlist
once, which keeps files runnable by `ngspice -b` (research R1). Mutual inductors are one component
that writes its inductors and `K` lines (R3). JFETs reuse the model scheme of the other
semiconductors (R4). Lines use ngspice's lossless `T`; the loss value is kept and reported as
unused (R5). The keys are a pure table of kind families in the user interface layer, and three old
shortcuts move, which is a breaking change before 1.0.0 (R8).

## Technical Context

**Language/Version**: Rust, edition 2024, stable, MSRV 1.95

**Primary Dependencies**: existing only (eframe/egui 0.37, serde_json, thiserror, rfd). No new one.

**Storage**: circuit files (`.cir` with annotations), new format version 7 for files with new parts

**Testing**: `cargo test`; ngspice tests behind `ngspice-tests`; egui_kittest; release frame-time tests

**Target Platform**: desktop; verified on Linux with ngspice 47

**Project Type**: desktop application over a GUI-free core library

**Performance Goals**: 95th percentile frame time at most 16.7 ms for the panel, symbols and keys

**Constraints**: files stay runnable with `ngspice -b`; old files open and give the same results

**Scale/Scope**: 8 component kinds, 11 shortcut keys, 4 examples, about 10 manual pages touched

## Constitution Check

| Principle | Status | How |
|-----------|--------|-----|
| I English | Pass | All artifacts, messages and key names in English |
| II Rust | Pass | No `unsafe`, no new dependency |
| III Idiomatic | Pass | Typed parameter structs from the existing `param_struct!`; validation returns errors, no panics |
| IV SOLID | Pass | Kind families are data (a table), not a branching chain; netlist, import and drawing each stay in their module |
| V Tests | Pass | Unit tests beside code; core integration tests that run ngspice with the source of each expected value recorded (analytical ratio, delay, `beta(vgs-vto)^2`); regression tests for moved shortcuts |
| VI Modular | Pass | Core holds kinds, parameters, netlist, import, format and checks; the app holds symbols, popups, panel and the key table |
| VII Version | Pass | 0.5.6 to 0.6.0: incompatible change (keys move), pre-1.0 so MINOR; `Cargo.lock` updated in the same commit |
| VIII Manual | Pass | Components, shortcuts, editing, files, model library and limits pages updated; a page for each part family with screenshots from `tests/manual_screenshots.rs` |
| IX Identity | Reviewed, no change | The icon and thumbnail show Rigel, the Orion belt, a resistor and a waveform; they name no component set, so the new parts make them neither inaccurate nor incomplete. The thumbnail is unchanged, so there is nothing for the maintainer to publish |
| X Responsive | Pass | Tests: panel with 43 items, dense circuit of the new parts, repeated key presses, all at 16.7 ms p95 in release |
| Reference source | Pass | `transformer`, `symtrafo`, `mutual`, `mutual2`, `jfet`, `tline`, `tline_4port` and `xfmr.cir` cited in research; one Qucs-S defect found (four-terminal line pairing) and not copied |
| License | Pass | `xfmr.cir` and the symbol shapes are GPL-2.0-or-later, compatible; notices kept and added to the model library notice |

**Deviation recorded**: none. Changing `R`, `L` and `M` breaks habits of current users; it was
decided by the maintainer and is stated in the release notes (FR-020).

Re-checked after design (data model and contracts): unchanged, no violations.

## Project Structure

### Documentation (this feature)

```text
specs/024-missing-parts/
├── plan.md  research.md  data-model.md  quickstart.md
├── contracts/   netlist-lines.md, circuit-file.md, keyboard-shortcuts.md
├── checklists/  requirements.md
└── tasks.md     (from /speckit-tasks)
```

### Source Code (repository root)

```text
crates/rigelspice-core/src/
├── schematic/component/
│   ├── mod.rs            8 new kinds, terminals, defaults, letters, names; ALL grows to 43
│   ├── magnetic.rs       new: TransformerParams, SymTransformerParams, MutualParams, Mutual3Params
│   ├── line.rs           new: LineParams
│   ├── semiconductor.rs  JfetParams
│   └── library_part.rs   PartSymbol::Njf, Pjf
├── netlist/
│   ├── elements/magnetic.rs   new: lines and import of X rigel_xfmr, L/K groups
│   ├── elements/device.rs     J lines and models; T lines
│   └── writer.rs              the once-only rigel_xfmr subcircuit
├── document/format.rs, part_format.rs   k values, alpha/temp keys, version 7
├── check.rs                  value ranges, unused-loss warning
└── library/                  regenerated JFET parts (if they convert)

src/ui/
├── canvas/symbols/{magnetic.rs, jfet.rs, line.rs}   new drawings
├── component_bar.rs          slots and tooltips for the new kinds and keys
├── part_keys.rs              new: the key families and `next` (pure)
├── menu.rs                   shortcut table, Edit menu texts, new Command::AttachPart
└── param_dialog.rs           popups for the new parameter sets
crates/rigelspice-core/library/NOTICE.md, docs/, examples/, tests/
```

**Structure Decision**: extend the existing two-crate layout; new files only where a family is
large enough to stand alone, as `file.rs` did in feature 023.

## Phasing for tasks

1. **Core kinds** (blocks everything): kinds, parameters, terminals, netlist lines, import, file
   format, checks. Independent per family, so transformers, JFETs and lines can be built in
   parallel files after the shared enum changes land.
2. **Symbols and popups**, per family.
3. **Keys** (story 4): `part_keys.rs`, the menu table, tooltips, rotate check. Needs only the
   existing kinds first; new kinds join its families as they land.
4. **Library**: JFET parts through the generator, if they convert.
5. **Examples, manual, screenshots, identity review, version 0.6.0, performance tests.**

## Complexity Tracking

No violations to justify.
