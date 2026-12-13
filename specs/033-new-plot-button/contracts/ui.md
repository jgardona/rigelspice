# UI Contract

**Action row** of the signal list: `Show listed`, `Hide all`, `New plot`, left to right, one line, in a row that still fits the list width.
- `New plot` accessible name: "New plot".
- Enabled iff no empty plot is pending and a slot is free. Disabled hover: "An empty plot is waiting for a signal" or "No room for more plots".
- Click: adds an empty plot below the others; same X axis, zoom and X cursors.

**Per-signal plot menu** (`Plot of <signal>`): lists Main, existing stacked plots and the pending empty plot (named like the others, e.g. "Plot 2"). No "New plot" entry.
