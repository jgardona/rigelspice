# Data Model: Meter Symbols Sized Like Sources

No stored data changes. Only the symbol geometry does, in grid units, default orientation:

| Element | Before | After |
|---|---|---|
| Pins | (-2, 0), (2, 0) | unchanged |
| Circle radius | 1.2 | 0.9 (shared with sources) |
| Leads | pin to ±1.2 | pin to ±0.9 |
| Letter size | 1.5 | 1.15 |
| `+` center | (-1.7, -0.7) | (-1.6, -0.6) |
| Body half extent | (2, 1.2) | (2, 1.05) |
| Value box | 4 × 1.1, gap 0.2 | unchanged; center 0.3 closer |
