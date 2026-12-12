# Data Model: Operating-Point Table in the Bottom Panel

Nothing here is saved in the project file.

## SignalKind (enum)

`Voltage | Current | Other`. Derived from the vector's quantity. Decides the section.

## OpRow

| Field | Meaning | Rules |
| --- | --- | --- |
| `name` | Signal name as the results give it (`v(vr1)`, `i(v1)`) | Unique within a plot; comparisons ignore letter case. |
| `kind` | `SignalKind` | From the quantity. |
| `value` | `Option<f64>` | Complex values are the magnitude (as today). `None` for a vector with no data. |
| `unit` | Unit text | From the quantity; may be empty (kind `Other`). |

Built from the shown plot: the scale vector plus the vectors, minus the hidden ones (FR-014).

## Section

| Field | Meaning |
| --- | --- |
| `kind` | `Voltage`, `Current` or `Other`; later a device family. |
| `title` | "Node voltages", "Branch currents", "Other". |
| `rows` | `Vec<OpRow>` in circuit order until an ordering is chosen. |

A section with no row (after the filter, or in the run) is not shown. The count in its header is the number of rows after the filter.

## Value parts

`(mantissa: String, slot: String)`: `250` and `mV`; `-250` and `µA`. Absent or non-finite: the text "no data", which sorts after numbers.

## OpTableState (owned by the application)

| Field | Type | Meaning |
| --- | --- | --- |
| `filter` | `String` | Matches the start of a word of a name; empty shows all. |
| `order` | `Option<(Column, Direction)>` | `None` is circuit order. One ordering for every section. |
| `collapsed` | `BTreeSet<SectionKind>` | Collapsed sections. |
| `digits` | `u8` | Significant digits of the grid; 3 to 9, default 4. |
| `selected` | `Option<String>` | Signal name of the picked row, lower case. |
| `reference` | `Option<Reference>` | See below. |

Transitions:

- New run, same circuit: all fields kept; `selected` is cleared if its name is no longer a row.
- New document: `reference` and `selected` cleared; the rest kept.
- Leaving the tab: `selected` kept; the glow is not drawn while the tab is not shown.

`Column` is `Name | Value | Kind | Difference`; `Direction` is `Ascending | Descending`; a third click on a head returns `order` to `None`.

## Reference

| Field | Meaning |
| --- | --- |
| `rows` | `Vec<(String, f64)>`: name (lower case) and value, finite values only. |
| `netlist` | The netlist text of the run it came from. |

Set from the rows of the shown operating point; cleared by the designer or by a new document. "Circuit differs" is `netlist != current results' netlist`.

## RowChange

`Same | Changed { delta: f64, percent: Option<f64> } | New | Missing`. `Missing` rows are rows of the reference that the current run lacks; they are shown after the section's rows, greyed, in the section of their kind. Rule: see research R8.

## Pinned highlight (in `Probes`)

`pinned: Option<Active>` and `pinned_wires: Vec<segments>`; `Active` is the existing pair of `Target` and signal. Set from `OpTableState.selected` when the tab is shown, the drawing matches the results, and `target_of_signal` finds a target; otherwise `None`.
