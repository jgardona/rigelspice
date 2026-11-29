# Data Model: Qucs-S ngspice Examples

No application type changes. The entities are files in the repository.

## Category

A folder under `examples/`, following the Qucs-S folder in lower-case kebab-case.

| Qucs-S folder | Folder |
|---------------|--------|
| `B-Sources` | `b-sources` |
| `Devices` | `devices` |
| `General Electronics` | `general-electronics` |
| `NGspice features` | `ngspice-features` |
| `Power Electronics` | `power-electronics` |
| `RF` | `rf` |

Subfolders follow the same rule (`Waveform Generation` → `waveform-generation`). A folder exists
only if it holds an example.

## Example

One `.cir` file in the RigelSpice file format.

| Field | Where | Rule |
|-------|-------|------|
| path | `examples/<category>/…/<name>.cir` | lower-case kebab-case, unique |
| title | netlist title line and heading painting | non-empty |
| description | text painting | what it shows and which signals to look at |
| source | text painting and index row | Qucs-S path relative to `examples/ngspice/` |
| circuit | components, wires, labels | no pre-run warnings |
| models | text blocks | equal to the original's parameters |
| analyses | one text block with the `.control` section | see the contract |

Relationships: belongs to one category; has one source example; has one index row; has at least one
checkpoint.

## Source example

A Qucs-S schematic under `examples/ngspice/`. There are 109. Each is in exactly one state:

- **Ported**: has one example file.
- **Not ported**: has one reason.

## Index

`examples/README.md`: the notice, how to open an example, a **Ported** table and a **Not ported**
table. Columns and reasons are fixed by the [contract](contracts/examples.md).

## Checkpoint

An expected result, stored in `crates/rigelspice-core/tests/data/examples/checkpoints.json`.

| Field | Meaning |
|-------|---------|
| `example` | path below `examples/` |
| `plot` | plot name, lower case, as RigelSpice reads it |
| `signal` | signal name in that plot |
| `measure` | `at`, `max`, `min`, `peak_to_peak` or `frequency` |
| `x` | position, for `at` only |
| `expected` | value from the reference run |
| `floor` | absolute tolerance for values near zero (optional) |
| `origin` | signal or expression of the Qucs-S reference run that gave the value |

A value passes when `|actual − expected| ≤ max(0.01 · |expected|, floor)`. For complex signals the
magnitude is compared.
