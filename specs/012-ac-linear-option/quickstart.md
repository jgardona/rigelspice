# Quickstart: Validating the AC Views

Expected behavior: [UI contract](contracts/ac-views.md) and [data model](data-model.md).

## Prerequisites

- ngspice on `PATH` for the manual run and the screenshot scenes; a graphics adapter for the
  screenshot scenes.
- On the development machine, run heavy cargo commands in a memory-capped scope:

```sh
alias capped='systemd-run --user --scope --quiet -p MemoryMax=4G -p MemorySwapMax=512M \
    -p OOMPolicy=continue env CARGO_BUILD_JOBS=2 RUST_TEST_THREADS=4 nice -n 10'
```

## Manual run

1. `capped cargo run --release`
2. Draw or open a low-pass filter: an AC source of magnitude 1 into 1 kΩ, 100 nF to ground, output
   labeled `out`, with the text `.ac dec 100 10 1meg`. Simulate.
3. The header holds one list showing **dB** (US2, scenario 1).
4. Place X1 and set it near 1.592 kHz. Choose **Linear**.

| Check | Expected |
|-------|----------|
| legend, left axis | `v(out) mag`, V |
| value at X1 (1.592 kHz) | 707 mV (about 1/√2) |
| value at 10 Hz | 1 V within 0.1 % |
| X1 and the frequency range | unchanged |

5. Choose **Linear + Phase**: the phase is on the right axis and reads −45° at X1.
6. Zoom a Y axis, then choose **dB**: the traces fill the plot again, the frequency range stays.
7. Add the math signal `v(out)/v(in)` (label the input `in`), show it, choose **Linear**: it reads as
   a ratio without a unit.
8. Tick **Measure v(out) mag**, simulate again: the measurement is still there.
9. **Export → Data (whole result)…** in **Linear**: the headings are `frequency (Hz)` and
   `v(out) magnitude (V)`.
10. Open the list and press `Escape`: it closes and the view is unchanged.
11. Run a transient analysis: no AC view list.

## Automated checks

```sh
capped cargo test --all-features plot
capped cargo test --release --test plot_perf -- --include-ignored
capped env RIGELSPICE_UPDATE_ASSETS=1 cargo test --features render-tests --test manual_screenshots
```

Look at every changed picture in `git diff`.

## Quality gates (before every commit)

```sh
cargo fmt --all --check
capped cargo clippy --all-targets --all-features -- -D warnings
capped cargo test --all-features
capped cargo test --release --workspace --all-features -- --include-ignored
```

Then the version increment ([research R8](research.md)).
