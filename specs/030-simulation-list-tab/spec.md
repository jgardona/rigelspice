# Feature Specification: Simulation List in the Bottom Panel

**Feature Branch**: `enhancement/simulation-types-to-bottom-panel` (the spec directory is the reference)

**Created**: 2026-12-12

**Status**: Implemented 2026-12-12 (version 0.6.6), revised the same day: the list is in its own **Results** tab, not in the Simulation tab (maintainer's request after seeing it share the tab with the log); tasks in [tasks.md](tasks.md). Supersedes the selector-only pane of spec 029 (US2, FR-003).

**Input**: User description: "We will move the selection box of simulation types to a tab in the bottom panel, together with compilation, simulate, etc... because only things related with oscilloscope will stay in oscilloscope. We can put a list of simulations, in this tab, where we can select what simulation we will show."

**Context**: Today the results selector (a drop-down listing "Operating Point", "Transient" and so on) sits at the top-left of the plot pane, even though choosing the result is not about the oscilloscope. The bottom panel already holds the things about running a circuit: the **Simulation** tab (Simulate and Stop buttons, status line, log), the **Operating Point** tab and the **Compiler** tab. This feature moves the choice of which result to show to the bottom panel, as a list in a tab of its own, **Results**, and leaves the plot pane with only what belongs to the oscilloscope.

## User Scenarios & Testing *(mandatory)*

### User Story 1 - Choose the result to show from a list in the bottom panel (Priority: P1)

After a run, the **Results** tab of the bottom panel, which sits beside the Simulation tab, lists the results that run produced (for example "Operating Point" and "Transient"). Clicking an entry makes it the result shown. The entry currently shown is marked.

**Why this priority**: it is the core of the request, and it delivers value even before the plot pane loses its drop-down.

**Independent Test**: run a circuit with `.tran` and `.op`; open the Results tab; check that both results are listed; click each and check that the plot or the operating-point table changes accordingly and the list marks the current one.

**Acceptance Scenarios**:

1. **Given** a run that produced several results, **Then** the Results tab lists each of them by name, and exactly one is marked as shown.
2. **Given** the list, **When** the designer clicks a plot result (transient, AC, DC sweep, and so on), **Then** the oscilloscope shows that plot, with its view reset as the old drop-down did.
3. **Given** the list, **When** the designer clicks the operating point, **Then** the Operating Point tab is shown with its table.
4. **Given** a run that produced a single result, **Then** the list still shows it, marked, so the designer sees what was run.
5. **Given** no run yet, or a run that failed, **Then** the Results tab says there are no results, and Simulate and Stop work as before.
6. **Given** a new run, **Then** the list is rebuilt from its results and keeps the designer's choice when that result still exists, as the drop-down did.

---

### User Story 2 - The plot pane keeps only the oscilloscope (Priority: P1)

The plot pane no longer has the results drop-down. Its header holds only what concerns plotting: signals, math, view, cursors, measurements, export. When the result chosen is an operating point, which has no plot, the pane has nothing to show and gives its space to the schematic. When a plot is chosen, the pane returns to the size the designer gave it.

**Why this priority**: it is the stated reason of the change; without it the selector would exist in two places.

**Independent Test**: run a circuit with `.tran` and `.op`; check that the plot pane has no drop-down; choose the operating point and check the pane is gone and the schematic uses its height; choose the plot and check the pane returns at its former size.

**Acceptance Scenarios**:

1. **Given** any run, **Then** the plot pane has no results drop-down.
2. **Given** the operating point chosen, **Then** no empty band of the plot pane remains, and the Operating Point tab shows the table.
3. **Given** the designer then chooses a plot in the list, **Then** the pane returns at the size the designer last gave it, with the oscilloscope controls as before.
4. **Given** a plot chosen, **Then** every oscilloscope control behaves as before this change.

---

### User Story 3 - The list has a tab of its own beside Simulation (Priority: P2)

The list does not share a tab with the log, so a long log keeps all its room and a long list keeps all of its own. Both are one click away in the same strip.

**Why this priority**: it completes the grouping that the request describes, but the first two stories already deliver the behavior.

**Independent Test**: run a circuit, open the Results tab and choose among its results; open Simulation and read the log with all its room.

**Acceptance Scenarios**:

1. **Given** the bottom panel, **Then** its tabs are Simulation, Results, Operating Point and Compiler, in that order, the Simulation tab has no list, and the Results tab has only the list.
2. **Given** a run that produces an operating point, **Then** the existing behavior of opening the Operating Point tab by itself still applies, and the list in the Results tab marks the operating point as shown.

---

### Edge Cases

- A run produces several plots of the same kind (for example two sweeps): each is listed by its own name, in the order the run produced them.
- The bottom panel is retracted when a run ends: it is not forced open (as for the operating point today); the choice made before the run is kept when still possible.
- The panel is very small: the list scrolls, and the arrow that retracts the panel stays in view even when the tabs do not all fit.
- A result chosen disappears in a new run: the first result is shown, as the drop-down did.
- A long result name: it is shortened with the full name on hover.
- The chosen result changes while the Operating Point tab is open on a plot choice: the tab keeps its state and is disabled again when there is no operating point.

## Requirements *(mandatory)*

### Functional Requirements

- **FR-001**: The Simulation tab of the bottom panel MUST list every result of the last run by name, in the order the run produced them, and MUST mark the one shown.
- **FR-002**: Clicking an entry of the list MUST make that result the one shown, with the same effects the old drop-down had (view reset for a plot, selection of the Operating Point tab for an operating point).
- **FR-003**: The plot pane MUST NOT have the results drop-down, nor any other control that chooses the result.
- **FR-004**: While the result shown is an operating point, the plot pane MUST NOT take space, and MUST return at the size the designer gave when a plot is chosen; the operating point MUST NOT change that size.
- **FR-005**: The list MUST be rebuilt after every run, MUST keep the choice when that result still exists, and MUST fall back to the first result otherwise.
- **FR-006**: A run with a single result MUST still list it.
- **FR-007**: With no results the Results tab MUST say so; Simulate, Stop, the status line and the log of the Simulation tab are not affected.
- **FR-008**: The list MUST stay usable in a small panel: it scrolls, and the panel's retract arrow stays in view.
- **FR-009**: The probes, the cursors, the measurements, the export and the meters MUST keep working on the result shown, whichever way it was chosen.
- **FR-010**: Everything else of the Simulation, Operating Point and Compiler tabs MUST behave as before, the Simulation tab without the list.

### Key Entities

- **Result**: one output of a run, with a name and a kind (operating point or a plot); the list shows one entry per result.
- **Result shown**: the single result the designer chose; it decides whether the plot pane or the Operating Point table is the thing to look at.

## Success Criteria *(mandatory)*

### Measurable Outcomes

- **SC-001**: After a run with two or more results, the designer switches between them with one click, without leaving the bottom panel.
- **SC-002**: The plot pane header has no control that is not about the oscilloscope.
- **SC-003**: With an operating point chosen, no part of the window is an empty plot area; the schematic gains the pane's former height.
- **SC-004**: Every acceptance scenario of the oscilloscope that worked before this change still passes without change.
- **SC-005**: In a panel of the minimum height, the first result of a list of ten is in view and the list scrolls to the rest.

## Assumptions

- "Simulation types" means the results of a run (operating point, transient, AC, DC sweep and so on) that the old drop-down lists; no new analysis kinds are added.
- The list goes in a new **Results** tab placed after Simulation (maintainer's decision, 2026-12-12), so that it does not take room from the log.
- The result chosen is still one at a time; showing two results together is out of scope.
- When the operating point is chosen, the plot pane is hidden rather than kept as an empty bar, because without the selector it has nothing to hold. The designer's size for it is remembered.
- The Compiler tab is untouched by this feature.
- The designer's choice of result is not saved in the file; it is chosen again after a run, as today.
