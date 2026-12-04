# Feature Specification: Cursor Toggle Buttons

**Feature Branch**: `enhancement/buttons_cursors`

**Created**: 2026-12-04

**Status**: Draft

**Input**: User description: "We must make the buttons x1, x2, y1, and y2 toggle buttons. Today the only way to remove a cursor is Clear cursors, which removes all of them. Press X1, X2, Y1 or Y2 once: it becomes toggled and that cursor is added. Press it again: it is untoggled and only that cursor is removed."

## Clarifications

### Session 2026-12-04

- Q: Does the spectrum view get toggle buttons too? → A: Yes, it behaves as the waveform view, with its own cursors.
- Q: Is dropping the attachment and snapping on removal only for X cursors? → A: Yes, only X cursors can be attached to a signal; Y cursors have no such settings.

## User Scenarios & Testing *(mandatory)*

### User Story 1 - Add and remove one cursor with its button (Priority: P1)

A user reading a plot presses **X1** to add that cursor. When it is no longer needed, they press **X1** again and only that cursor disappears; the other cursors stay where they were put.

**Why this priority**: This is the whole request: removing one cursor without losing the positions of the others.

**Independent Test**: Place all four cursors, move them, press one button, and check that only its cursor is gone.

**Acceptance Scenarios**:

1. **Given** a plot without X1, **When** the user presses X1, **Then** X1 appears on the plot and the button is shown as toggled.
2. **Given** X1 is placed, **When** the user presses X1, **Then** X1 is removed and the button is shown as not toggled.
3. **Given** all four cursors are placed, **When** the user removes any one of them with its button, **Then** the other three keep their positions and settings.
4. **Given** X1 was removed, **When** the user presses X1 again, **Then** it is added at the usual starting position within the visible range.

---

### User Story 2 - Buttons always show which cursors exist (Priority: P2)

A user places or removes cursors by other means, and the buttons still tell the truth, so the next press does what the user expects.

**Why this priority**: A toggle that disagrees with the plot would remove a cursor when the user meant to add one.

**Independent Test**: Place cursors with the keyboard, then use Clear cursors, and watch the four buttons.

**Acceptance Scenarios**:

1. **Given** no cursors, **When** the user places one with its keyboard shortcut, **Then** its button is shown as toggled.
2. **Given** several toggled buttons, **When** the user presses Clear cursors, **Then** all cursors are removed and no button is toggled.
3. **Given** the waveform and spectrum views have different cursors, **When** the user switches views, **Then** the buttons show the cursors of the view on screen.

### Edge Cases

- Only one X cursor, or only one Y cursor, remains: differences and slopes that need both disappear from the readout, and the remaining cursor's values stay.
- Measurements taken between X1 and X2: removing either returns them to the visible range.
- An X cursor attached to a signal is removed: its attachment and snapping go with it, and a newly added one starts unattached. This concerns X1 and X2 only, since Y cursors cannot be attached. The spectrum view has no attaching.
- A Y cursor disappears because its plot is gone: its button becomes untoggled.
- A placed cursor is outside the visible range after zooming or panning: its button stays toggled, and one press removes it; a second press brings it back into view.
- A cursor is removed while it is being dragged: it stays removed.

## Requirements *(mandatory)*

### Functional Requirements

- **FR-001**: The **X1**, **X2**, **Y1** and **Y2** buttons MUST be toggle buttons, visibly distinct between toggled and not toggled in the dark and light themes.
- **FR-002**: A button MUST be toggled exactly when its cursor exists in the view on screen, however the cursor was added or removed.
- **FR-003**: Pressing a button that is not toggled MUST add its cursor at the same starting position the button uses today.
- **FR-004**: Pressing a toggled button MUST remove its cursor only, leaving the positions and settings of the others unchanged.
- **FR-005**: The readout, cursor names on the plot, cursor controls and measurements MUST reflect a removal at once.
- **FR-006**: **Clear cursors** MUST remain and remove all cursors of the view on screen, untoggling all four buttons.
- **FR-007**: The behavior MUST be the same in the waveform view and the spectrum view, each keeping its own cursors.
- **FR-008**: Keyboard shortcuts and dragging MUST work as today: they place and move cursors and never remove them.
- **FR-009**: The hover help of each button MUST say that pressing it adds or removes the cursor, and name its shortcut.

## Success Criteria *(mandatory)*

### Measurable Outcomes

- **SC-001**: A user removes any one cursor with a single click.
- **SC-002**: After removing one cursor, none of the others has moved.
- **SC-003**: A user can tell which of the four cursors exist from the buttons alone.
- **SC-004**: While pressing the buttons on a plot with large results, 95% of frames take at most 16.7 ms.

## Assumptions

- A removed cursor's position is not remembered; adding it again behaves like a first placement.
- The keyboard shortcuts do not become toggles, since pressing one again is how a cursor is moved to the pointer.
- Button labels and their place in the plot header do not change.
- As today, cursors kept for signals that survive a new simulation remain, with their buttons toggled.
- As the constitution requires, the user manual is updated and the icon and thumbnail are reviewed.
