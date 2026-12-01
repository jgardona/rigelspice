# Implementation Plan: prometheuscs Examples

**Branch**: `feature/bring-prometheus-examples` | **Date**: 2026-12-01 | **Spec**: [spec.md](spec.md)

**Input**: Feature specification from `/specs/014-prometheuscs-examples/spec.md`

## Summary

Add to `examples/` the prometheuscs circuits that the unchanged application can open and
simulate, in one collection with the existing examples, and remove the Qucs mentions from all
circuit files. A feasibility run found 185 circuits that simulate and agree within 5%, with 49
more still to be tried or fixed ([research R1](research.md), [candidates](candidates.md)). A
one-time converter builds the drawings; descriptions, analyses and layout are finished by hand.
The index and the automated checks cover both origins.

## Technical Context

**Language/Version**: Rust stable, edition 2024, `rust-version` 1.95

**Primary Dependencies**: existing only; the converter alone uses prometheuscs, outside the
repository

**Storage**: circuit files (format unchanged), one Markdown index, two JSON test data files

**Testing**: `cargo test`; `ngspice-tests` feature for simulations; `egui_kittest` for layout and
manual pictures

**Target Platform**: as the application (Linux desktop, ngspice-47 for recorded results)

**Project Type**: desktop application with a core library

**Performance Goals**: each example simulates in under 30 s

**Constraints**: no change to `src/` or `crates/rigelspice-core/src/`; no dependency of build or
tests on `../prometheuscs`; running an example writes nothing into the examples folder

**Scale/Scope**: 46 existing examples; 185 to 234 new ones (median 7 parts, largest 157); 483
index entries

No item needs clarification.

## Constitution Check

*GATE: constitution 2.2.0. Passes before Phase 0 and after Phase 1.*

| Principle | Status | How the design meets it |
|-----------|--------|-------------------------|
| I. English | Pass | examples, index and messages in English (rule E10) |
| II. Rust | Pass | committed checks in Rust; no new dependency; no `unsafe`. The feasibility probe's script is a throwaway and is not committed |
| III. Idiomatic | Pass | checks use core types and the document reader |
| IV. SOLID | Pass | public document, check and simulator interfaces; no new abstraction |
| V. Tests | Pass | file, index, layout and simulation tests; tolerances and sources of expected values recorded |
| VI. Modular | Pass | no product code changes |
| VII. Versioning | Pass | backward compatible before 1.0: `0.4.7`, then one increment per further commit |
| VIII. Manual | Pass | see below |
| IX. Identity | Pass | see below |
| X. Responsive interface | Pass | no interface element is added or changed |
| Reference source | Pass | prometheuscs is read only; derived values are stored here; sources cited in the index |
| License | Pass | both origins are GPL-2.0-or-later; notices and credits kept in the index ([R8](research.md), [R9](research.md)) |
| Workflow | Pass | specification and plan precede implementation; tasks include manual and identity work |

**Manual impact**: update `docs/manual/example-circuits.md` (both origins, the new topics, how a
timed switch reads), regenerate its screenshot if it shows a removed source line or if the folder
view changes, add one picture of a new example, and update the project `README.md` and the stated
version.

**Identity review**: examples add no capability that the icon or thumbnail depict. Expected
outcome: no change; confirmed and recorded during implementation.

## Design

### Order of delivery

1. **Check groundwork**: `sources.json`, the new I2 and I3, removal of the source line from the
   rules, per-checkpoint tolerance, parallel simulation checks, index credits.
2. **Converter and first slice** (US1): one example for each topic and for the verified
   substitutions, each passing all rules. This proves the drawing step before the bulk work.
3. **Verified circuits**, topic by topic, then the 22 to fix and the 27 untried: port or record
   the reason.
4. **One collection** (US2): the new E4 and the removal of the Qucs texts from the 46 files. It
   needs only step 1 and may be done earlier.
5. Completed index (US3), checks of damaged copies (US4), manual, README, identity review,
   version.

Each topic in step 3 is complete and committable by itself: its files, rows, pins and
checkpoints.

### Porting steps, per circuit

1. Convert; the converter confirms that the drawing's nodes match the original's.
2. Choose analyses and timed actions ([R5](research.md)); record checkpoints from prometheuscs
   ([R7](research.md)).
3. Write title, description and `.control` section; correct the layout from the rendered picture.
4. Add the index row and the source pin; run the checks.

### Risks

| Risk | Response |
|------|----------|
| Hand finishing about 200 drawings is the bulk of the work | the converter writes title, labels and a default script; commit per topic, so work can stop at any topic with the index naming what is pending as not yet ported |
| A RigelSpice drawing rejects something the netlist run accepted (an expression, a model value) | the first slice exercises every substitution; otherwise change the substitution or list the circuit |
| A layout stays crowded or diagonal | redraw by hand; the layout test and rendered review decide |
| The simulation checks become slow | run examples in parallel within the memory limit |
| An example shows nothing without the original's live interaction | timed action or sweep (R5); otherwise `No simulation:` |

Stopping early would not meet FR-002; it needs a change of the specification.

## Project Structure

### Documentation (this feature)

```text
specs/014-prometheuscs-examples/
├── spec.md
├── plan.md
├── research.md
├── candidates.md
├── data-model.md
├── quickstart.md
├── contracts/examples.md
└── tasks.md             # created by /speckit-tasks
```

### Source Code (repository root)

```text
examples/                                   # new topic folders and files; edited texts; index
crates/rigelspice-core/tests/common/example_rules.rs    # E4, E5, I2, I3
crates/rigelspice-core/tests/examples.rs                # tests of the changed rules
crates/rigelspice-core/tests/examples_sim.rs            # optional per-checkpoint tolerance
crates/rigelspice-core/tests/data/examples/checkpoints.json
crates/rigelspice-core/tests/data/examples/sources.json # new
tests/examples_layout.rs                    # only if the larger set needs it
tests/manual_screenshots.rs, tests/manual.rs
docs/manual/example-circuits.md, README.md
Cargo.toml, Cargo.lock                      # version
target/prometheus-port/                     # probe and converter, not committed
```

**Structure Decision**: the existing workspace. Examples are data; only tests and documents change.

## Complexity Tracking

No violations.
