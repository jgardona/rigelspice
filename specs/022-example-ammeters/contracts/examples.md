# Contract: Ammeters in Examples

The file form is that of [018 netlist and file](../../018-meter-probes/contracts/netlist-and-file.md).

| Example | Source → ammeter label |
|---------|------------------------|
| general-electronics/2n3904-follower | VPr1 → AM1, VPr3 → AM2, VPr4 → AM3 |
| general-electronics/dac-output-filter | VNeg → Neg, VPos → Pos |
| devices/bjt-characteristics | VIc → Ic |
| passive-circuits/wheatstone-bridge | V2 → AM1 |
| the other 13 of FR-001 | VPr1 → AM1 |

Rules, tested:

- **A1**: each listed example has exactly these ammeters.
- **A2**: no listed example has a voltage source that is only `DC 0`, except V3 of distortion.
- **A3**: every `i(...)` of a meter named in a drawing text is a shown signal of that circuit.
- **A4**: scripts run without an error message (existing rule E14).
- **A5**: the checkpoint values are unchanged; only their signal names change.
