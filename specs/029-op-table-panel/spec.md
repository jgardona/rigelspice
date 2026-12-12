# Feature Specification: Operating-Point Table in the Bottom Panel

**Feature Branch**: `029-op-table-panel` (no branch created; the spec directory is the reference)

**Created**: 2026-12-11

**Status**: Implemented 2026-12-11 (version 0.6.5); tasks in [tasks.md](tasks.md). Revised the same day after the maintainer's second message. **Superseded in part by spec 030 (2026-12-12)**: the results selector moved to the bottom panel, so while an operating point is chosen the top pane is not drawn instead of being retracted to the selector row (US2, FR-003).

**Input**: "We need to enhance operation point simulation. The top panel has lots of space that is not used. Look at the RSpice sources for ideas. The table shows few information for a panel of this size." Then: "1. Only get this table and put it in the bottom panel as a tab. 2. You can enhance the table with other information that the tables in RSpice show. 3. Clicking a row shows its exact value and highlights its net. 4. Retract the top panel, showing only the simulations selector."

**RSpice is used only for ideas** (maintainer decision of 2026-12-11; its license forbids derivative works). Nothing of its code, comments or text is copied. The ideas taken are the structure of its operating-point sheet: sections, a filter, ordering, collapsible sections, a readout of the picked row, a cross-probe to the drawing, and a comparison with another run.

**Context**: After an `.op` run the top pane shows a title and a short name/value list inside a pane sized for plots, so most of it is empty (see the screenshots). The window already has a bottom panel with **Simulation** and **Compiler** tabs (spec 020). This feature moves the table there as a third tab, makes the table richer, and shrinks the top pane to its selector row.

## User Scenarios & Testing *(mandatory)*

### User Story 1 - The operating point lives in the bottom panel (Priority: P1)

After an `.op` run, the designer finds its table in a new **Operating Point** tab of the bottom panel, next to Simulation and Compiler. The tab opens by itself when an operating point is the result just produced, and the designer can switch to the other tabs as before. The top pane no longer draws the table.

**Why this priority**: it is the core of the request and delivers value alone, even with the old two-column table.

**Independent Test**: run a circuit with `.op`; check that the tab appears with the rows, that it opens on its own, and that the top pane has no table.

**Acceptance Scenarios**:

1. **Given** a run that produced an operating point, **Then** the bottom panel has an **Operating Point** tab holding the table, and that tab is the one shown.
2. **Given** a run with no operating point, **Then** the tab is absent or says that there is no operating point, and the panel keeps showing the tab it had.
3. **Given** the designer switches to Simulation or Compiler, **Then** those tabs work as in spec 020, and the Operating Point tab keeps its state.
4. **Given** the bottom panel is retracted, **When** an operating point is produced, **Then** the panel is not forced open and the status shows that an operating point is available.
5. **Given** the selector of results offers **Operating Point**, **When** it is chosen, **Then** the Operating Point tab is shown rather than a table in the top pane.
6. **Given** the table in the tab, **Then** it has no title line of its own ("Operating Point" is not repeated above the rows), because the tab's name already says it; the first thing in the tab is the filter and the column heads.

---

### User Story 2 - The top pane shows only the selector when there is nothing to plot (Priority: P1)

While the result chosen is an operating point, the top pane is retracted to the row that holds the results selector, and the schematic gets the rest of the height. When a plot (transient, AC, and so on) is chosen, the pane returns to the size the designer gave it.

**Why this priority**: it is the complaint of the request: lots of unused space.

**Independent Test**: run `.op` only, then `.tran`; compare the pane height in each case.

**Acceptance Scenarios**:

1. **Given** an operating point chosen in the selector, **Then** the top pane is only as high as the selector row, with no empty area.
2. **Given** the designer then chooses a plot in the selector, **Then** the pane returns to the size the designer last gave it.
3. **Given** the designer dragged the pane to a size, **When** an operating point is shown and then a plot, **Then** the operating point did not change the size they chose.
4. **Given** a run whose only result is an operating point, **Then** the selector row stays, so the designer can see what was run, and the pane shows no title line or rows under it.
5. **Given** the window is resized, **Then** the retracted pane is still only the selector row.

---

### User Story 3 - A table that says more (Priority: P1)

The table reads like an instrument. Rows are grouped in sections (node voltages, branch currents, and so on), each with a title and a count. Each row shows the signal name, its value with the unit apart from the number, and the kind of signal; values align so that magnitudes compare at a glance. The designer sets how many significant digits are shown. Where the run already has them, device quantities are in their own sections.

