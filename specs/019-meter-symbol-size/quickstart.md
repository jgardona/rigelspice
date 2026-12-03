# Quickstart: Validate Meter Symbol Size

Run from the repository root.

```sh
cargo test --all-features
cargo test --release --test meter_performance -- --include-ignored
RIGELSPICE_UPDATE_ASSETS=1 cargo test --features render-tests --test manual_screenshots
cargo run
```

Limit parallel jobs (for example `-j 4`) to avoid exhausting memory.

In the application:

1. Place a DC voltage source, a Voltmeter and an Ammeter: the three circles match.
2. Rotate and mirror each meter: nothing overlaps ([contract](contracts/ui.md), item 3).
3. Run an op analysis: the values are as large as before.
4. Open a circuit with meters saved earlier: the wires still meet the pins.
5. Compare the meter and source buttons in the component panel.
