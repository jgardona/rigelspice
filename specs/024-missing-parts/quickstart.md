# Quickstart: Validation Scenarios

Prerequisites: ngspice on `PATH`; `cargo run --release`. Automated checks:

```sh
cargo test --all-features
cargo test --release --workspace --all-features -- --include-ignored
```

## 1. Transformer (story 1)

1. Press `T`, click on the canvas, press `Esc`. Set the ratio to 2 in the popup.
2. Add a 10 V, 1 kHz AC source on the primary and a 1 kΩ load on the secondary; ground both sides.
3. Press `F5`. The load voltage peaks at 5 V.
4. Open **Simulation → Show Netlist**: it holds the `rigel_xfmr` subcircuit once and an `X` line.
5. Replace the part with mutual inductors (`T` twice), set `l1 = l2 = 10m`, `k = 0.99`. A voltage
   appears on the second inductor; with `k = 0` there is none. Save, close and reopen; nothing changes.

## 2. JFET (story 2)

1. Press `J`; place the part. A drain supply, a swept gate source and `.dc` give a drain current that
   follows `vto` and `beta` (check against `beta*(vgs-vto)^2` in saturation).
2. Press `J` again while it is attached: a P-channel JFET is attached.
3. In the popup choose a library JFET (if the library has them) and **Show model**.

## 3. Transmission line (story 3)

1. Place a line of 50 Ω and `length = 3` (meters) between a 50 Ω pulse source and a 50 Ω load; run a
   transient. The output edge arrives 10 ns after the input (3 / 299792458 s).
2. Change the load to 100 Ω: a reflection returns to the input.
3. Set the loss to 1 dB: a warning says the line is simulated as lossless.

## 4. Keyboard (story 4)

1. Click the canvas. Press `R`, click twice, press `Esc`: two resistors.
2. Press `Q` twice: a PNP is attached; press `D` four times: the diode kinds in turn and back.
3. Press `Ctrl+R` with a resistor selected: it turns. Press `N`: Node Label tool. `Ctrl+M`: mirror.
4. Type `R` in a text block or a popup field: the letter is typed; nothing is placed.
5. Hover a panel item: its tooltip names its key; the manual's table lists the same keys.

## 5. Old files and examples

Open every example in `examples/`: all open and give the results they gave before
(`cargo test --test examples_layout`). Open `examples/passive-circuits/transformer.cir`.

## Expected tests

- core: kind tables, parameters, validation, netlist lines, import, file round trip, version
  gating, ngspice runs of each part (transformer ratio, mutual coupling, JFET curve, line delay).
- UI: panel list, popups, symbols, key table (pure function and key events), frame times.