**Why this priority**: the second half of the original complaint, and the point 2 of the second message.

**Independent Test**: run a circuit with voltages and currents; check sections, counts, columns and alignment.

**Acceptance Scenarios**:

1. **Given** an operating point, **Then** its rows are in sections by kind, each with a title and its row count.
2. **Given** a click on a section title, **Then** the section collapses or opens, and a collapsed section shows only its title and count.
3. **Given** the table, **Then** each row shows name, value and unit, and kind, and the values line up.
4. **Given** the designer picks a number of significant digits, **Then** every value of the table uses it.
5. **Given** a signal hidden in the signal list, **Then** it is not a row, as before; the first vector of the result is not lost.
6. **Given** a value missing or not finite, **Then** its row says so in words and it orders after the numbers.
7. **Given** a signal with no value for a row's column (for example a kind that has no unit), **Then** the cell is empty, not zero.

---

### User Story 4 - Click a row for its exact value and its net (Priority: P1)

The designer clicks a row. Its exact value, to more digits than the table shows, with the signal's full name and unit, appears in a readout line at the foot of the tab, where it can be copied. The net of the signal stands out on the drawing in the color of the node probe (spec 028); for a current, the part stands out. A click on empty space in the table, or `Esc`, releases it.

**Why this priority**: the maintainer asked for it explicitly (point 3), and it joins the table to the circuit.

**Independent Test**: click `v(vr1)`; check the readout and the glow; press `Esc`.

**Acceptance Scenarios**:

1. **Given** the row of a labeled net, **When** clicked, **Then** the readout shows the exact value and the net's wires stand out on the drawing.
2. **Given** the row of a part's current, **When** clicked, **Then** the part stands out.
3. **Given** a row with no place on the drawing, **When** clicked, **Then** the readout shows and the status bar says there is nothing to show on the drawing.
4. **Given** a selected row, **When** the designer clicks another row, **Then** the selection moves and the first glow goes.
5. **Given** a selected row, **When** an edit removes its signal, **Then** the selection is released without an error; **When** a new run still has the signal, **Then** it stays selected with the new value.
6. **Given** the designer leaves the tab, **Then** the glow goes; it returns when the tab is shown again and the row is still selected.

---

### User Story 5 - Find and order rows (Priority: P2)

The designer types a few letters in a filter and sees only the rows whose name starts a word with them. A click on a column head orders the rows of every section: ascending, then descending, then back to the circuit's order.

**Why this priority**: it matters once the table is long.

**Independent Test**: a circuit with twenty nets; type `out`, then click the value head twice.

**Acceptance Scenarios**:

1. **Given** a filter text, **Then** only rows whose name, or a word of it, starts with the text remain, case ignored, and a section with no row left is not shown.
2. **Given** a filter that finds nothing, **Then** the table says so and offers to clear it.
3. **Given** a click on the value head, **Then** rows are ordered by value ascending; a second click reverses; a third returns to the circuit's order; missing values are last in both directions.
4. **Given** a new run of the same circuit, **Then** filter, ordering and collapsed sections are kept.

---

### User Story 6 - Compare with a reference run (Priority: P3)

The designer sets the current operating point as a reference, changes a component and runs again. The table gains two columns, the reference value and the difference (absolute and in percent), and marks rows that changed. The reference is chosen by the designer and stays until they clear or replace it; it is not simply the previous run.

**Why this priority**: it is what the maintainer called the table of RSpice; it builds on the others and is expected last.

**Independent Test**: run `.op`, set the reference, change `R2`, run again; check the columns and marks.

**Acceptance Scenarios**:

1. **Given** an operating point, **When** the designer chooses **Set as reference**, **Then** the tab notes the reference and shows no difference yet.
2. **Given** a reference and a new operating point, **Then** each row shows the reference value and the difference, and rows changed beyond a small relative threshold are marked.
3. **Given** a row in only one of the two runs, **Then** it is marked as new or missing, with no difference.
4. **Given** the designer clears the reference, **Then** the two columns go.
5. **Given** a circuit changed in structure since the reference, **Then** rows are still compared by signal name and the tab says that the circuit differs.

---

### Edge Cases

- An operating point with no visible signal: the tab says to label the nodes or show the signals, and nothing else.
- A run with `.tran` and `.op` together (as in the screenshots): the selector offers both; choosing the plot retracts nothing and shows no table; choosing the operating point retracts the top pane and shows the tab.
- Very long signal names: cut at the column edge, with the full name in the readout and on hover.
- A bottom panel too short for the table: the table scrolls; the filter and the column heads stay in view.
- Hundreds of rows: 16.7 ms frames (Constitution X), drawing only the rows in view.
- Device quantities that the simulator did not save for the run: no such rows, and no error.
- Dark and light themes: marks and the reference columns stay readable in both.
- The designer drags the border between the schematic and the bottom panel: the table follows the new height.

