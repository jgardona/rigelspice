# Quickstart: validating the meters

Prerequisite: ngspice installed. Run `cargo run`.

1. Draw 10 V DC source, two 1 k resistors in series, ground. Put `AM1` in series and `VM1`
   across the lower resistor. Run `.op`. Expect **5 V** and **5 mA** in bold.
2. Swap the voltmeter's wires: **-5 V**.
3. Edit a resistor value: both boxes empty until the next run.
4. Replace the source with a 1 kHz sine and run `.tran`. Boxes empty; no meter trace shown.
5. Click `VM1`: wires glow, `v(vm1)` checked, trace in front. Click `AM1`: `v(vm1)` stays checked
   without glow. Click `AM1` again: `i(am1)` unchecked. Drag a meter: no check changes.
6. Point at `v(vm1)` in the legend: `VM1`'s wires glow.
7. Run again: checks kept. Save, reopen, save: file identical, meters present.
8. Check the tool bar: no Probe button; `P` does nothing. Repeat 5 in the light theme.

Automated gates (constitution):

```sh
cargo fmt --all --check
cargo clippy --all-targets --all-features -- -D warnings
cargo test --all-features
cargo test --release --workspace --all-features -- --include-ignored
```

The test runs are heavy: limit parallel jobs (for example `-j 4`) to avoid running out of memory.
