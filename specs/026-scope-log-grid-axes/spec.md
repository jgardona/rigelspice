# Feature Specification: Oscilloscope Log Grid, Signal Axis Choice, Stable Cursors

**Feature Branch**: `enhancement/making-oscope-better`

**Created**: 2026-12-08

**Status**: Draft

**Input**: User description: "We will enhance oscilloscope in many ways. 1. With a logarithmic scale the grid is uniform (attached image); make it like Qucs-S, with a grid made for a logarithmic scale. 2. We must be able to choose the axis of a signal: a Left/Right choice in the signal list, or a better idea. 3. When using cursors it is hard to put them on the edge of lines, because the graphic adjusts the horizontal or vertical zoom depending on the cursor kind (x or y). Show me some mockups."

Mockups for items 2 and 3 (and the plot choice) are in [mockups.md](mockups.md).

## User Scenarios & Testing *(mandatory)*

### User Story 1 - Logarithmic grid that follows the decades (Priority: P1)

A designer plots an AC result with a logarithmic frequency axis. The grid shows a strong line at each decade (1 Hz, 10 Hz, 100 Hz, ...) and lighter lines at 2 to 9 inside each decade, which get closer together towards the next decade, as in Qucs-S. Today the minor lines are evenly spaced, so they do not match the scale and the eye cannot read frequencies from the grid.

**Why this priority**: it is the most visible defect and affects every AC, spectrum and log-sweep plot.

**Independent Test**: run an AC analysis, show the plot with a logarithmic X axis, and check that the minor lines sit at 2×, 3×, ... 9× of each decade.

**Acceptance Scenarios**:

1. **Given** a plot with a logarithmic X axis spanning several decades, **When** it is shown, **Then** a major grid line is drawn at every decade and minor lines at 2 to 9 times the decade, with the spacing between minor lines shrinking toward the next decade.
2. **Given** the same plot, **When** the user zooms in until less than one decade is visible, **Then** the minor lines remain at the 1–9 positions and tick labels stay readable, without overlapping.
3. **Given** the same plot, **When** the user zooms out to many decades (for example 1 Hz to 1 GHz), **Then** the minor lines that would crowd together are dropped, and the decade lines remain.
4. **Given** a logarithmic Y axis (when the plot has one), **When** it is shown, **Then** the same decade grid applies to it.
5. **Given** a linear axis, **When** it is shown, **Then** its grid does not change.
6. **Given** the grid is shown, **When** the user inspects the decade lines, **Then** each major line is visibly stronger than the minor lines, and the data trace stays the most prominent element.

---

### User Story 2 - Choose the axis of each signal (Priority: P1)

A designer wants to compare signals that today share an axis or are split by unit alone. In the signal list, each signal that is shown has a small Left/Right control. Choosing Right puts the signal on the right vertical axis of its plot; choosing Left puts it on the left one. An axis shows one unit only: a side that already holds signals of another unit is not offered for the choice, and the tip beside it says to move the signal to its own stacked plot (User Story 3).

**Why this priority**: today the axis comes only from the unit; the user cannot, for example, put two voltages of very different size on separate axes.

**Independent Test**: plot two voltages of very different amplitude, set one to Right, and check that each fills its own axis and the right axis appears with a label.

**Acceptance Scenarios**:

1. **Given** a signal in the list, **When** the user sets it to Right, **Then** it is drawn against the right axis, the right axis appears if it was hidden, and the signal's colour marker still matches its trace.
2. **Given** signals on both axes, **When** the user sets the last signal on the right axis back to Left, **Then** the right axis disappears.
3. **Given** a voltage on the left axis and a current on the right axis, **When** the user looks at the Right choice of another voltage, **Then** it is disabled with a tip that names the unit already on that axis and suggests a stacked plot; the same holds for the left side.
4. **Given** signals the user never assigned, **When** the plot is shown, **Then** they use the same default axes as before this feature (by unit), so existing behaviour is unchanged until the user chooses.
5. **Given** an assigned axis, **When** the signal is hidden and shown again, or the simulation is run again with the same signal, **Then** the choice is kept.
6. **Given** cursors and measurements, **When** a signal is moved to another axis, **Then** Y cursor readouts and measurements stay correct for the axis they are read on.
7. **Given** a narrow signal row, **When** the control is shown, **Then** it does not hide the signal name or the *Only* button.

---

### User Story 3 - Stack a signal in its own plot, and bring it back (Priority: P1)

A designer sends a signal to a stacked plot under the main one, as in QSPICE, to see it with its own axes: a plot has a left and a right axis, and each axis follows User Story 2. The signal list lets the user choose the plot of each signal: the main plot, an existing stacked plot, or a new one. Sending the signal back to the main plot returns it where it was, and a plot with no signals goes away.

