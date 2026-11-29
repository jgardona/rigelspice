# Quickstart: Validating the Examples

## Prerequisites

- Rust stable 1.95 or later
- ngspice on `PATH` (checkpoints were recorded with ngspice-47)
- A graphics adapter, for the rendered review only

Qucs-S is not needed.

## Automated checks

```sh
# Files and index (rules E1–E10, I1–I5; no ngspice)
cargo test -p rigelspice-core --test examples

# Simulation and expected results (E12–E15)
cargo test -p rigelspice-core --features ngspice-tests --test examples_sim

# Layout (E11)
cargo test --test examples_layout

# All quality gates
cargo fmt --all --check
cargo clippy --all-targets --all-features -- -D warnings
cargo test --all-features
```

Expected: all pass; a failure names the example file and the broken rule.

## Rendered review

```sh
RIGELSPICE_RENDER_EXAMPLES=1 cargo test --features render-tests --test examples_layout
```

Expected: two pictures per example in `target/example-renders/`: the drawing, and the application
after running it with ngspice (`-run`). Each drawing is connected and readable, with title,
description and source, arranged like the original (FR-004, FR-005). Value and designator texts are
not covered by the automatic overlap check, so look for them here.

## Manual scenarios

1. **Open and run** (US1, SC-001): `cargo run --release`, **File → Open**, choose
   `examples/general-electronics/schmitt-trigger.cir`, **Simulation → Run**. No warning or dialog about the
   circuit appears; the signals named in the description show the described switching.
2. **Sweep**: open the transistor output curves in `examples/devices/`, run, and display the
   `ic_…` signals. All steps appear in one plot.
3. **Standalone** (E13): `ngspice -b examples/general-electronics/schmitt-trigger.cir` exits 0.
4. **Find an example** (US2, SC-005): from `examples/README.md`, find a rectifier or an oscillator
   in under a minute; look up a source that was not ported and read the reason.
5. **Damage detection** (US3): delete one wire line (`*@rigel {"w":…}`) from one example, run the
   checks, see that file reported, and restore it with `git restore`.
6. **Nothing written**: after running several examples, `git status examples/` is clean.
