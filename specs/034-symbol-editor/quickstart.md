# Quickstart: validate the Symbol Editor

Run cargo memory-capped on this machine:

```sh
CAP='systemd-run --user --scope --quiet -p MemoryMax=4G -p MemorySwapMax=512M -p OOMPolicy=continue env CARGO_BUILD_JOBS=2 RUST_TEST_THREADS=4 nice -n 10'
```

## 1. Gates

```sh
cargo fmt --all --check
$CAP cargo clippy --all-targets --all-features -- -D warnings
$CAP cargo test --all-features
$CAP cargo test --release --workspace --all-features -- --include-ignored
```

All pass.

## 2. Converted symbols

The collection was converted once, outside the repository.

- The conversion report accounts for 1228 files, at least 98% converted (SC-003).
- Open these in the Symbol Editor: an LM317 regulator (pins `IN` left, `ADJ` below, `OUT` right),
  an AND gate (arc bulges right), a diode (filling), a MOSFET (arrow filled), a transformer (coil
  bump side), a symbol with much text (alignment).

## 3. From file

1. `$CAP cargo run --release`, open a circuit with `LM317-1` on a SPICE Library Device and note the
   result.
2. Gallery… → **From file…** → the converted `LM317-1.rsym` → **OK**, rewire, run. Same result.
3. Save, move the `.rsym` file away, reopen: the circuit looks the same.

## 4. Editor

Draw a three-pin box with named pins, save, restart, open: identical. Switch tabs while the
schematic has a selection and undo steps: both are kept.
