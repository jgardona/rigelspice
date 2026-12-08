# Data Model: Oscilloscope Log Grid, Signal Axis Choice, Stable Cursors

- **Side**: `Left` | `Right`. The vertical axis of a plot.
- **PlotSlot**: the main plot, or a stacked plot with a number (2, 3, ...).
- **Placement** (in the plot view, per signal name): `plot: Option<PlotSlot>` and `side: Option<Side>`; `None` means automatic (today's rule by unit, and the 003 layout switch). Entries stay when a signal is hidden or the simulation is re-run; they are dropped when the signal no longer exists in the result or the math list. Not saved to files.
- **PlotId**: names a plot on the screen: the main plot, a numbered slot, or an automatic plot of one unit (stacked layout of 003). It replaces the unit as the key of a pane, the right-axis view and Y cursors.
- **Plot**: a `PlotId`, its members (signals), and an `AxisAssignment`.
- **AxisAssignment**: `left: Unit`, `right: Vec<Unit>`, `map`. For a plot built from user placements the right list holds at most one unit and each side holds one unit; the unplaced automatic rule of 003 may still share the right axis. The right axis exists only when its list is not empty.
- **Side options** (derived, pure): for a signal in a plot, which of Left and Right are allowed (the side is empty or holds its unit), and for a refused side the unit that blocks it.
- **Y cursor**: `pane: PlotId`; removed when that plot no longer exists (003 FR-024, FR-007b).
- **Log grid marks**: for visible exponent range `[a, b]`, marks at `n + log10(k)` for integer `n`, `k = 1..=9`; `step_size` large for `k = 1`, small otherwise, subject to the density rule in research R2.
- **Cursor lines**: not plot items; drawn from the cursor positions each frame, clipped to the plot area.
- **State changes**: choose plot → placement.plot; choose side → placement.side; last member leaves a plot → plot removed; show a signal again → its placement applies and the plot is rebuilt.
