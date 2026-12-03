# Feature Specification: Voltmeter and Ammeter Probes

**Feature Branch**: `feature/meter-probes`

**Created**: 2026-12-02

**Status**: Draft

**Input**: User description: "We will refactor our probing system because it is not effective.
We will modify our current system to do something equal to the Qucs-S probe components. We will
change our button that is a probe to two that look like the attached image. We can put them on the
circuit and plug their pins to measure voltage or current of the circuit. I think the Qucs SPICE
voltage probe uses a 0 V voltage source. For the ammeter I don't know, but we can look in the Qucs-S
source folder. When we select a probe, its wires will shine with a color similar to what we have
implemented today. The values for an op simulation will appear in the rectangle shown below the
meter in the attached image, like **5 V** in bold. When we select a probe in any simulation except
op, no value will appear, the wires will shine as today, and the waveform will appear in the
oscilloscope. When we select or deselect a probe, its waveform strokes will become stronger as
today, and this brings the waveform to the front, as when we select its label in the oscilloscope."

## Context

The Probe tool (specifications 015 and 016) lets the designer click a result after a simulation.
It depends on the last run, its markers are lost when the circuit is closed, and the designer finds
it ineffective. This feature replaces it with two measuring instruments that are parts of the
circuit, as the probes of Qucs-S are: a **Voltmeter** and an **Ammeter**. The designer places them,
wires their pins, simulates, and reads the result on the instrument or in the plot.

Qucs-S reference (constitution, Reference Source):

- `qucs/components/iprobe.cpp` (current probe): two pins, wired in series. It is a 0 V voltage
  source, and the reading is the current of that source. Positive current enters the first pin and
  leaves the second.
- `qucs/components/vprobe.cpp` (voltage probe): two pins, wired across the points to compare. It is
  **not** a 0 V source: it reads the difference between its pins with a controlled source of gain 1,
  and places 100 MΩ between the pins.

Terms used below:

- **Meter**: a Voltmeter or an Ammeter placed on the drawing.
- **Reading**: the signal a meter measures: a voltage difference or a current.
- **Value box**: the rectangle under the circle of a meter.
- **Selected meter**: the one meter that the designer last clicked to select. At most one meter is
  selected at a time.
- **Checked meter**: a meter whose signal is checked in the signal list, so that its trace is
  displayed. Several meters can be checked.

## User Scenarios & Testing *(mandatory)*

### User Story 1 - Measure a voltage with a Voltmeter (Priority: P1)

The designer picks the Voltmeter button, places the instrument, wires its two pins to two points of
the circuit and runs an operating-point (op) simulation. The value box shows the voltage between
the pins in bold.

**Why this priority**: It is the most common measurement and a usable product on its own.

**Independent Test**: Wire a Voltmeter across one resistor of a divider, run op, and compare the
value box with the calculated voltage.

**Acceptance Scenarios**:

1. **Given** the tool bar, **When** the designer chooses the Voltmeter button and clicks the
   drawing, **Then** a Voltmeter with two pins, a circle marked **V** and an empty value box is
   placed.
2. **Given** a wired Voltmeter with 5 V between its pins, **When** an op simulation finishes,
   **Then** the value box shows **5 V** in bold, with no signal name and no `=`.
3. **Given** a Voltmeter with its pins swapped, **When** op finishes, **Then** the value is negative.

---

### User Story 2 - Measure a current with an Ammeter (Priority: P1)

The designer places an Ammeter in series in a branch and runs op. The value box shows the current
through the branch.

**Why this priority**: Requested together with the Voltmeter, and it removes the need to save device
currents by hand.

**Independent Test**: Put an Ammeter in series with a source and a resistor, run op, and compare
with the voltage divided by the resistance.

**Acceptance Scenarios**:

1. **Given** the tool bar, **When** the designer chooses the Ammeter button and clicks the drawing,
   **Then** an Ammeter with two pins, a circle marked **A** and an empty value box is placed.
2. **Given** an Ammeter in series, **When** op finishes, **Then** the value box shows the current
   with its unit in bold.
