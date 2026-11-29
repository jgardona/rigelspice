# Implementation Plan: Qucs-S ngspice Examples

**Branch**: `feature/add-examples-rigel` | **Date**: 2026-11-29 | **Spec**: [spec.md](spec.md)

**Input**: Feature specification from `/specs/009-qucs-ngspice-examples/spec.md`

## Summary

Add an `examples/` folder with the Qucs-S ngspice examples that RigelSpice can draw completely: 46
delivered; of the 47 candidates one, `chargepump.sch`, is listed as not ported
([research R1 and R10](research.md)). A one-time converter takes
the circuit from the Qucs-S netlist and the drawing from the `.sch` file; simulation scripts and
descriptions are finished by hand. An index accounts for all 109 originals, and automated checks
keep every example loading, simulating and matching the original results.

## Technical Context

**Language/Version**: Rust stable, edition 2024, `rust-version` 1.95

**Primary Dependencies**: existing only; the checks use `rigelspice-core` and `serde_json`

**Storage**: circuit files (`.cir`, format versions 2 and 3, unchanged) and one Markdown index

**Testing**: `cargo test`; `ngspice-tests` feature for simulations; `egui_kittest` for layout and
manual pictures

**Target Platform**: as the application (Linux desktop, ngspice-47 for recorded results)

**Project Type**: desktop application with a core library

**Performance Goals**: each example simulates in under 30 s (delivered maximum: 9.7 s,
`nutmeg-script.cir`)

**Constraints**: no dependency of build or tests on `../qucs_s`; running an example writes nothing
into the examples folder

**Scale/Scope**: 46 examples, up to 65 circuit parts each; 109 index entries, 63 of them not ported

## Constitution Check

*GATE: constitution 2.1.0. Passes before Phase 0 and after Phase 1.*

| Principle | Status | How the design meets it |
|-----------|--------|-------------------------|
| I. English | Pass | examples, index and messages in English (rule E10) |
| II. Rust | Pass | converter and checks in Rust; no new dependency; no `unsafe` |
| III. Idiomatic | Pass | checks use core types and the document reader; Qucs-S behavior is not transliterated |
| IV. SOLID | Pass | the checks use the public document, check and simulator interfaces; no new abstraction |
| V. Tests | Pass | integration tests for files, index, layout and simulation; tolerances and sources of expected values recorded; regression test for the analysis check |
| VI. Modular | Pass | one fix in `rigelspice-core::check`; no new module in the product |
| VII. Versioning | Pass | backward compatible before 1.0: `0.3.2`, then one increment for each further commit |
| VIII. Manual | Pass | see below |
| IX. Identity | Pass | see below |
| Reference source | Pass | sources cited in research and per example; derived values stored here; Qucs-S not modified |
| License | Pass | Qucs-S examples are GPL-2.0-or-later, with notice and citations ([research R7](research.md)) |
| Workflow | Pass | specification and plan precede implementation; tasks include manual and identity work |

**Manual impact**: a new page `docs/manual/example-circuits.md` (where the examples are, how to
open and run one, how to read a sweep) with one new screenshot scene of an opened example; links
from `docs/manual/README.md` and the project `README.md`; the stated version is updated.

**Identity review**: examples add no capability that the icon depicts: no change. Reviewed on
2026-11-29: this feature changes no artwork. At the first review the repository held no
thumbnail; it was created afterwards with tasks T046–T050 of feature 006. Reviewed against this
feature on 2026-11-29: the examples do not make it inaccurate or incomplete.

**Spec note**: the specification assumes no new components, analyses or plot types. The one product
change is a bug fix needed by FR-006 ([research R6](research.md)).

**One-time converter**: it is not application, library, test or build code and is not committed, so
Principle V does not apply to it; its output is verified by the committed checks.

## Design

### Porting steps, per example

1. Export the netlist with Qucs-S and record reference checkpoints from its ngspice run.
2. Convert netlist and schematic with the converter; confirm node equivalence
   ([research R2](research.md), R3).
3. Write the `.control` section, sweeps and post-processing ([research R4](research.md), R5).
4. Add title, description and source paintings; adjust the layout using the rendered picture.
5. Add the index row; run the checks.

### Order of delivery

1. Checks, index skeleton and the analysis-check fix.
2. First slice (US1): one example per category, covering transient, DC, AC, a sweep, an op-amp and
   post-processing.
3. Remaining examples, by category.
4. Completed index (US2), simulation checks (US3), manual, README, identity review, version.

### Risks

| Risk | Response |
|------|----------|
| An example differs by more than 1% after porting | find the netlist difference; if it cannot be removed, record it, or list the original as not ported |
| A large schematic stays crowded after conversion | move text and labels by hand; the layout test and rendered review decide |
| Another ngspice version gives other results | the tolerance absorbs small differences; the recorded version is stated in the checkpoint file |
| `cargo clean` removes the uncommitted converter | rewrite is acceptable; finished `.cir` files do not depend on it |

## Project Structure

### Documentation (this feature)

```text
specs/009-qucs-ngspice-examples/
├── plan.md
├── research.md
├── data-model.md
├── quickstart.md
├── contracts/examples.md
└── tasks.md             # created by /speckit-tasks
```

### Source Code (repository root)

```text
examples/                                   # new: README.md (index) and *.cir by category
crates/rigelspice-core/src/check.rs         # analysis commands inside .control
crates/rigelspice-core/tests/examples.rs    # new: file and index rules
crates/rigelspice-core/tests/examples_sim.rs            # new: simulation and checkpoints
crates/rigelspice-core/tests/data/examples/checkpoints.json   # new
tests/examples_layout.rs                    # new: overlap rule and rendered review
tests/manual_screenshots.rs, tests/manual.rs
docs/manual/example-circuits.md, docs/manual/README.md, README.md
Cargo.toml, Cargo.lock                      # version
target/qucs-port/                           # converter, not committed
```

**Structure Decision**: the existing workspace. Examples are data at the top level; Cargo's use of
`examples/` for Rust example programs only picks up `.rs` files, and none are placed there. GUI-free
checks live in the core crate; the layout check needs the symbol sizes of the application crate.

## Complexity Tracking

No violations.
