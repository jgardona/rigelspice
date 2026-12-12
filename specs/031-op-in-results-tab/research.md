# Research: Operating Point Inside the Results Tab

## R1. How to split the tab

- **Decision**: a horizontal split inside the Results tab, built with egui's side panel inside the tab's `Ui` (a resizable left panel for the list, the table in the remaining area). Default list width about 35% of the tab, clamped so the list keeps at least its name column and the table at least about 240 pt; the width is kept in memory for the session.
- **Rationale**: egui gives drag-to-resize for free and keeps each area's scrolling independent (spec edge cases).
- **Alternatives**: fixed 50/50 `columns` (no resizing, wastes space on a short list); a second tab (what is being removed).

## R2. When the right side is absent

- **Decision**: no results: only the existing hint, no split. Results but no operating point: the right area shows "This run has no operating point. Add .op to see one." (reusing the text idea of the old tab hint); no values from an earlier run, since `op_rows` already resets with the results generation.
- **Rationale**: matches FR-007 and keeps the list's width stable between runs.
- **Alternative**: give the full width to the list when there is no OP. Rejected: the layout would jump between runs.

## R3. Highlight gate

- **Decision**: the circuit highlight of a picked row is active while the panel is open on the Results tab and the run has an operating point (was: on the Operating Point tab).
- **Rationale**: the table is visible exactly then.

## R4. Choosing the OP entry in the list

- **Decision**: unchanged from spec 030 except it no longer switches tabs. It sets the result shown, so the plot pane yields its space.
- **Rationale**: `plot_index` stays the single source of truth for probes, meters and export.

## R5. Tab after a run

- **Decision**: after a run with an operating point and the panel open, select Results; panel retracted: status message "Operating point ready" as today. After a run without one, nothing changes (the user stays where they were).
- **Rationale**: FR-005 and existing behavior.