**Why this priority**: it is the way to show signals of different units, or very different sizes, together once an axis takes one unit.

**Independent Test**: plot a voltage and a current, send the current to a new plot, check that it appears below with its axes, then send it back and check that the plot is gone.

**Acceptance Scenarios**:

1. **Given** a signal, **When** the user chooses *New plot* for it, **Then** a plot is added below the others, sharing the X axis, zoom and X cursors, and the signal is drawn there on its left axis.
2. **Given** a stacked plot, **When** the user sets one of its signals to Right, **Then** that plot shows a right axis, with the rules of User Story 2.
3. **Given** a stacked plot with signals of one unit on its left axis, **When** the user offers a signal of another unit for that axis, **Then** the choice is disabled with the tip of User Story 2.
4. **Given** a stacked plot, **When** the user sends its last signal to another plot or hides it, **Then** the plot is removed, and when the signal is shown again it returns to the plot the user chose, which is created again if needed.
5. **Given** several plots, **When** the user sends a signal to the main plot, **Then** it takes the side it had there before, or the default side by unit when it had none.
6. **Given** the existing stacked layout switch (one plot per unit), **When** the user uses it, **Then** it still shows one plot per unit for signals the user has not placed, and the placed ones stay where the user put them.
7. **Given** Y cursors, **When** a signal moves between plots, **Then** each Y cursor stays in the plot where it was placed and is removed only when that plot goes away (as in 003 FR-024).
8. **Given** a choice of plot, **When** the signal is hidden and shown again or the simulation is run again, **Then** the choice is kept.

---

### User Story 4 - Cursors that do not move the view (Priority: P1)

A designer places and drags a cursor to the edge of a line, such as the first or last sample of a trace or the top of a peak. The view (X and Y ranges) stays exactly as it is while a cursor is placed or dragged, so the target does not move under the pointer. The cursor can be placed on any point inside the plot, including the edge of the data and the edge of the visible area.

**Why this priority**: today the view changes with the kind of cursor (X or Y) while the user works, so an edge point cannot be reached; this makes cursors unreliable for the measurements they exist for.

**Independent Test**: show a trace, note the axis ranges, place and drag an X cursor and a Y cursor to the first sample, the last sample and the maximum, and check that the ranges are identical before and after.

**Acceptance Scenarios**:

1. **Given** a plot with a given view, **When** the user places or drags an X cursor, **Then** neither the X nor the Y range changes.
2. **Given** the same plot, **When** the user places or drags a Y cursor, **Then** neither range changes.
3. **Given** a trace whose first sample lies at the left edge of the data, **When** the user drags an X cursor there, **Then** it can be placed on that sample, and the same holds for the last sample and for the extreme values with Y cursors.
4. **Given** a cursor dragged past the visible area, **When** the pointer is released, **Then** the cursor rests at the edge of the visible area and the view does not change.
5. **Given** the user has zoomed or panned deliberately, **When** they then use a cursor, **Then** the chosen zoom is kept; only an explicit reset (existing zoom-to-fit action) changes it.
6. **Given** the reset action, **When** the user uses it, **Then** it works as before.

---

### Edge Cases

- Logarithmic axis with a range inside a single decade, or a range that does not start on a decade.
- Axis range that includes zero or negative numbers while a log scale is requested (log scale is not defined; existing behaviour for this case is kept).
- Every signal of a plot set to Right: they are shown on the left axis, since an axis is never left empty and a plot needs one.
- A signal whose unit differs from the one on an axis: that axis is not offered to it; the user stacks the signal.
- The signal moved to another plot while a Y cursor of its old plot is placed: the cursor stays with the plot, which may then show other signals.
- Many stacked plots: each keeps a minimum height and the pane scrolls rather than squeezing them to nothing.
- The automatic placement of 003 (voltages left, other units sharing the right axis) is kept for signals the user has not placed.
- A cursor placed on a trace edge when the signal is later moved to the other axis.
- Very narrow or very short plot area: grid lines drop out before labels overlap.
- A log plot with very few points or a single point.

## Requirements *(mandatory)*

### Functional Requirements