3. **Given** the same circuit with and without the Ammeter, **When** both are simulated, **Then**
   the voltages and currents of the circuit are the same.

---

### User Story 3 - See what a meter measures (Priority: P2)

Clicking a meter selects it, and clicking it again deselects it. Selecting makes the wires
attached to its pins glow in the color of its reading, as the probed nets do today.

**Why this priority**: It makes a busy circuit readable; readings work without it.

**Independent Test**: Place two meters, click each once and twice, and check which wires glow.

**Acceptance Scenarios**:

1. **Given** several meters, **When** the designer clicks one that is not selected, **Then** it is
   selected, the wires of the nets on both of its pins glow in its color, and no other wire does.
2. **Given** a selected meter, **When** the designer clicks it again, **Then** it is deselected and
   the glow goes away.
3. **Given** a selected meter, **When** the designer clicks another meter, **Then** only the second
   one is selected and glows.
4. **Given** any kind of simulation, or none, **When** a wired meter is selected, **Then** its wires
   glow.

---

### User Story 4 - Read waveforms from meters (Priority: P2)

After a transient, AC, DC sweep or other simulation with a waveform, the value boxes stay empty and
the readings are available in the signal list. Clicking a meter checks its signal there, so that
its trace appears, stronger and in front of the others. Clicking it again unchecks the signal.

**Why this priority**: Needed for every analysis but op; it builds on the meters of P1.

**Independent Test**: Place two meters on an RC circuit, run a transient, click each meter once
and twice, and check the traces and the signal list.

**Acceptance Scenarios**:

1. **Given** a circuit with several wired meters, **When** its first simulation that is not op
   finishes, **Then** every value box is empty, every meter signal is listed and unchecked, and no
   meter trace is displayed.
2. **Given** such a result, **When** the designer clicks a meter, **Then** its signal is checked,
   its trace is drawn stronger and in front of the others, and its wires glow.
3. **Given** a selected meter, **When** the designer clicks it again, **Then** its signal is
   unchecked, its trace is no longer displayed and the glow goes away.
4. **Given** a selected meter, **When** the designer clicks a second meter, **Then** the first
   stays checked with its trace at normal strength, and the second is checked, emphasized and in
   front.
5. **Given** a checked meter that is not selected, **When** the designer clicks it, **Then** it is
   selected and stays checked.
6. **Given** a meter's checked signal, **When** the designer points at its label in the plot,
   **Then** its trace is emphasized and the meter's wires glow while the pointer stays there; the
   selected meter and the checks do not change.
7. **Given** the selected meter, **When** the designer unchecks its signal in the signal list,
   **Then** the meter is deselected.

---

### Edge Cases

- A pin left unconnected: the meter gives no reading, its value box stays empty, and the message of
  the run names the meter. The rest of the circuit still simulates when it can.
- An Ammeter wired across a source or a part: it is a short circuit, as a real ammeter is. A
  simulator failure that results is reported as other failures are.
- The circuit changes after a run: value boxes are emptied until the next run, so that no stale
  value is shown as current.
- No simulation yet, or a failed run: value boxes are empty.
- Rotated or mirrored meters: the letter and the value stay upright and readable.
- A value too long for the box: it is shortened with engineering prefixes so that it fits.
- Both pins on one net: a Voltmeter reads 0 V.
- Two meters on the same points: each keeps its own name, color and trace.
- Another run of the same circuit: checked meters stay checked and unchecked ones stay unchecked.
- Dragging a meter to move it: this is not a click and changes neither selection nor check.
- Checking a meter's signal in the signal list: its trace appears at normal strength; the meter is
  not selected by this alone.
- Several analyses in one result: value boxes follow the plot shown; they are filled only when it
  is an operating point.

## Requirements *(mandatory)*

### Functional Requirements

- **FR-001**: The tool bar MUST offer a **Voltmeter** button and an **Ammeter** button in place of
  the Probe button, each with an icon that follows the attached image.
- **FR-002**: Each meter MUST be drawn as in the attached image: a circle with **V** or **A**, two
  short straight leads ending in pins, like other parts (not the bent leads of the image), and a
  value box under the circle.
