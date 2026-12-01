# Quickstart: validating the probe tool

Prerequisites: ngspice on `PATH`, a desktop session for the application, and the repository
built with `cargo build --release`. Limit parallelism when running the whole suite
(`CARGO_BUILD_JOBS=4`), because each test file links the GUI stack.

## Automated

```sh
cargo fmt --all --check
cargo clippy --all-targets --all-features -- -D warnings
cargo test -p rigelspice-core signal::probe          # core unit tests
cargo test -p rigelspice-core --test probe_ngspice --all-features   # against real ngspice
cargo test --test probe_tool                         # UI scenarios of the six user stories
cargo test --release --test probe_perf -- --include-ignored        # Principle X
```

## By hand

Use `examples/basics` and open a resistor divider with one labeled output and one unlabeled net.

1. Press `F5`. Press `P`. Click the unlabeled net. **Expect**: its voltage appears at once, a
   marker with its color is on the net, **Probed** lists it, and no simulation started.
2. Click the same net again. **Expect**: the probe and its trace are gone.
3. Click the body of the voltage source. **Expect**: `i(v1)` appears and the marker's arrow shows
   the direction of the current. Click a resistor body. **Expect**: the message that says to add
   `.save @r1[i]`; add it in a text block, run again, and click again: the current appears.
4. Choose **Differential**. Click one end of a resistor. **Expect**: a `+` marker and the hint.
   Press `Esc`. **Expect**: the marker is gone. Click both ends again. **Expect**: one trace equal
   to the voltage across the resistor, and the markers `+` and `−` joined by a line.
5. In **Single**, `Shift`+click a net, then another. **Expect**: the same, and the tool is back
   in Single.
6. Add a wire that creates a new net, then click with the tool. **Expect**: "The circuit changed
   since the simulation". Move a part instead. **Expect**: probing still works.
7. Select a probed trace. **Expect**: its net is highlighted. Select a marker. **Expect**: its
   trace is emphasized. Hide a probed trace in the list. **Expect**: its marker turns grey.
8. Save the circuit, compare it with a copy saved before probing (`cmp`). **Expect**: identical.
   Close and open it. **Expect**: no probes.
9. Run again after adding a label to a probed net. **Expect**: one trace, now named after the
   label, still listed under **Probed**.
10. Switch the theme between dark and light. **Expect**: every marker remains readable.
