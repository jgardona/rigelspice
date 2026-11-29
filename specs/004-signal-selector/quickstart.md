# Quickstart: Validating the Signal Selector

Controls are described in [contracts/ui.md](contracts/ui.md), colors in
[contracts/trace-colors.md](contracts/trace-colors.md).

## Prerequisites

Rust stable 1.95 or later, ngspice on `PATH`, and a graphics adapter for the render tests.

## Quality gates

```sh
cargo fmt --all --check
cargo clippy --all-targets --all-features -- -D warnings
cargo test --all-features
cargo test --release --test plot_perf -- --include-ignored
cargo run --release
```

## Test circuits

- **Small**: any circuit with about seven signals, such as a boost converter.
- **Large**: a resistor ladder with 200 nodes, opened with **File → Open**:

```sh
{ echo "ladder"; echo "V1 n0 0 SIN(0 1 1k)"
  for i in $(seq 1 200); do echo "R$i n$((i-1)) n$i 100"; echo "C$i n$i 0 10n"; done
  echo ".tran 10u 2m"; echo ".end"; } > ladder.cir
```

## Manual scenarios

| # | Steps | Expected | Spec |
|---|-------|----------|------|
| 1 | Run the small circuit, then the large one | one **Signals** button; same header height | SC-001 |
| 2 | Open **Signals**, check three signals | traces appear at once; list stays open; three different colors | US1 |
| 3 | Type `n15` | only names containing it; checked signals stay displayed | US2 |
| 4 | Clear the filter | order `n2` before `n10`; groups Voltages, Currents | US3 |
| 5 | **Only** on one entry, then **Hide all** | one trace, then none; button reads `0/…` | US3 |
| 6 | Show 10 signals, hide two, show two others | no color twice; the eight kept ones did not change | SC-006 |
| 7 | Show an eleventh | it reuses one color | edge case |
| 8 | Run again with signals displayed | same signals, same colors | FR-018 |
| 9 | With the list open and a component selected, press `Delete`, then `Escape` | nothing is deleted; the list closes; the tool and selection are unchanged | research R3 |
| 10 | Using only the keyboard, open the list, move far down, toggle, close | the focused row stays visible | FR-016 |
| 11 | Dock the pane at the bottom and at a side, open the list | it stays inside the window | FR-005 |
| 12 | Switch the system to the light theme | traces and squares use the light palette and are readable | FR-017 |
| 13 | Open **Spectrum**, then export an image | same colors as the waveform view | FR-019 |
