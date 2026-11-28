# Quickstart: Validating Icon Panel and New Components

Prerequisites and build are as in
[001 quickstart.md](../001-ngspice-circuit-editor/quickstart.md); ngspice 47 on `PATH`.

## Automated gates

From the repository root:

```sh
cargo fmt --all --check
cargo clippy --all-targets --all-features -- -D warnings
cargo test --all-features
cargo test --release -p rigelspice-core --test performance -- --include-ignored
cargo test            # also passes without ngspice
```

Expected: all pass.

| Criterion | Automated check |
|-----------|-----------------|
| SC-001 | UI test at 1280 × 720: all 33 buttons lie inside the panel |
| SC-003 | per-kind equivalence runs |
| SC-004 | forward voltage and Zener runs |
| SC-006 | round trip of a schematic with every kind and variant |
| SC-007 | import fixtures compared with ngspice |
| SC-008 | performance test with 200 mixed components |
| SC-009 | each value field run with a parameter name and with the number |

SC-002 and SC-005 are the manual scenarios M1 and M2.

## Manual scenarios

Run with `cargo run --release`.

### M1. Panel (SC-002, User Story 1)

1. Without hovering, name each icon; then hover to confirm. Target: at least 30 of 33 correct.
   Check these closely: the four current sources, Zener against Schottky, N against P channel, and
   the four controlled sources.
2. Repeat the visual check in the other theme, including hovered and selected states.
3. Click and drag a few items; press W, L and Esc and watch the highlight.
4. Shrink the window to its minimum; scroll to the last item.

### M2. Four circuits without typing element lines (SC-005)

Each in under 5 minutes; text blocks hold only analysis lines.

| Circuit | Parts | Analysis | Expected |
|---------|-------|----------|----------|
| Half-wave rectifier | AC source, diode, resistor | `.tran 10u 5m` | only positive half waves, about 0.7 V lower |
| Common-emitter amplifier | DC source, NPN, resistors, capacitor, AC source | `.ac dec 20 10 1meg` | gain above 0 dB in mid band, inverted phase |
| CMOS inverter | DC source, NMOS, PMOS, pulse source | `.tran 10u 3m` | output is the inverse of the input |
| Inverting amplifier | op-amp, 1k, 10k, DC `0.1` | `.op` | output −1.000 V within 0.1 % |

### M3. Controlled and behavioral sources (User Story 4)

1. Wire a CCCS control branch in series with a 1 mA path, gain 2, load 1 kΩ: output magnitude 2 V,
   and `i(v_f1)` can be selected in the plot.
2. Put both control pins on one node and run: the shorted-control warning appears.
3. Label two nodes `a` and `b` at 2 V and 4 V; expression `v(a)*v(b)` gives 8 V.
4. Rename label `a` and run: the missing-node warning names the source and `a`.

### M4. Files (User Story 5)

1. Save the circuits of M2, reopen, compare, and run each file with `ngspice -b <file>`.
2. Open a version 1 file saved by the previous build: unchanged.
3. Open each new fixture in `crates/rigelspice-core/tests/data/import/` and read the import report.

### M5. Popup (User Stories 2 and 3)

1. MOSFET: expose the bulk, wire it, turn it off again, then undo.
2. Diode: choose External with a name defined in a text block; Show Netlist has no generated model.
3. PWL: try times that do not increase; OK stays disabled and the reason is shown.

### M6. Parameter names (FR-025)

1. Add `.param rload=2k` and `.op` to a text block, set a resistor to `rload`, and run: the result
   matches 2 kΩ, and Show Netlist has `r=rload`.
2. Set a current switch's `Roff` to a parameter name and run: no syntax error.
