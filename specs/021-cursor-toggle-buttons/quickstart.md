# Quickstart: Cursor Toggle Buttons

## Automated

Run every cargo command in a memory-capped scope:

```sh
capped() {
  systemd-run --user --scope --quiet -p MemoryMax=4G -p MemorySwapMax=512M -p OOMPolicy=continue \
    env CARGO_BUILD_JOBS=2 RUST_TEST_THREADS=4 nice -n 10 cargo "$@"
}
capped fmt --all --check
capped clippy --all-targets --all-features -- -D warnings
capped test --all-features
capped test --release --workspace --all-features -- --include-ignored
```

All four must pass.

## By hand

1. `cargo run --release`, open an example with a transient analysis and simulate.
2. Press X1, X2, Y1 and Y2: each cursor appears and its button is toggled.
3. Drag all four, then press X1: only X1 disappears; the others have not moved.
4. Press `1` over the plot: X1 returns and its button is toggled.
5. Press **Clear cursors**: no button is toggled.
6. Switch to **Spectrum**, repeat steps 2 to 5, and check that the views keep separate cursors.
7. Repeat step 2 in the light and dark themes.

Expected behavior: [contracts/ui.md](contracts/ui.md).