- **FR-003**: Each meter MUST show which pin is positive, so that the sign of a reading can be
  understood.
- **FR-004**: Meters MUST behave as circuit components: place, wire, move, rotate, mirror, copy,
  delete, undo and redo.
- **FR-005**: Each meter MUST have a unique name (such as `VM1`, `AM1`) that identifies its trace.
  The designer MUST be able to change it by double-clicking the meter (user, 2026-12-02): any
  letter followed by letters, digits or `_`, unused by other parts and, for a voltmeter, by node
  labels. The signal takes the new name and keeps its check.
- **FR-006**: Meters MUST be saved with the circuit and restored when it is opened.
- **FR-007**: A Voltmeter MUST read the voltage of its positive pin minus that of its negative pin,
  placing 100 MΩ between the pins, as the Qucs-S voltage probe does.
- **FR-008**: An Ammeter MUST read the current from its positive pin to its negative pin without a
  voltage drop, as the Qucs-S current probe does.
- **FR-009**: After an op simulation, each value box MUST show only the value and unit, in bold,
  without the meter having to be selected.
- **FR-010**: In every other analysis, value boxes MUST be empty.
- **FR-011**: A click on a meter MUST select it, and a click on the selected meter MUST deselect
  it. At most one meter is selected. Selecting MUST make the wires of the nets on its pins glow in
  the color of its reading, with the glow used today for probed nets; deselecting MUST remove it.
- **FR-012**: In analyses with a waveform, the reading of a meter MUST be available as a trace named
  after the meter, listed in the signal list. A meter signal MUST be unchecked until the designer checks it, by
  clicking the meter or in the signal list, and its check MUST be kept across later runs.
- **FR-013**: Meters and the signal list MUST stay consistent. Selecting a meter MUST check its
  signal, emphasize its trace and bring it to the front exactly as selecting its label in the plot
  does. Deselecting it by a second click MUST uncheck its signal. Selecting another meter MUST
  leave the previous one checked, without emphasis. Pointing at the label MUST make the meter's wires glow while
  the pointer is there, without changing selection or check; a click on the label keeps its present
  behavior. Unchecking the selected meter's signal MUST deselect it.
- **FR-014**: The Probe tool MUST be removed, together with its shortcut, its single and
  differential modes, its markers, its messages and its **Probed** group.
- **FR-015**: Meter controls and drawings MUST be readable on the dark and light themes.
- **FR-016**: The user manual and its illustrations MUST describe the two meters and no longer
  describe the Probe tool.

### Key Entities

- **Meter**: a circuit component with a kind (voltage or current), a name, two ordered pins, a
  position and orientation.
- **Reading**: the signal of a meter in a result; one value in an op simulation, a trace otherwise.

## Success Criteria *(mandatory)*

### Measurable Outcomes

- **SC-001**: A designer can place, wire and read a meter after op in under 30 seconds.
- **SC-002**: On ten circuits of varied kinds, 100 % of readings match the expected values within
  the simulator's tolerance.
- **SC-003**: Adding an Ammeter changes no other result beyond the simulator's tolerance; adding a
  Voltmeter changes them only by the effect of 100 MΩ.
- **SC-004**: A saved and reopened circuit has 100 % of its meters, with the same names, places and
  wiring.
- **SC-005**: With 20 meters and 40 traces of a thousand samples, selecting and moving meters keeps
  the 95th percentile frame time at most 16.7 ms.

## Assumptions

- The captions "Ammeter" and "Voltmeter" in the image name the two drawings; on the circuit the
  meter's own name is shown there.
- The image shows no polarity sign; a small `+` at the positive pin is added (FR-003).
- The color of a meter is the color of its trace, as for probes today; without a trace it uses the
  color it would get.
- Probes of the old tool were never saved, so no file needs migration.
- Signals that the signal list offers without a meter stay as they are (specification 011).
- Importing the probe components of Qucs-S schematic files is out of scope.
- This feature supersedes specifications 015 and 016.
