# Implementation Plan: Ammeters in the Ported Examples

**Branch**: `022-example-ammeters` (work is on `enhancement/examples`) | **Date**: 2026-12-04 | **Spec**: [spec.md](spec.md)

## Summary

Turn the 0 V ammeter sources of 17 examples into the Ammeter of feature 018 by editing the example
files. An ammeter writes the same netlist line as the source it replaces, so the circuits and the
results do not change. Tests and expected values follow the new names.

## Technical Context

**Language/Version**: Rust, edition 2024
**Primary Dependencies**: none new
**Storage**: example `.cir` files
**Testing**: `cargo test`; the `ngspice-tests` feature for the simulations
**Target Platform**: Linux desktop (as today)
**Project Type**: desktop application with a core library
**Performance Goals / Constraints**: unchanged
**Scale/Scope**: 17 examples, 20 sources

## Constitution Check

| Principle | Status |
|-----------|--------|
| I English, II Rust, III Idiomatic, IV SOLID, VI Modular | Pass: only tests are new code |
| V Tests | Pass: structure and signal-name tests, updated checkpoints |
| VII Version | 0.5.3 → 0.5.4 (no incompatible change), with `Cargo.lock` |
| VIII Manual | One sentence in `docs/manual/example-circuits.md`; no illustration shows a changed example |
| IX Identity | Reviewed: icon and thumbnail stay accurate, no change |
| X Responsive UI | No interface element added or changed |

Gates pass before research and after design. No deviations.

## Project Structure

```text
specs/022-example-ammeters/   spec, plan, research, data-model, contracts/, quickstart
examples/**/*.cir             17 files
examples/README.md            differences column
crates/rigelspice-core/tests/examples.rs, examples_sim.rs, data/examples/checkpoints.json
docs/manual/example-circuits.md
Cargo.toml, Cargo.lock        version
```

**Structure Decision**: no change to the source layout.

## Amendment: meter element names (FR-009)

The name allocator treated every word of a text block as taken, so a script naming `i(vam1)` made
the ammeter `VAM1_2`. `netlist/names.rs` gains `allocate_element`, used for the element lines of
meters: it ignores mentions and still avoids the first word of any text-block line. Regression
tests are in `netlist/writer.rs`. The output node of a voltmeter is unchanged, so a script that
names it (`v(vm1)`) still makes the node `VM1_2`; no example does this.
