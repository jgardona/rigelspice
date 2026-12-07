# Data Model: Polarized Capacitor Symbol

## Capacitor kind

| Item | Plain | Polarized |
|------|-------|-----------|
| `ComponentKind` | `Capacitor` | `PolarizedCapacitor` (new) |
| `ComponentParams` | `Capacitor(CapacitorParams)` | `PolarizedCapacitor(CapacitorParams)` (new) |
| Designator letter | `C` | `C` |
| Display name | Capacitor | Polarized Capacitor |
| Fields | `c` (capacitance), `ic` (optional) | same, same validation |
| Pins | 2, horizontal (`TWO_H`); pin 1 left | same; pin 1 is the positive pin, `+` shown beside it |
| Panel | Passives, index 1 | Passives, index 2 (the others shift by one) |
| `C` key family | first | second |
| File hint `k` | none (as today) | `polcap` |
| Format version | unchanged | 8 |
| Netlist | `Cn a b <c> [ic=<ic>]` | identical line |

## Rules

- `kind_fits("C…", "polcap")` is true; a `polcap` hint on any other letter is dropped with the
  existing warning.
- A hint is read only for `C` lines of a file; an unhinted `C` line is `Capacitor`.
- Rotation, mirror, copy, undo apply as to every part; kind is part of the component and is
  copied with it.

## State transitions

None: a placed capacitor never changes kind (spec Edge Cases). Attaching cycles
`Capacitor → PolarizedCapacitor → Capacitor` while a `C` key press follows another.