## Requirements *(mandatory)*

### Functional Requirements

- **FR-001**: The bottom panel MUST have an **Operating Point** tab with the table of the operating point of the run, shown beside Simulation and Compiler; the tab MUST open by itself when a run produces an operating point and the panel is open.
- **FR-002**: The top pane MUST NOT draw the operating-point table nor its title; the table in the tab MUST NOT repeat the tab's name as a title.
- **FR-003**: While an operating point is the result chosen, the top pane MUST be retracted to the row holding the results selector, and MUST return to the designer's chosen size when a plot is chosen; the operating point MUST NOT change the size the designer gave.
- **FR-004**: The table MUST group rows into sections by kind of signal, each with a title, a row count and a collapse control.
- **FR-005**: Each row MUST show the signal's name, its value with unit, and its kind, with values aligned.
- **FR-006**: The designer MUST be able to choose the number of significant digits, and the table MUST use it for every value.
- **FR-007**: The table MUST offer a text filter that matches the start of a word of a name, ignoring case, and MUST hide emptied sections.
- **FR-008**: The table MUST offer ordering by name and by value on a click of the column head (ascending, descending, circuit order), with missing and non-finite values last in both directions.
- **FR-009**: Filter, ordering, collapsed sections and precision MUST be kept across runs of the same circuit.
- **FR-010**: A click on a row MUST select it, show its exact value (more digits than the table) in a readout whose text can be copied, and make its net, or the part of a current, stand out on the drawing in the color of the node probe; a click on empty table space or `Esc` MUST release it.
- **FR-011**: A selected row whose signal is gone MUST be released without an error; one that remains after a new run MUST stay selected with its new value.
- **FR-012**: Where the run already has them, device quantities MUST appear in sections of their own; where it does not, no row and no error.
- **FR-013**: The designer MUST be able to set the current operating point as a reference, clear it and replace it; with a reference, the table MUST add the reference value and the difference (absolute and percent) and mark changed, new and missing rows; rows are matched by signal name, and a changed circuit structure is stated.
- **FR-014**: Signals hidden in the signal list MUST NOT be rows, and the first vector of the result MUST NOT be lost.
- **FR-015**: Every changed or new element MUST keep 16.7 ms frames with hundreds of rows (Constitution X) and MUST be readable in every theme.
- **FR-016**: Nothing of the RSpice sources, comments or texts MUST be copied.

### Key Entities

- **Operating-point result**: one value per signal for one run; each signal has a name, a kind (voltage, current, device quantity, other) and a unit.
- **Section**: a group of rows of one kind with a title, a count and an open or collapsed state.
- **Table view state**: filter text, ordering, collapsed sections and precision; belongs to the designer, not to a run.
- **Selected row**: the signal picked, identified by name so that it survives a new run.
- **Reference**: an operating-point result the designer chose to compare against, with the circuit it came from.

## Success Criteria *(mandatory)*

### Measurable Outcomes

- **SC-001**: With an operating point chosen, the top pane is no higher than the selector row; in the circuit of the screenshots the schematic gains the height of the old empty band.
- **SC-002**: The designer finds the table after a run without searching: it is open on its own, and one click reaches it otherwise.
- **SC-003**: A designer finds one named signal among sixty rows in under ten seconds using the filter.
- **SC-004**: From a row, the signal's place on the drawing is shown with one click and released with one click or key press.
- **SC-005**: After changing one component and running again, a designer sees which signals changed, and by how much, in one view without reading values one by one.
- **SC-006**: With three hundred rows, scrolling, filtering and ordering keep every frame within 16.7 ms.

## Assumptions

- "Top panel" is the result pane above the drawing; "bottom panel" is the one of spec 020.
- "Retract the top panel" means shrinking it to the selector row while an operating point is chosen, not removing the selector or the pane for plots.
- The operating point result gives node voltages and source currents; device-level quantities appear only where the run already holds them. Asking the simulator for more (saving every device's parameters) is out of scope and may become its own spec.
- The reference of User Story 6 lives for the session; saving it in the project file is out of scope.
- The node probe and its highlight (spec 028) are in place and are reused.
- Values written on the drawing (the removed User Story 3 of spec 028) are not part of this spec.
- Stories 1 to 4 are the maintainer's explicit requests and form the first delivery; 5 and 6 follow, each deliverable alone.
