# Feature Specification: Plot Pane Signal Selector

**Feature Branch**: `feature/use_list_for_nodes`

**Created**: 2026-11-28

**Status**: Draft

**Input**: User description: "As we can in attached Images, the nodes we check to see the waveform are in the scope. When we simulate with a circuit with too many nodes, we will not have space in the scope toolbar. Can we use a list box, or something to enhance and get the things organized?"

## Context

Today the plot pane header shows one check box for every result signal and every math signal, in
the same row as the plot controls. A small circuit (a boost converter) already gives seven check
boxes. A larger circuit gives dozens or hundreds, which wrap onto more and more rows, push the
controls out of sight and take height away from the plot.

Terms used below:

- **Signal**: a result signal (node voltage, branch current or other simulator value) or a math
  signal.
- **Displayed signal**: a signal currently chosen to be drawn.
- **Signal list**: the new list from which displayed signals are chosen.
- **Header**: the row of controls above the plot.

## Clarifications

### Session 2026-11-28

- Q: How should trace colors be chosen so that signals in the plot do not repeat? → A: Use a
  palette of 10 colors.
- Q: When is one of the 10 colors assigned to a signal? → A: When the signal is displayed: it takes
  the first color not used by another displayed signal and keeps it while displayed, also after a
  new simulation. Above 10 displayed signals colors repeat. Only displayed signals show a color in
  the list.

## User Scenarios & Testing *(mandatory)*

### User Story 1 - Choose signals from a list instead of the header (Priority: P1)

The designer opens one **Signals** control in the header and gets a scrollable list of all signals,
each with a check box; displayed signals also show their trace color. Checking and unchecking
entries shows and hides traces.
The header stays the same size however many signals the circuit has.

**Why this priority**: it removes the problem. The header no longer grows with the circuit, and the
plot keeps its height.

**Independent Test**: simulate a circuit with 7 signals and one with 100, compare the header
height, and show and hide signals through the list.

**Acceptance Scenarios**:

1. **Given** simulation results with many signals, **When** the plot pane is shown, **Then** the
   header contains a single **Signals** control instead of one check box per signal, and the control
   shows how many signals are displayed out of how many exist.
2. **Given** the signal list is closed, **When** the user opens **Signals**, **Then** every signal
   is listed with its name and a check box that reflects whether it is displayed, and every
   displayed signal also shows the color of its trace.
3. **Given** the list is open, **When** the user checks several signals one after another, **Then**
   each trace appears at once and the list stays open.
4. **Given** the list is open, **When** the user clicks outside it, presses Escape or activates
   **Signals** again, **Then** it closes and the choice is kept.
5. **Given** more signals than fit in the window, **When** the list is open, **Then** it scrolls and
   stays inside the window.
6. **Given** displayed signals, **When** a new simulation completes, **Then** signals that still
   exist stay displayed.
7. **Given** only a keyboard, **When** the user reaches **Signals**, opens it, moves to an entry,
   toggles it and presses Escape, **Then** the trace changes and the list closes.
8. **Given** up to 10 displayed signals in a result with any number of signals, **When** the plot is
   shown, **Then** no two of them have the same color.
9. **Given** several displayed signals, **When** the user hides one or shows another, **Then** the
   signals that stay displayed keep their colors.

---

### User Story 2 - Find a signal by typing part of its name (Priority: P2)

The designer types a few characters and the list shows only the signals whose names contain them.

**Why this priority**: with a long list, scrolling to find one node is slow and error prone.

**Independent Test**: in a result with 200 signals, type part of one name and display that signal.

**Acceptance Scenarios**:

1. **Given** the list is opened, **When** the user starts typing, **Then** the text goes into a
   filter field and the list shows only matching signals, ignoring letter case.
2. **Given** a filter that matches nothing, **When** the list is shown, **Then** it says that no
   signal matches.
3. **Given** a filtered list, **When** the user clears the filter, **Then** all signals are listed
   again, and the displayed signals are the same as before.
4. **Given** a displayed signal hidden by the filter, **When** the filter is active, **Then** the
   signal stays displayed.

---

### User Story 3 - Keep long lists organized and change many signals at once (Priority: P3)

The list is arranged in groups (voltages, currents, other values, math signals) in a predictable
order, and the designer can display everything listed, hide everything, or look at one signal alone.

**Why this priority**: it speeds up work on large circuits but is not needed to solve the space
problem.

**Independent Test**: with a mixed result, check the grouping and order, then use each bulk action
and compare the displayed signals.

**Acceptance Scenarios**:

1. **Given** results with voltages, currents and math signals, **When** the list is open, **Then**
   each kind appears under its own heading, and only headings with entries are shown.
2. **Given** nodes `v(n2)` and `v(n10)`, **When** the list is open, **Then** `v(n2)` comes before
   `v(n10)`.
3. **Given** a filtered list, **When** the user chooses **Show listed**, **Then** every listed
   signal is displayed and signals hidden by the filter are unchanged.
4. **Given** displayed signals, **When** the user chooses **Hide all**, **Then** no signal is
   displayed, including those hidden by the filter.
5. **Given** several displayed signals, **When** the user chooses **Only** on one entry, **Then**
   that signal alone is displayed.

### Edge Cases

- Operating-point results: they are shown as a table, so no **Signals** control appears (as today).
- Results with several plots: the list holds the signals of the plot chosen in the plot selector.
- A math signal whose source signals are missing: it is listed as `<name> (unavailable)`, as today.
- A math signal added while the list is closed: it is in the list the next time it opens.
- Very long signal names: the list widens up to the window width; a name that still does not fit is
  shortened and shown in full when the pointer rests on it.
