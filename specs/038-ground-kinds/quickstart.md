# Quickstart: Validating Ground Kinds

Needs ngspice for the simulation tests.

## Automated

```sh
cargo fmt --all --check
cargo clippy --all-targets --all-features -- -D warnings
cargo test --all-features
cargo test --release --workspace --all-features -- --include-ignored
```

Cap the parallel jobs of the heavy runs (for example `CARGO_BUILD_JOBS=4`).

The tests must show:

- `G` pressed one to four times gives ground, chassis, digital, ground (`tests/part_keys.rs`)
- each kind survives save and reopen; version 11 only when a new kind is present; a file without
  one is written as before (`file_roundtrip.rs`; [circuit-file.md](contracts/circuit-file.md))
- a divider grounded with each kind gives the same operating point (`ngspice_e2e.rs`)
- `G` cycling over a large circuit stays within 16.7 ms (`ground_kinds_performance.rs`)

## Screenshots

```sh
RIGELSPICE_UPDATE_ASSETS=1 cargo test --features render-tests --test manual_screenshots
```

## By hand

`cargo run`, then: press `G` repeatedly and watch the pointer and status line; place each kind,
rotate and mirror it; check the three panel icons in both themes; see
[ui.md](contracts/ui.md) for the expected texts.
