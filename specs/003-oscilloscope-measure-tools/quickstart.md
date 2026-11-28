# Quickstart: Validating the Oscilloscope and Measurement Tools

## Prerequisites

Stable Rust (1.95 or later), ngspice on `PATH` (47 on the development machine), and a graphics
adapter (hardware or software) for the render tests.

## Quality gates

From the repository root:

```bash
cargo fmt --all --check
cargo clippy --all-targets --all-features -- -D warnings
cargo test --all-features
cargo test --release -p rigelspice-core --test performance -- --include-ignored
cargo test --release --test plot_perf -- --include-ignored
```

The render tests alone: `cargo test --features render-tests --test plot_render`.

## Manual validation

Run `cargo run --release`. Expected values and tolerances:
[contracts/measurements.md](contracts/measurements.md).

| # | Circuit and analysis | Do | Expect |
|---|----------------------|----|--------|
| 1 | Half-wave rectifier of the report: `SIN(0 1 1k)`, diode, 1 k, `.tran 1u 10m` | Look at the steep edges at 100 % and 200 % screen scale | Even brightness, no dashes (SC-001) |
| 2 | Same | Zoom into one edge | Sample markers appear; they vanish when zoomed out |
| 3 | Same | Plot voltage and current; place Y1, Y2; hide the voltage | Volts and amperes on their axes; then the Y cursors disappear |
| 4 | Sine source, 1 V, 1 kHz, resistor, `.tran 1u 10m` | Measure the node | Peak-to-peak 2 V, RMS 707 mV, 1 kHz |
| 5 | Pulse source with 25 % duty cycle | Measure | Duty cycle 25 % |
| 6 | RC step, 1 k and 100 n, `ic=0`, `uic` | Measure rise time | about 220 µs |
| 7 | Case 4 | Attach X1 and X2, jump to successive peaks | ΔX = 1 ms |
| 8 | Series RLC step | Measure | Overshoot and settling time match the formulas |
| 9 | RC low-pass, 1 k and 100 n, `.ac dec 100 10 1meg` | Measure `v(out)` | Upper cutoff 1.59 kHz, no lower cutoff |
| 10 | Case 3 | Stacked plots; zoom each axis alone | Shared X; only the dragged axis changes |
| 11 | Case 1 | Add `v(n001) - v(rectified)` | Diode voltage in volts; survives a new run |
| 12 | Two series sine sources, 1 V at 1 kHz and 0.1 V at 5 kHz | Spectrum | Peaks at 0 dB and −20 dB |
| 13 | Any | Export data and image; export to a read-only folder | Files match the screen; an error names the file |
| 14 | `.dc` sweep from 5 V down to 0 V | Zoom into the middle | The trace stays complete |
| 15 | `.tran 1u 1` (1 000 000 samples) | Pan, zoom, drag cursors with measurements shown | Reacts within 100 ms (SC-006) |
