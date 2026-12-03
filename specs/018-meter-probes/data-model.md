# Data Model

## Component kinds (core, saved)

| | Voltmeter | Ammeter |
|---|---|---|
| Designator prefix | `VM` | `AM` |
| Parameters | none | none |
| Terminals (grid offsets) | `p` (-2, 0), `n` (2, 0) | `p` (-2, 0), `n` (2, 0) |
| Netlist | E + R (R1) | 0 V source (R1) |
| Reading | `v(<name>)`, volts | `i(<name>)`, amperes |

Both are added to `ComponentKind` / `ComponentParams`, so placing, wiring, rotating, mirroring,
copying, deleting and undo come from the existing editor.

Validation: the designator starts with its prefix and is unique, ignoring case. Automatic names
are the lowest free `VM<n>` / `AM<n>`; `Designator::next_free` takes a text prefix.

## MeterReading (core, derived with the netlist)

`component`, `designator`, `raw_vector` (as ngspice names it), `signal` (as shown). A list on
`Netlist`. Not saved.

## Application state (session only)

- `active_meter: Option<ComponentId>`: at most one.
- Checked state: the plot's existing `Selection`, keyed by signal name. No new storage.
- Operating-point values: cached per (run, plot index, drawing revision).

### Transitions

| Event | active_meter | Check |
|---|---|---|
| Click inactive meter | that meter | add it |
| Click active meter | none | remove it |
| Click elsewhere / `Esc` | none | unchanged |
| Uncheck active meter's signal in the list | none | removed |
| Check a meter signal in the list | unchanged | added |
| Delete meter | none if it was active | remove |
| Rename (paste gets a new name) | unchanged | new meter starts unchecked |
| Run finishes | unchanged | kept |
| Open another circuit | none | cleared |