- A narrow or short plot pane: the list opens over the schematic if needed and stays inside the
  window.
- No displayed signal: the control shows `0` displayed, and the plot is empty.
- A new simulation while the list is open: the list shows the new signals.
- AC results: one entry per signal; the dB and phase choice applies to it as today.
- Spectrum view: the same **Signals** control chooses the signals, and each signal has the same
  color as in the waveform view.
- More than 10 displayed signals: colors repeat, as evenly as possible.
- A math signal that is displayed but unavailable keeps its color. Editing or renaming a math signal
  keeps its color.
- A displayed signal that no longer exists after a new simulation frees its color.

## Requirements *(mandatory)*

### Functional Requirements

Header and list:

- **FR-001**: The header MUST offer signal selection through a single **Signals** control. It MUST
  NOT show one control per signal. This replaces the check boxes of item 1 of the 003 plot pane
  header.
- **FR-002**: The **Signals** control MUST show the number of displayed signals and the number of
  signals available.
- **FR-003**: Activating the control MUST open a list of all signals of the shown plot, result
  signals and math signals, each with its name and its displayed state, plus its trace color when
  it is displayed.
- **FR-004**: Changing an entry MUST show or hide the trace immediately, and the list MUST stay open
  until the user closes it (outside click, Escape, or the control again).
- **FR-005**: The list MUST scroll when its entries do not fit and MUST stay inside the application
  window at every pane dock position.

Finding signals:

- **FR-006**: The list MUST have a filter field that receives keyboard input when the list opens and
  restricts the entries to names containing the typed text, ignoring letter case.
- **FR-007**: The filter MUST NOT change which signals are displayed, and MUST be empty each time
  the list is opened.
- **FR-008**: When no signal matches, the list MUST say so.

Organization and bulk actions:

- **FR-009**: Entries MUST be grouped as **Voltages**, **Currents**, **Other** and **Math**, in that
  order, omitting empty groups.
- **FR-010**: Within a group, entries MUST be ordered by name, with numbers inside names compared by
  value. Math signals MUST keep the order in which they were defined.
- **FR-011**: The list MUST offer **Show listed**, which displays every signal that passes the
  filter and leaves the others unchanged, and **Hide all**, which hides every signal.
- **FR-012**: Each entry MUST offer **Only**, which displays that signal and hides all others.

Colors:

- **FR-013**: A signal MUST receive its color when it becomes displayed: the first palette color
  that no other displayed signal uses. When all 10 are in use, it MUST receive the color used by the
  fewest displayed signals, the first in palette order among equals. When several signals become
  displayed in one action, they receive colors in list order.
- **FR-017**: Trace colors MUST come from a palette of 10 colors that are all clearly
  distinguishable from each other and readable on the plot background in every application theme.
- **FR-018**: A signal MUST keep its color as long as it stays displayed, whatever happens to other
  signals, the filter, the shown view or the simulation results. A signal that is hidden and shown
  again receives a color anew.
- **FR-019**: A signal's color MUST be the same in the signal list, the plot, the legend, the
  spectrum view and exported images.

Behavior kept from today:

- **FR-014**: The rules for which signals are displayed after a new simulation MUST stay as today:
  displayed signals that still exist remain displayed, and when none remains, the first voltage is
  displayed.
- **FR-015**: Showing or hiding signals MUST affect axes, zoom, cursors, measurements, spectrum and
  export as it does today.
- **FR-016**: The list, its filter field, its entries and its actions MUST be usable with the
  keyboard alone and MUST have accessible names.

### Key Entities

- **Signal entry**: one line of the signal list: signal name, kind (voltage, current, other, math),
  displayed state, availability and, when displayed, trace color.
- **Signal selection**: the set of displayed signals, each with its trace color, kept across
  simulation runs during a session.

## Success Criteria *(mandatory)*

### Measurable Outcomes

- **SC-001**: In a window 1280 points wide, the header has the same height with 5 signals and with
  500 signals.
- **SC-002**: In a result with 200 signals, a user displays a signal whose name they know in at most
  three actions (open the list, type part of the name, check it) and in under 10 seconds.
- **SC-003**: With 1,000 signals, opening the list, scrolling it and filtering it each respond
  within 100 milliseconds.
- **SC-004**: Every signal that could be displayed before this change can still be displayed.
- **SC-005**: From 20 displayed signals, a user reaches a view of one chosen signal alone with one
  action once the list is open.
- **SC-006**: With 10 or fewer signals displayed, shown and hidden in any order, no color is used
  twice.

## Assumptions

- The list opens on demand from the header and floats over the pane. A permanently visible side list
  is not part of this feature, so that the plot keeps its width.
- The list is used for circuits of every size; there is no separate check box row for small ones.
- The plot legend already names the displayed signals with their colors, so no further summary of
  the selection is needed in the header.
- As today, the selection lasts until the application closes and is not saved in the circuit file.
- Math signals are still created, edited and removed in the **Math…** dialog.
- The plot selector and all other header controls are unchanged.
- The 10-color palette replaces the current one of 8 colors, in which a color followed from the
  signal's position. User-chosen colors and other trace marks, such as dashed lines, are out of
  scope.
- Choosing signals by clicking nodes or components on the schematic is out of scope.
- Showing and hiding signals resets the view as it does today.