- **FR-001**: On a logarithmic axis, the system MUST draw a major grid line at every power of ten and minor lines at 2 to 9 times each power of ten, in the visible range.
- **FR-002**: Major grid lines MUST be visibly stronger than minor lines, and both MUST remain weaker than the data traces.
- **FR-003**: When minor lines would be closer together than a readable minimum on screen, the system MUST draw only the lines that fit (the decade lines last to go).
- **FR-004**: Tick labels on a logarithmic axis MUST stay at the decades and MUST NOT overlap; when zoomed into less than a decade, labels MUST be given at the minor positions that fit.
- **FR-005**: Linear axes MUST keep their present grid.
- **FR-006**: Each signal that is shown MUST have a control to choose the Left or Right vertical axis of its plot, in the signal list.
- **FR-007**: A signal the user has not placed MUST be placed as it is today (by unit). A choice by the user MUST override that placement.
- **FR-008**: An axis MUST hold one unit only when the user places signals. A choice that would put a signal on an axis that holds another unit MUST NOT be offered (disabled, with a tip that names the unit and suggests a stacked plot).
- **FR-008a**: A right axis MUST appear only when at least one signal is on it, and MUST be labelled with its unit; the same holds for the left axis.
- **FR-009**: Each axis MUST rescale to the signals on it. Y cursor values, differences and measurements MUST use the axis a value is read on (003 FR-007, FR-007b).
- **FR-010**: A user's choices of axis and of plot MUST be kept while the signal is hidden and shown again, and across simulation runs, for as long as the signal exists.
- **FR-011**: The controls MUST NOT hide the signal name, colour marker, check box or *Only* button, and MUST be usable by mouse and keyboard.
- **FR-011a**: Each signal MUST have a control to choose its plot: the main plot, an existing stacked plot or a new one. Sending a signal to a plot MUST NOT change its colour.
- **FR-011b**: Every plot, main or stacked, MUST accept a left and a right axis under FR-006 to FR-009. Stacked plots MUST share the X axis, zoom and X cursors (003 FR-024).
- **FR-011c**: A stacked plot MUST be removed when it has no signal to show, and MUST be created again when a signal placed in it is shown again.
- **FR-011d**: The layout switch of 003 (one plot per unit) MUST keep working for signals the user has not placed.
- **FR-012**: Placing or dragging a cursor, of either kind, MUST NOT change the X or the Y range of the view.
- **FR-013**: A cursor MUST be able to rest on any point in the visible area, including the first and last sample of a trace and the extreme values of a signal.
- **FR-014**: Only an explicit user action (zoom, pan, reset) MAY change the view; a cursor action MUST never do so, and a deliberate zoom MUST be kept while cursors are used.
- **FR-015**: The three changes MUST work together: a log grid, signals on either axis, and cursors, in one plot, in the stacked view, and for spectrum plots.

### Key Entities

- **Placement**: for each signal, the plot it is in (main, a stacked plot, or "automatic") and the vertical axis it uses there (Left, Right, or "automatic by unit"). Remembered per signal for the life of the result and its re-runs.
- **Plot**: the main plot or a stacked one; it has a left and a right axis, each with one unit.
- **Logarithmic grid**: the set of major (decade) and minor (2–9) lines and the labels for a logarithmic axis, derived from the visible range and the plot size.
- **View range**: the visible X and Y ranges of a plot; changed only by zoom, pan and reset.

## Success Criteria *(mandatory)*

### Measurable Outcomes

- **SC-001**: On a 1 Hz–1 GHz AC plot, every decade shows its grid lines at 1–9 positions that match the scale to within one pixel, and users can read a frequency within 10 % from the grid alone.
- **SC-002**: In a visual comparison with the same plot in Qucs-S, a reviewer finds the grid structure (major and minor lines) to be the same.
- **SC-003**: A user can move any signal to the other axis in 2 clicks or fewer, and the plot updates immediately.
- **SC-004**: With two signals of amplitudes that differ by 1000×, putting them on separate axes makes each use at least half the plot height.
- **SC-004a**: A user can send a signal to a new plot and back in 3 clicks or fewer each way, and the plot count follows at once.
- **SC-005**: In 100 % of cursor placements and drags in testing, the X and Y ranges are the same before and after.
- **SC-006**: A user places a cursor on the first sample, the last sample and a peak of a trace on the first attempt in at least 9 out of 10 tries.

## Assumptions

- The mockup files show the proposed layout for items 2 and 3 as requested; the choice of the final layout is made in review.
- For items 2 and 3, the proposal is a compact `[ L | R ]` toggle and a plot selector at the end of each checked signal row; it keeps the list layout, needs no dialog and shows the current choice at a glance. A context menu is the alternative.
- Signals that are not assigned keep the existing by-unit placement, so no stored project or result needs a change.
- Each plot has two vertical axes (left and right), as in 003 and QSPICE; more axes in one plot are out of scope, since the user stacks a signal instead.
- Rule on units: user choices never create an axis with two units. The automatic placement of 003, where several non-primary units share the right axis, is kept for signals the user has not placed; removing it is a separate decision.
- Item 3 is read as "cursor actions never alter the view"; the exact cause of the present behaviour is for the plan to find.
- The grid change applies to logarithmic axes only, in the main plot and the spectrum plot; export (image) uses the same grid as the screen.
- The English language and the other project principles in the constitution apply.
