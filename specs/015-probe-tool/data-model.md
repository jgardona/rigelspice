# Data Model: Probe Tool

Nothing here is saved to a file or to the settings.

## ProbeSet

The probes of one open circuit, in the order they were added. Lives in `App`, beside `Document`.

| Field | Meaning |
|-------|---------|
| `probes` | `Vec<Probe>`, no two with the same target (FR-004) |
| `pending` | `Option<PendingDifferential>`, a first click waiting for a second |
| `revision` | `u64`, raised on every change; the plot's effective-plot cache keys on it |

Operations: `toggle_voltage`, `toggle_current`, `start_differential`, `finish_differential`,
`cancel_pending`, `remove`, `refresh` (re-resolve names after a run or an edit, drop probes whose
anchor is gone), `clear` (on open, new and close).

## Probe

| Field | Meaning |
|-------|---------|
| `kind` | `ProbeKind` |
| `signal` | the signal name as the plot knows it, for example `v(n001)`, `i(v1)` or `v(n001) - v(out)` |
| `anchors` | where it sits on the drawing, to draw the marker and to find it again |

### ProbeKind

| Variant | Anchors | Signal |
|---------|---------|--------|
| `Voltage` | one grid point on the net | `v(<net name>)` |
| `Current` | the component id and the click point on its body | the current vector of the element |
| `Differential` | two grid points, plus first and minus second | `v(A) - v(B)`, a math signal |

## PendingDifferential

The first click of a differential probe: the net's anchor point and name. Cleared by `Esc`, a mode
or tool change, or the second click. Kept across a new simulation (spec edge case).

## ProbeError

Each variant's `Display` text is the message of the [contract](contracts/probe-ui.md).

| Variant | Cause |
|---------|-------|
| `NoResult` | no simulation has run |
| `CircuitChanged` | the generated netlist differs from the simulated one |
| `NotInResult` | the net's voltage is not in the result |
| `CurrentNotInResult` | the element's current is not in the result; carries a hint to `.save` it |
| `Ground` | the click is on ground |
| `SameNet` | both clicks of a differential probe are on one net |
| `NothingThere` | the click is on no net, pin or element |

## Withheld vectors (change to `HiddenSignals`)

`HiddenSignals` gains, per plot index, the vectors that `remove_from` took out, keyed by
normalized name. It also gains `reveal(name)` which stops refusing that name in math expressions.
It loses `Eq` and keeps `PartialEq`.

## SignalGroup (change)

A new variant `Probed`, listed first so that the probes the designer just made are at the top.
A signal in a probe is listed under `Probed` and nowhere else while the probe exists.

## State transitions

```text
Single mode --click net--> probe added            (click it again: removed)
Single mode --Shift+click net--> Pending(A) --click other net--> probe added, back to Single
Differential mode --click net--> Pending(A) --click other net--> probe added, stays Differential
Pending(A) --Esc | mode change | tool change--> nothing pending
Pending(A) --click the same net--> message SameNet, still Pending(A)
```
