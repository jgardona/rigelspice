# Data Model: Linear Option and Compact View List for AC Results

Nothing is saved in files or settings. All of this is state of the plot pane.

## AcMode (the AC view)

| Variant | List entry | Quantities, in trace order |
|---------|------------|----------------------------|
| `MagDb` (default) | dB | Db |
| `Linear` (new) | Linear | Magnitude |
| `Phase` | Phase | Phase |
| `DbPhase` (was `Both`) | dB + Phase | Db, Phase |
| `LinearPhase` (new) | Linear + Phase | Magnitude, Phase |

`AcMode::ALL` holds the variants in the order of the table, which is the order of the list
(FR-005).

## AcQuantity (new)

One quantity derived from a complex value `v`.

| Variant | Trace name | Trace unit | Value | Export heading |
|---------|------------|------------|-------|----------------|
| `Db` | `<signal> dB` | decibel | `20·log10 abs(v)` | `<signal> magnitude (dB)` |
| `Magnitude` | `<signal> mag` | unit of the signal | `abs(v)` | `<signal> magnitude (V)`, `(A)`, or no parentheses without a unit |
| `Phase` | `<signal> phase` | degree | `arg v` in degrees | `<signal> phase (°)` |

Rules:

- Only complex vectors are expanded into quantities. A real vector of an AC result, such as a math
  signal made with `db()`, gives one trace under its own name in every view, as today.
- A value that is not finite is a gap in the line and an empty cell in an export. `abs(0)` is 0 and
  is drawn; `Db` of 0 is not finite, as today.
- The traces of one signal keep its color slot.

## PlotView

| Field | Change |
|-------|--------|
| `ac_mode` | unchanged type and default; kept across runs (FR-007) |
| `refit_y` (new, private to the pane) | set by a view change, taken by the next drawing |

### set_ac_mode(mode)

Nothing happens when `mode` is the current one. Otherwise:

| State | Effect |
|-------|--------|
| `ac_mode` | becomes `mode` |
| `refit_y` | set: every Y axis returns to automatic bounds |
| pending X zoom | the X range on screen, so that the frequency range stays |
| pending Y zoom | discarded |
| right-axis zoom | reset |
| X range, X cursor positions, selection, colors | kept |
| X cursor attachment | dropped when its trace is gone (existing rule) |
| Y cursors | removed when their unit is gone (existing rule) |
| measurements | kept per trace name; shown while their trace is (existing rule) |

## Trace names in other rules

The suffixes of trace names come from `AcQuantity` in:

- keeping measurements and comparisons on new results: a trace is kept when its whole name, or its
  name without a quantity suffix, is a signal that exists;
- renaming and removing a math signal: its traces of every quantity follow.
