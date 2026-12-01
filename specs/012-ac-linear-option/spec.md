# Feature Specification: Linear Option and Compact View List for AC Results

**Feature Branch**: `feature/linear-option-for-bode`

**Created**: 2026-11-30

**Status**: Draft

**Input**: User description: "Missing linear option in AC simulation. Change buttons to list box to
take less space."

## Context

The plot pane shows the result of an AC analysis in one of three ways, chosen with three buttons in
its header: **dB** (magnitude in decibels), **Phase** (in degrees) and **Both**. A designer who
wants to read a magnitude as it is, such as an output amplitude in volts or the gain of a filter as
a ratio, has no way to do so and must convert from decibels by hand. The three buttons also take a
wide part of a header that holds many other controls, as the screenshot supplied with the request
shows.

Terms used below:

- **AC view**: the choice of what the plot pane draws for an AC result.
- **AC view list**: the drop-down list that replaces the three buttons. When closed it takes the
  room of one control and shows the AC view in use.
- **Linear magnitude**: the size of a signal in its own unit (volts, amperes, or no unit for a
  ratio), without conversion to decibels.
- **Linear views**: **Linear**, which draws linear magnitudes, and **Linear + Phase**, which draws
  linear magnitudes and phases.
- **dB + Phase**: the view that draws dB magnitudes and phases, which the **Both** button shows
  today.

## Clarifications

### Session 2026-11-30

- Q: What should be linear? → A: The magnitude (Y axis). The dB, Phase and Both views stay.
- Q: Which views does the list offer? → A: dB, Linear, Phase, Both and Linear + Phase.
- Q: Does the name Both stay? (revises the previous answers) → A: No. It becomes dB + Phase, to be
  more concise next to Linear + Phase. The view itself is unchanged.
- Q: How far from its neighbors does the list stand? (after implementation) → A: As far as the
  other buttons stand from each other, before and after it.

## User Scenarios & Testing *(mandatory)*

### User Story 1 - Read magnitudes on a linear scale (Priority: P1)

A designer simulates a filter and wants to see the output amplitude and the gain as plain values,
to compare them with a hand calculation or a data sheet. They choose a linear view and read the
values from the plot and the cursors.

**Why this priority**: This is the missing capability. Without it the values cannot be seen at all.

**Independent Test**: Simulate a circuit with a known response, choose a linear view, and compare
the values read from the plot with the expected magnitudes.

**Acceptance Scenarios**:

1. **Given** an AC result in the dB view, **When** the designer chooses **Linear**, **Then**
   each shown signal is drawn as its linear magnitude, and the Y axis names the signal's unit.
2. **Given** a signal whose value at one frequency is 20 dB, **When** **Linear** is chosen,
   **Then** the cursor at that frequency reads 10 in the signal's unit.
3. **Given** a voltage and a current shown in the **Linear** view, **When** the plot is drawn, **Then**
   each has an axis with its own unit, as signals of different units already do.
4. **Given** a math signal that is a ratio, such as `v(out)/v(in)`, **When** **Linear** is
   chosen, **Then** it is drawn as a gain without a unit.
5. **Given** the **Linear** view, **When** the designer exports the data, **Then** the file holds the
   linear magnitudes, and each column heading says that it is a magnitude and names its unit.
6. **Given** an AC result, **When** the designer chooses **Linear + Phase**, **Then** the linear
   magnitude and the phase of each shown signal are drawn, each on an axis with its unit, and an
   export holds both.

---

### User Story 2 - Choose the view from a compact list (Priority: P2)

The designer picks the AC view from a single drop-down list in the plot header, where the three
buttons were. The header has more room for its other controls.

**Why this priority**: It saves space and gives the new view a place, but the views that exist today
remain usable without it.

**Independent Test**: Open the list for an AC result, choose each entry in turn, and check that the
plot changes accordingly and that the closed list names the chosen view.

**Acceptance Scenarios**:

1. **Given** an AC result, **When** the plot pane is shown, **Then** the header holds one AC view
   list, showing the view in use, and no separate view buttons.
