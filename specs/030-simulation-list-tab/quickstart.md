# Quickstart: Validating the Simulation List

Prerequisites: a circuit with a `.tran` and a `.op` directive (the `divisor.cir` example); ngspice available.

## Manual

1. Run the circuit (`F5`). The bottom panel opens on **Operating Point**.
2. Open **Results**. A table with **Name** and **Kind** lists "Operating Point" and "Transient Analysis"; the one shown is filled.
3. Click **Transient Analysis**: the plot pane shows the plot (made visible if it was hidden); there is no drop-down in its header.
4. Click **Operating Point**: the **Operating Point** tab is shown and the plot pane disappears; the schematic uses the space.
5. Open **Results** and click **Transient Analysis** again: the pane returns at the size you gave it, with its view reset.
6. Run again: the list is rebuilt and keeps the choice.
7. Open **Simulation**: only Simulate, Stop, status and the log, with all the room.
8. Narrow the window: the retract arrow stays in view.

## Automated (capped)

```sh
RUST_TEST_THREADS=2 cargo test -j2 --test results_list --test bottom_panel --test op_table
RUST_TEST_THREADS=2 cargo test -j2 --release --test bottom_panel_performance -- --include-ignored
cargo fmt --all --check && cargo clippy -p rigelspice --all-targets --all-features -- -D warnings
```

Expected: all pass; the performance test keeps the 95th percentile frame <= 16.7 ms with a long list.

Details: [contracts/ui.md](contracts/ui.md), [data-model.md](data-model.md).
