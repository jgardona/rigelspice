# Quickstart: Signal List of Labeled Signals

How to check that the feature works. Expected behavior is in
[contracts/listed-signals.md](contracts/listed-signals.md).

## Prerequisites

- Rust stable and ngspice on `PATH` (verified with ngspice-47).
- A graphics adapter for the render tests.

## Automated checks

Run from the repository root. On a machine with 16 GB, cap memory and jobs, for example:

```sh
alias capped='systemd-run --user --scope --quiet -p MemoryMax=4G -p MemorySwapMax=512M \
    -p OOMPolicy=continue env CARGO_BUILD_JOBS=2 RUST_TEST_THREADS=4 nice -n 10'
capped cargo fmt --all --check
capped cargo clippy --all-targets --all-features -- -D warnings
capped cargo test --all-features
capped cargo test --release --workspace --all-features -- --include-ignored
```

Screenshots:

```sh
RIGELSPICE_UPDATE_ASSETS=1 cargo test --features render-tests --test manual_screenshots
```

All pass; review every changed picture.

## Manual validation

Draw the divider of the specification: `V1` (DC 1), `R1` to `R4` (1k) in series to ground, labels
`Vin`, `Vin1` and `Vin2` on the first three nodes, none between `R3` and `R4`. Add this text block:

```spice
.tran 1u 10m
.control
    run
    let first_drop = v(vin) - v(vin1)
.endc
```

| # | Action | Expected |
|---|--------|----------|
| 1 | Run, open **Signals** | `v(vin)`, `v(vin1)`, `v(vin2)`, `i(v1)`, `first_drop`; the button counts 5 signals (SC-001) |
| 2 | Look at the plot after the first run | `v(vin)` is displayed |
| 3 | Open **Math…** | five insert buttons; no `n001` anywhere in the dialog |
| 4 | Add `v(vin) - v(n001)`, also as `"V(N001)"` alone | refused: the node needs a label |
| 5 | Add `v(vin2) * i(v1)` | accepted and displayed |
| 6 | Label the node between `R3` and `R4` `low`, run | `v(low)` is listed |
| 7 | Add the math signal `d = v(low) * 2`, remove the label, run | `v(low)` gone; `d (unavailable)` |
| 8 | Restore the label, run | `d` available again |
| 9 | Replace the text block with `.op`, run | the table shows the labeled nodes and `i(v1)`, not `v(n001)` |
| 10 | **Simulation → Show Netlist** | the unlabeled node still has its generated name |
| 11 | In the folder of the saved circuit, create `inner.inc` (below), add `.include inner.inc` to the text block, restore `.tran`, run | `v(xinc.m)` is not listed |

`inner.inc`:

```spice
.subckt pair a b
R1 a m 1k
R2 m b 1k
.ends
Xinc vin 0 pair
```

Open `examples/general-electronics/active-filters/active-bandpass.cir` and run it: neither
generated names nor `v(xop1.int)` nor `i(e.xop1.e1)` are listed.
