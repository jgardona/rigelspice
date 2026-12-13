# Feature Specification: New Plot Button in Signal List

**Feature Branch**: `enhancement/move-new-plot`

**Created**: 2026-12-13

**Status**: Draft

**Input**: User description: "Move the option new plot to a new button with label "New plot" in the same line with "Show listed", "Hide all""

## User Scenarios & Testing *(mandatory)*

### User Story 1 - Create a new plot from the signal list's action row (Priority: P1)

Today, "New plot" is hidden two levels deep: the user opens the signal list, opens the plot selector of a single signal (the "Main ▸" menu), and picks "New plot" from that menu. The user wants it as a visible button in the action row at the top of the signal list, next to "Show listed" and "Hide all", so that creating a stacked plot is one click.

**Why this priority**: This is the whole request. It makes plot creation discoverable and groups it with the other list-wide actions.

**Independent Test**: Open the signal list with at least one displayed signal, click the "New plot" button in the action row, and confirm a new plot appears that is empty, ready to receive signals from each signal's plot selector.

**Acceptance Scenarios**:

1. **Given** the signal list is open, **When** the user looks at the action row, **Then** a button labelled "New plot" appears on the same line as "Show listed" and "Hide all".
2. **Given** a free plot slot exists, **When** the user clicks "New plot", **Then** an empty new plot is added and appears in every signal's plot selector.
3. **Given** no further plot can be added (all plot slots in use), **When** the user looks at the button, **Then** it is disabled and says why on hover.
4. **Given** an empty new plot exists, **When** the user sends a signal to it from that signal's plot selector, **Then** the signal is shown there.

---

### User Story 2 - Per-signal plot selector no longer offers "New plot" (Priority: P2)

Since the option moved, the per-signal plot selector lists only existing plots (Main and any stacked plots). Users can still move one signal between existing plots from there.

**Why this priority**: Completes the "move"; avoids two ways to do the same thing.

**Independent Test**: Open a signal's plot selector and confirm there is no "New plot" entry, while existing plots remain selectable.

**Acceptance Scenarios**:

1. **Given** the signal list is open, **When** the user opens a signal's plot selector, **Then** it lists only existing plots and no "New plot" entry.
2. **Given** a stacked plot exists, **When** the user picks it in a signal's selector, **Then** the signal moves there as before.

---

### Edge Cases

- A newly created empty plot stays until a signal is sent to it and later leaves; the user can add no further plot while an empty one is waiting [assumption: one empty plot at a time].
- A plot that loses its last signal still disappears, as today.
- The list popup keeps its width; the extra button must not make the action row clip or overflow.
- The button works with the keyboard and is announced as "New plot" to assistive tools.

## Requirements *(mandatory)*

### Functional Requirements

- **FR-001**: The signal list MUST show a "New plot" button on the same line as "Show listed" and "Hide all".
- **FR-002**: Clicking "New plot" MUST add an empty plot that every signal's plot selector then lists.
- **FR-003**: The button MUST be disabled when no further plot can be added, with a hover explanation.
- **FR-004**: The button MUST be disabled while an empty plot already exists.
- **FR-005**: The per-signal plot selector MUST no longer contain a "New plot" entry; it MUST still list and allow choosing existing plots, including empty ones.
- **FR-006**: Existing behaviours (plot removal with its last signal, axis choice, colors, cursors) MUST be unchanged.

### Key Entities

- **Plot**: A stacked plot area holding one or more displayed signals; "Main" is the first.
- **Signal list action row**: The row of list-wide buttons at the top of the signal list.

## Success Criteria *(mandatory)*

### Measurable Outcomes

- **SC-001**: A user can create a new plot in one click from the open signal list (previously three steps), then move signals into it.
- **SC-002**: The "New plot" button is visible without scrolling or opening a submenu whenever the signal list is open.
- **SC-003**: No "New plot" entry remains in any per-signal plot selector.
- **SC-004**: All existing plot placement behaviours keep working (no regressions in existing tests).

## Assumptions

- The button's label is exactly "New plot", placed after "Hide all".
- The new plot starts empty (user decision).
- The maximum number of plots is unchanged; reaching it disables the button.
- Per-signal selectors keep working for moving a signal between existing plots.
- The change is confined to the signal list; other panels are unaffected.
