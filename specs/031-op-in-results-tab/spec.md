# Feature Specification: Operating Point Inside the Results Tab

**Feature Branch**: `enhancement/bottom-toolbar-results` (the spec directory is the reference)

**Created**: 2026-12-12

**Status**: Implemented 2026-12-12 (version 0.6.7); tasks in [tasks.md](tasks.md)

**Input**: User description: "Can we put the Operation point inside the Results tab, like a panel in right side. We can enhance our space use, the panel will become more concise, because all is in the results."

**Context**: The bottom panel has the tabs Simulation, Results, Operating Point and Compiler. The Results tab lists what a run produced (for example "Transient Analysis"); the Operating Point tab, a separate tab, shows the table of node voltages and currents. As the screenshot shows, the Results list uses only the left part of the tab and the right part is empty, while the Operating Point tab is greyed out when nothing is there to show. This feature puts the operating-point table in the empty right side of the Results tab, so the results and their values are read in one place and the strip has one tab less.

## User Scenarios & Testing *(mandatory)*

### User Story 1 - See the operating point beside the results list (Priority: P1)

After a run that produced an operating point, the Results tab shows the list of results on the left and the operating-point table on the right, side by side. The designer sees both without switching tabs.

**Why this priority**: it is the core of the request and the use of the empty space.

**Independent Test**: run a circuit with `.op` and `.tran`; open the Results tab; check that the list is at the left and the operating-point table at the right.

**Acceptance Scenarios**:

1. **Given** a run that produced an operating point, **When** the Results tab is open, **Then** the table with the operating-point values is shown in a panel at the right of the list, with the same information the Operating Point tab showed.
2. **Given** the table, **When** the designer selects a line, **Then** the net or element is highlighted in the circuit, as before.
3. **Given** the Results tab shown, **Then** the list keeps working as before: clicking an entry chooses the result shown in the oscilloscope.
4. **Given** the designer chooses a plot result (for example transient), **Then** the operating-point panel stays visible at the right, since the operating point is still a result of the run, and the plot is shown in the oscilloscope.

---

### User Story 2 - No separate Operating Point tab (Priority: P1)

The bottom panel no longer has an Operating Point tab. Its tabs are Simulation, Results and Compiler.

**Why this priority**: it is the stated gain, a more concise panel, and avoids the table living in two places.

**Independent Test**: open the bottom panel and check that there are three tabs; run a circuit with `.op` and check that the table appears only in Results.

**Acceptance Scenarios**:

1. **Given** the bottom panel, **Then** its tabs are Simulation, Results and Compiler, in that order.
2. **Given** a run that ends with an operating point, **Then** the Results tab is brought to the front (where the Operating Point tab was opened before), and the table is visible.

---

### User Story 3 - Clear state when there is no operating point (Priority: P2)

When a run produced no operating point, or there is no run, the right panel does not mislead the designer.

**Why this priority**: it covers the states in which the old tab was merely greyed out.

**Independent Test**: run a circuit with only `.tran` and check the right side; start the application and check the Results tab before any run.

**Acceptance Scenarios**:

1. **Given** a run without an operating point, **Then** the right side shows a short message that this run has no operating point (or the space is given to the list), and no stale values from an earlier run.
2. **Given** no run yet, or a failed run, **Then** the Results tab says there are no results, and no table is shown.
3. **Given** a new run, **Then** the table is rebuilt from the new values.

---

### Edge Cases

- A narrow bottom panel: the list and the table each scroll, and neither hides the other completely; the panel's retract arrow stays in view.
- A very long table (many nodes): the table scrolls on its own, without moving the list.
- A long net or element name: shortened with the full name on hover, as in the list.
- The line highlighted in the circuit when a new run replaces the values: the highlight is cleared.
- The designer resizes the split between list and table: the proportion is kept while the application is open.

## Requirements *(mandatory)*

### Functional Requirements

- **FR-001**: The Results tab MUST show the results list at the left and the operating-point panel at the right, side by side.
- **FR-002**: The operating-point panel MUST show the same values, units and formatting the Operating Point tab showed.
- **FR-003**: Selecting a line of the table MUST highlight the corresponding net or element in the circuit, as before.
- **FR-004**: The bottom panel MUST NOT have an Operating Point tab; its tabs MUST be Simulation, Results and Compiler.
- **FR-005**: When a run ends with an operating point, the Results tab MUST be shown, and the panel MUST NOT be forced open if the designer had retracted it.
- **FR-006**: Choosing any entry of the results list MUST keep the operating-point panel visible when the run has an operating point, and MUST keep its existing effect on the oscilloscope.
- **FR-007**: When there is no operating point, the panel MUST show a short explanatory message instead of a table, and MUST NOT show values of an earlier run.
- **FR-008**: Every other behavior of the bottom panel (Simulation tab, Compiler tab, retract arrow, plot pane sizing) MUST remain as before.

### Key Entities

- **Results tab**: the bottom-panel tab that lists the results of the last run and, at its right, the operating-point values of that run.
- **Operating-point panel**: the table of node voltages and element currents of the last run, whose lines can be selected to highlight the circuit.

## Success Criteria *(mandatory)*

### Measurable Outcomes

- **SC-001**: After a run with an operating point, the designer reads the list of results and the operating-point values without clicking any tab.
- **SC-002**: The bottom panel has one tab fewer (three instead of four) and no tab is shown greyed out for lack of content.
- **SC-003**: 100% of the operating-point functions available before (values, selection highlight) remain available in the new panel.
- **SC-004**: The designer finds the operating-point values on the first attempt, in the Results tab, in a usability check with the existing example circuits.

## Assumptions

- The operating-point table keeps its present content and columns; only its place changes.
- The operating-point panel stays visible when a plot result is chosen, because the request is to put it as a side panel of the Results tab, not as one more list entry.
- The "Operating Point" entry of the results list remains and behaves as in spec 030 (it becomes the result shown, so the plot pane gives its space to the schematic); it no longer switches tabs, since the table is already beside the list.
- The split between list and table has a sensible default (list narrower than table) and can be resized.
- This supersedes the separate Operating Point tab of spec 029 and the tab arrangement of spec 030.
