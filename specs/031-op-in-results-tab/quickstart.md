# Quickstart: Operating Point Inside the Results Tab

Prerequisites: `cargo build` (capped: `cargo build -j2`).

## Manual check

1. `cargo run`, open an example with `.op` and `.tran` (for instance a rectifier from `examples/`).
2. The bottom strip shows Simulation, Results, Compiler.
3. Press Simulate: Results is selected; list at the left, operating-point table at the right.
4. Click a table row: the net glows on the drawing. Click "Transient Analysis": the plot shows and the table stays.
5. Drag the divider: both areas resize. Shrink the panel: each area scrolls.
6. Remove `.op`, run again: the right area shows the no-operating-point message, no old values.
7. Retract the panel, run with `.op`: it stays retracted; status says "Operating point ready".

## Automated

```sh
RUST_TEST_THREADS=2 cargo test -j2 --test op_table --test results_list --test bottom_panel
RUST_TEST_THREADS=2 cargo test -j2 --test op_table_performance --test bottom_panel_performance
cargo fmt --check && cargo clippy -j2 -- -D warnings
```
