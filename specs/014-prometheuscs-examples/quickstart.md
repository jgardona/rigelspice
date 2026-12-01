# Quickstart: Validate the prometheuscs Examples

Rules referred to here are in the [contract](contracts/examples.md).

## Prerequisites

- A Rust toolchain as in `Cargo.toml`, and `ngspice` on the `PATH` for the simulation checks.
- prometheuscs is **not** needed.
- On a 16 GB machine, run the Cargo commands with limited jobs and memory.

## 1. File and index rules

```bash
cargo test -p rigelspice-core --test examples
```

Expected: success. It covers E1–E11 as listed in the contract and I1–I5.

## 2. Every example simulates and matches

```bash
cargo test -p rigelspice-core --features ngspice-tests --test examples_sim
```

Expected: success; no example takes more than 30 s.

## 3. Layout

```bash
cargo test --all-features --test examples_layout
```

Expected: success. Review the rendered pictures of the new examples.

## 4. No mentions left

```bash
grep -rliE "qucs|circuitjs|prometheuscs" examples --include=*.cir
```

Expected: no output.

## 5. The application source is unchanged (SC-008)

```bash
git diff --stat master -- src crates/rigelspice-core/src
```

Expected: no output.

## 6. By hand

1. `cargo run`, **File → Open**, `examples/basics/`, open one circuit, **Simulation → Run**: the
   drawing is readable and the named signals show what the description says.
2. Open an example with a timed switch and check that the action happens at the stated time.
3. Open `examples/rf/miscellaneous/rcl-resonance.cir`: no text mentions Qucs.
4. Read `examples/README.md`: credits for both origins, and `circuits/neon-relaxosc.txt` under
   *Not ported*.

## 7. Quality gates

The five commands of the constitution, then the version increment.
