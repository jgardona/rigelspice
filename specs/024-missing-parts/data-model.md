# Data Model: Missing Parts and Part Shortcuts

## Component kinds (added to `ComponentKind`, now 43)

| Kind | Letter / designator | Terminals (name, in order) | Display name |
|------|--------------------|----------------------------|--------------|
| `Transformer` | `X` (writes `X<name>`) | `p1`, `p2`, `s1`, `s2` | Ideal Transformer |
| `SymmetricTransformer` | `X` | `p1`, `p2`, `sa`, `sb`, `sc`, `sd` (two secondary halves) | Symmetric Transformer |
| `MutualInductors` | `K` | `a1`, `a2`, `b1`, `b2` | Mutual Inductors |
| `MutualInductors3` | `K` | `a1`, `a2`, `b1`, `b2`, `c1`, `c2` | Three Mutual Inductors |
| `Njfet` | `J` | `d`, `g`, `s` | N-Channel JFET |
| `Pjfet` | `J` | `d`, `g`, `s` | P-Channel JFET |
| `TransmissionLine` | `T` | `in`, `out` (reference is node 0) | Transmission Line |
| `TransmissionLine4` | `T` | `in`, `inr`, `out`, `outr` | 4-Terminal Transmission Line |

Terminal offsets are on the grid and follow the order of the Qucs-S ports (research R9). Pin names
are the ones the pin-name feature shows.

## Parameters (added to `ComponentParams`)

| Variant | Fields (key, label, default, required) |
|---------|----------------------------------------|
| `Transformer(TransformerParams)` | `ratio`, "Turns ratio", `1`, yes |
| `SymmetricTransformer(SymTransformerParams)` | `ratio1`, `ratio2`, `1`, `1`, yes |
| `MutualInductors(MutualParams)` | `l1`, `l2` = `1m`; `k` = `0.9` (all required) |
| `MutualInductors3(Mutual3Params)` | `l1`, `l2`, `l3` = `1m`; `k12`, `k13`, `k23` = `0.9` |
| `Njfet` / `Pjfet(DeviceModel<JfetParams>)` | built-in, external or library (below) |
| `TransmissionLine(LineParams)` | `z` = `50`, `length` = `1`, `alpha` = `0`, `temp` = `26.85` |
| `TransmissionLine4(LineParams)` | the same set |

`JfetParams` (built-in model; keys are ngspice's): `vto` -2, `beta` 100µ, `lambda` 0, `rd` 0,
`rs` 0, `is` 10f, `cgs` 0, `cgd` 0, `pb` 1, `fc` 0.5; instance field `area` = `1`. `vto` is -2 for both polarities: ngspice and the Qucs-S library give the threshold of a p-channel JFET
a negative value too (checked with ngspice 47). Defaults follow `jfet.cpp`.

The default length is 1 m, not the 1 mm of Qucs-S: a 1 mm line has a delay of 3 ps, which forces ngspice to take picosecond steps (found by the every-kind test of feature 024).

All values are `Value`s, so SPICE suffixes, `.param` names and `{…}` expressions work as for other
parts (FR-009). Validation, in `check.rs` and the popup:

- `ratio`, `ratio1`, `ratio2`, `l1`…`l3`, `z`, `length` must be greater than zero.
- `k`, `k12`, `k13`, `k23` must be from 0 to 1 inclusive.
- `alpha` not equal to zero yields a warning: "the simulator treats the line as lossless".
- A value that is a name or an expression is checked only for being non-empty.

## Kind families for the keys

| Key | Family, in cycling order |
|-----|--------------------------|
| `R` | Resistor |
| `C` | Capacitor |
| `L` | Inductor |
| `G` | Ground |
| `D` | Diode, Zener, Schottky, LED |
| `Q` | NPN, PNP |
| `M` | N-MOS, P-MOS |
| `J` | N-JFET, P-JFET |
| `T` | Transformer, Symmetric transformer, Mutual inductors, Three mutual inductors |
| `E` | VCVS, VCCS, CCCS, CCVS |
| `S` | Voltage-controlled switch, current-controlled switch |
| `O` | Op-amp |
| `P` | Voltmeter, ammeter |
| `X` | SPICE library device, SPICE netlist file, SPICE generic device, XSPICE generic device |
| `B` | Behavioral voltage source, behavioral current source |
| `V` | DC, AC, Pulse, PWL voltage source |
| `I` | DC, AC, Pulse, PWL current source |

State: `attached = Option<ComponentKind>` (the part on the pointer). A key press computes
`next(key, attached)`: the first member when `attached` is not a member, otherwise the member after
it, wrapping. A family with one member keeps it. Pressing a key does not change the document; only
the click that places a part does (undo unaffected by cycling).

## Netlist output per part

See [contracts/netlist-lines.md](contracts/netlist-lines.md).

## File annotations

See [contracts/circuit-file.md](contracts/circuit-file.md).

## Library

`PartSymbol` gains `Njf` and `Pjf` with pins `d`, `g`, `s` and the device form `J…` or the
subcircuit form `X…`, as the other symbols have. The generated JSON for the Qucs-S `JFETs` library
is added if it converts cleanly (research R4).
