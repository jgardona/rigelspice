# Data Model: Operating Point Inside the Results Tab

No new persisted data. UI state only:

- **BottomTab**: `Simulation | Results | Compiler` (the `OperatingPoint` variant is removed). Order in the strip is the same.
- **Results tab split**: list width in points, kept in egui memory for the session; clamped each frame to [list minimum, tab width - table minimum].
- **OpPanel** (input of the bottom panel): unchanged (`rows: Option<&[OpRow]>`, `netlist`, `state: &mut OpTableState`). `rows == None` means the run has no operating point; the tab strip no longer uses it.
- **OpTableState**: unchanged (filter, order, collapsed sections, digits, selected row, reference). Survives runs as today.

State transitions:

- Run ends with `.op` and panel open: `tab = Results`.
- Run ends without `.op`: `tab` unchanged; right area shows the message; `OpTableState.selected` is released (existing `refresh_op_rows`).
- New circuit opened: `OpTableState::forget_circuit` (existing).