2. **Given** the AC view list, **When** the designer opens it, **Then** every available view is
   offered, the one in use is marked, and choosing one closes the list and redraws the plot.
3. **Given** the open list, **When** the designer clicks outside it or presses `Escape`, **Then**
   it closes and the view is unchanged.
4. **Given** a result that is not from an AC analysis, **When** the plot pane is shown, **Then** no
   AC view list appears.
5. **Given** an AC result, **When** the header is shown, **Then** the gap before and after the AC
   view list is the same as the gap between the buttons beside it.

### Edge Cases

- A magnitude of zero is drawn at zero in a linear view.
- Magnitudes that span many orders of magnitude are drawn truthfully in a linear view, although
  small values lie close to zero; zooming the Y axis shows them.
- The width of the closed list changes little or not at all between views, so that the controls
  after it do not jump when the view changes.
- In **Linear + Phase** with voltages and currents shown, there are three units. They share the
  Y axes, and stacked plots separate them, by the rules that apply today.
- Changing the view keeps the selected signals, their colors, the frequency range on show and the X
  cursors. The Y axes fit the new values. A Y cursor whose unit is no longer on show is removed, as
  today.
- Measurements made on the traces of one view behave on a change to or from a linear view as they
  do today on a change between dB and Phase.
- A plot header too narrow for all controls wraps, as today, with the list kept whole.

## Requirements *(mandatory)*

### Functional Requirements

- **FR-001**: For an AC result, users MUST be able to see the linear magnitude of every shown
  signal, alone or together with its phase.
- **FR-002**: A linear magnitude MUST be shown in the unit of its signal, and signals of different
  units MUST share the Y axes by the rules that apply today.
- **FR-003**: Legends, readouts and measurement rows MUST make a linear magnitude trace
  distinguishable from the dB and phase traces of the same signal.
- **FR-004**: The three view buttons MUST be replaced by one AC view list that, when closed, takes
  less width than the three buttons did and shows the view in use.
- **FR-005**: The AC view list MUST offer exactly these views, in this order: dB, Linear, Phase,
  dB + Phase, Linear + Phase.
- **FR-006**: The views dB, Phase and dB + Phase MUST draw the same traces, values and
  measurements as the dB, Phase and Both views do today.
- **FR-007**: The dB view MUST remain the view shown when the application starts. A chosen view
  MUST stay in use across new simulation runs until the application is closed.
- **FR-008**: Cursors, markers, minimum and maximum style measurements, stacked plots, image export
  and data export MUST work in the linear views as in the other views.
- **FR-009**: Measurements of a frequency response, such as bandwidth and cutoff frequencies, MUST
  continue to be offered on dB traces only.
- **FR-010**: The user manual MUST describe the linear views and the AC view list, with current
  illustrations and text alternatives.
- **FR-011**: The AC view list MUST be spaced like the buttons of the header, with no separator
  line before or after it.

### Key Entities

- **AC view**: which quantities of an AC result are drawn; one of the entries of the AC view list.
- **Trace**: one drawn quantity of one signal, with a name that tells the quantity, and a unit.

## Success Criteria *(mandatory)*

### Measurable Outcomes

- **SC-001**: A user reads the linear magnitude of a signal at a given frequency with no hand
  calculation, in at most two actions to choose the view and then a cursor.
- **SC-002**: Linear magnitudes read from the plot agree with the expected values of a circuit with
  a known response within 0.1 %.
- **SC-003**: The closed AC view list takes less width than the three buttons took, whichever view
  it shows.
- **SC-004**: Every view is reached in two actions from any other view.
- **SC-005**: While the user opens the list, changes the view and moves around a demanding AC
  result, the application stays smooth at 60 frames per second.

## Assumptions

- "List box" means a drop-down list, like the analysis selector in the same header, because a list
  that is always open would take more room than the buttons.
- The frequency axis stays logarithmic, and the sweep that the analysis command asks for is not
  changed by this feature.
- Only the way AC results are shown changes: the simulation, the netlist and saved files do not.
- The AC view is not saved in the circuit file or in the settings.
- New frequency response measurements that work on linear magnitudes are out of scope.
- The spectrum of a transient result already has its own controls and is not changed.
