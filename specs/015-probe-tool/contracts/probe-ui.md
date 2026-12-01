# Contract: Probe tool, as the user sees it

## Entry points

| What | Where |
|------|-------|
| Probe tool | the component panel's tools group, after **Node Label**; tooltip "Probe (P)" |
| Shortcut | `P`, with no modifier; ignored while typing in a field or text block |
| Mode switch | two buttons, **Single** and **Differential**, over the bottom right of the canvas while the tool is active; Single is chosen each time the tool is chosen |
| Leave the tool | `Esc`, or choose another tool |

## Clicks

| Mode | Click on | Result |
|------|----------|--------|
| Single | wire, junction, label or pin | voltage probe on that net; again: removed |
| Single | body of an element | current probe on that element; again: removed |
| Single, `Shift` held | a net | first click of a differential probe, for this probe only |
| Differential | a net | first click, then second click on another net: one differential probe |
| Single | a marker | removes its probe |
| any | a marker, or the line of a difference, with the secondary button | removes its probe, in either mode and even while a difference waits for its second click |
| any | ground | message `Ground` |

## Markers

- A voltage probe: a small disc with the signal name beside it, at the click point.
- A current probe: a small arrow on the element along the reference direction of the current.
- A differential probe: `+` on the first net and `−` on the second, joined by a thin line.
- A pending first click: a `+` marker on the net and the hint "Click the second net, Esc to
  cancel" in the status line.
- Color: that of the signal's trace; neutral grey when the trace is not displayed.
- Hover or select a marker: its trace is emphasized in the plot. Select a probed trace: its net or
  element is highlighted on the drawing.

## Status line

| Situation | Text |
|-----------|------|
| Single | `Probe — click a net or pin for a voltage, an element for a current; Shift+click for a difference, Esc to stop` |
| Differential | `Probe, difference — click the first net, then the second, Esc to stop` |
| Pending | `Probe, difference — click the second net, Esc to cancel` |

## Messages

Shown in the status line, and as a note on the canvas, below the hint, with the text wrapped to the width of the canvas, for ten seconds or until the next click.
Nothing is added in any of these cases.

| Case | Message |
|------|---------|
| `NoResult` | `Run a simulation first, then probe.` |
| `CircuitChanged` | `The circuit changed since the simulation. Simulate again to probe it.` |
| `NotInResult` | `v(<net>) is not in this result. Simulate again.` |
| `CurrentNotInResult` (source or inductor) | `The current of <element> is not in this result. Simulate again.` |
| `CurrentNotInResult` (other element) | `The current of <element> is not in this result. ngspice saves the currents of sources and inductors; for <element>, add ".save @<element>[i]" in a text block and simulate again.` |
| `Ground` | `Ground is always 0 V. Probe another net.` |
| `SameNet` | `Both clicks are on the same net. Click a different net, or Esc to cancel.` |
| `NothingThere` | (no message; the click does nothing) |

## Signal list

- The group **Probed** is the first group. It holds every probed signal, a voltage that also has
  a label included, and nothing else.
- Probed signals obey the filter, **Show listed**, **Hide all** and **Only**.
- A signal that a probe added is displayed at once and takes a free color slot like any other.

## Persistence

- Probes are not saved, not part of undo and redo, do not mark the circuit as changed and are not
  copied by cut, copy and paste. Opening or creating a circuit starts with none.
- A new simulation keeps them and refreshes their traces.
