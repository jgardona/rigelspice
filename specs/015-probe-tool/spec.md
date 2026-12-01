# Feature Specification: Probe Tool

**Feature Branch**: `feature/add-probe-by-clicking`

**Created**: 2026-12-01

**Status**: Draft

**Input**: User description: "Probe tool for the schematic canvas. A new Probe tool (with keyboard
shortcut) in the tool group. Clicking a wire/net or a component pin plots that net's voltage; a
two-click variant gives a differential probe v(a)-v(b) using the existing math-signal machinery. A
current probe on a component or wire segment plots i(...) for sources and device currents (e.g.
@r1[i]). Nodes without a label (generated names such as n001) can be probed. Probing must work from
the data of the last simulation run (no rerun required), so results stay consistent with that run;
if a needed signal is not present in the last run's data, tell the user clearly. Probes live only
for the session: they are NOT saved in the file. Probes are drawn on the canvas as small markers
colored like their plot trace; selecting a trace highlights its net and vice versa. Probed signals
appear in the plot Signals list under a 'probed' group. Voltage and current probes both in the
first version."

## Context

Today the designer reads a result by choosing signals from the signal list of the plot pane. The
list offers the voltages of labeled nodes and the currents of the circuit's own elements
(specification 011). A node without a label is not offered, and the manual tells the designer to
add a label and simulate again. That detour is slow: the designer is looking at the circuit and
wants to point at a place and see what happens there, as with the probe of a bench oscilloscope.

This feature adds a **Probe** tool. The designer clicks a net, a pin or a component on the
drawing, and the matching signal appears in the plot. No label and no new simulation are needed;
the signal comes from the result already on screen.

Terms used below:

- **Probe**: a marker on the drawing that names one signal of the shown result: the voltage of a
  net, the voltage between two nets, or the current of an element.
- **Voltage probe**: a probe on one net, giving the voltage of that net against ground.
- **Differential probe**: a probe on two nets, giving the voltage of the first minus the voltage of
  the second.
- **Current probe**: a probe on an element, giving the current through it.
- **Probed signal**: the signal of a probe. It is a result signal when the simulation produced it,
  and a math signal when it is a difference.
- **Shown result**: the result of the last simulation that the plot pane displays.
- **Unlabeled net**: a net without a label, which the application names itself (`n001`, …).
- **Probed group**: the group of the signal list that holds the probed signals.

## User Scenarios & Testing *(mandatory)*

### User Story 1 - Click a net to plot its voltage (Priority: P1)

The designer has simulated a circuit and selects the **Probe** tool. They click a wire, a junction
or a component pin. The voltage of that net is added to the plot at once and a marker appears on
the drawing where they clicked. The net may carry a label or not; both work.

**Why this priority**: This is the core of the feature and the quickest way to look inside a
circuit. Everything else builds on it.

**Independent Test**: Simulate a divider with one labeled and one unlabeled net, click each with
the Probe tool, and check that two traces appear without another simulation.

**Acceptance Scenarios**:

1. **Given** a simulated circuit, **When** the designer clicks a labeled net with the Probe tool,
   **Then** the voltage of that net is displayed in the plot and a marker appears at the click.
2. **Given** a simulated circuit with an unlabeled net, **When** the designer clicks that net,
   **Then** its voltage is displayed, and it is listed in the probed group of the signal list.
3. **Given** a net that is already probed, **When** the designer clicks it again with the Probe
   tool, **Then** the probe is removed and its trace is no longer displayed.
4. **Given** a click on a component pin, **When** the pin belongs to a net, **Then** the voltage of
   that net is probed, exactly as if the wire had been clicked.
5. **Given** a simulated circuit, **When** the designer probes a net, **Then** no new simulation
   starts and the traces of the other displayed signals do not change.

---

### User Story 2 - Probe the current of an element (Priority: P1)

The designer wants a current, such as the current through a resistor or a source. With the Probe
tool they click the element's body, and its current is plotted. A marker on the element shows the
direction in which the current is counted.

**Why this priority**: The user asked for current probes in the first version, and currents are as
important as voltages in power and bias analysis.

**Independent Test**: Simulate a source feeding a resistor, click the resistor body and the source
body, and check that both currents appear with the sign the plot pane already uses.

**Acceptance Scenarios**:

1. **Given** a simulated circuit, **When** the designer clicks the body of a resistor, capacitor,
   inductor, diode or other two-terminal element with the Probe tool, **Then** the current through
   it is displayed.
2. **Given** a voltage source, **When** the designer clicks its body, **Then** the current of the
   source is displayed, the same signal that the signal list already offers for it.
3. **Given** a current probe, **When** it is drawn, **Then** its marker shows the reference
   direction of the current, so that the sign of the trace can be read.
4. **Given** an element whose current the shown result does not hold, **When** the designer clicks
   it, **Then** the application says why no current can be shown and does not add a probe (see
   User Story 4).

---

### User Story 3 - Measure the voltage between two nets (Priority: P2)

The designer wants the voltage across a part, not against ground. They switch the Probe tool to
its **Differential** mode and click two nets in turn: one click on the first net, one click on the
second. The voltage of the first minus the voltage of the second is plotted as a single signal.
The first net is the plus side and is marked `+`; the second is the minus side and is marked `−`.
The tool shows which mode is active, so that the designer always knows what a click will do.

**Why this priority**: Differences are common, for example the drop across a resistor, and the
application already has the machinery for them. The feature is still useful without it, so it
comes after the single-net probe.

**Independent Test**: Probe the two ends of a resistor, then compare the trace with the difference
computed in the **Math…** dialog; they must be equal.

**Acceptance Scenarios**:

1. **Given** the differential mode, **When** the designer clicks net A once and then net B once,
   **Then** one signal named after both nets, equal to v(A) − v(B), is displayed, and one probe
   exists, drawn as a `+` marker on A and a `−` marker on B joined by a thin line in the trace
   color.
2. **Given** the differential mode, **When** the designer makes the first click, **Then** no trace
   appears yet, a temporary `+` marker stays on net A, and a hint near the tool says to click the
   second net.
3. **Given** the differential mode with the first click done, **When** the designer presses `Esc`,
   **Then** the temporary marker goes away, no probe is added, and the tool waits for a new first
   click.
4. **Given** a differential probe, **When** the signal list is open, **Then** the signal is listed
   in the probed group, and it can be used in the **Math…** dialog like any other math signal.
5. **Given** both clicks on the same net, **When** the second click is made, **Then** the
   application says that both nets are the same, adds no probe, and keeps waiting for a second
   click.
6. **Given** the single-net mode, **When** the designer holds `Shift` for one click on a net,
   **Then** that click is the first click of a differential probe, and the tool returns to the
   single-net mode after the second click or `Esc`.
7. **Given** a differential probe, **When** the designer clicks one of its markers in the
   single-net mode of the tool, **Then** the whole probe is removed.

---

### User Story 4 - Learn why a probe cannot be shown (Priority: P2)

Not every point can be probed from the shown result: the net may lie inside a subcircuit, the
circuit may have changed since the simulation, or no simulation may have run yet. The designer
must be told what is wrong and what to do, never left with a silent click.

**Why this priority**: A probe that silently does nothing would look like a defect, and the
feature depends on the shown result being consistent with the drawing.

**Independent Test**: Click a net before any simulation, then after editing the circuit, and check
that each time a message names the reason.

**Acceptance Scenarios**:

1. **Given** no simulation result, **When** the designer clicks with the Probe tool, **Then** a
   message says that a simulation must run first.
2. **Given** a circuit whose netlist is no longer the one that was simulated, such as after a net
   was added or a part was changed, **When** the designer clicks with the Probe tool, **Then** a
   message says that the circuit changed since the simulation and asks the designer to simulate
   again, so that a probe never names a different net than the one clicked. Edits that leave the
   netlist as it was, such as moving a part, do not block probing.
3. **Given** a click on an element whose current the result does not hold, **When** the click
   happens, **Then** a message names the element and says that its current is not in the result.
4. **Given** a message, **When** a few seconds pass or the designer clicks elsewhere, **Then** the
   message goes away, and no probe has been added.

---

### User Story 5 - Find the trace of a probe, and the probe of a trace (Priority: P3)

A marker on the drawing has the color of its trace. When the designer selects a trace in the plot,
its net or element is highlighted on the drawing; when they select a marker or a net, its trace is
highlighted in the plot.

**Why this priority**: It makes a busy circuit readable but the feature works without it.

**Independent Test**: Probe three nets, select the second trace, and check that exactly one net is
highlighted; select another marker and check that exactly one trace is.

**Acceptance Scenarios**:

1. **Given** several probes, **When** the designer selects a probed trace in the plot, **Then** the
   net or element of that probe is highlighted on the drawing.
2. **Given** several probes, **When** the designer selects a marker, **Then** its trace is
   highlighted in the plot.
3. **Given** a trace that is not probed, such as a script signal, **When** it is selected, **Then**
   nothing on the drawing is highlighted.
4. **Given** a probe whose trace is hidden through the signal list, **When** the designer looks at
   the drawing, **Then** its marker is drawn in a neutral color, so that it does not claim a trace
   that is not there.

---

### User Story 6 - Probes last for the session only (Priority: P3)

Probes help the designer look at a circuit now; they are not part of the circuit. They stay while
the application runs and the circuit is open, and they do not change the file.

**Why this priority**: It bounds the scope and keeps the file a plain netlist.

**Independent Test**: Add probes, save, and compare the file with one saved without probes; they
must be identical. Close and reopen the circuit and check that no probe is present.

**Acceptance Scenarios**:

1. **Given** a circuit with probes, **When** the designer saves it, **Then** the file holds no
   trace of them and is byte for byte what it would be without them.
2. **Given** a circuit with probes, **When** the designer closes it and opens it again, **Then** it
   has no probes.
3. **Given** a circuit with probes, **When** the designer simulates again, **Then** the probes
   stay and their traces follow the new result.
4. **Given** a probe whose net or element the designer deletes, **When** the deletion happens,
   **Then** the probe is removed with it.
5. **Given** a probe, **When** the designer undoes or redoes an edit, **Then** the probe is not
   part of the history; it is removed only when its target disappears.

### Edge Cases

- A click that lands where several things meet, such as a pin on a wire: the net is probed, not
  the element. The element is probed only by a click on its body.
- A click on a ground symbol: the voltage is always zero, so the application says that ground
  cannot be probed meaningfully and adds nothing.
- A net or element inside a subcircuit or a device model has no clickable place at top level; the
  designer reaches such signals only by a script, as specification 011 says.
- Two probes on the same net, by different clicks: the second click removes the first (User Story
  1), so a net is never probed twice. A differential probe may share a net with other probes.
- A first click of a differential probe on a net, then a switch back to the Single mode or to
  another tool: the temporary marker goes away and nothing is added.
- A differential probe whose two nets later become one net, such as by a wire the designer draws:
  its signal is zero everywhere and the probe stays, since the designer may undo the wire.
- A differential probe in the first-click state when a new simulation finishes: the state is kept,
  as the net is still there.
- A result with several plots, such as an AC and a transient run: a probe is a name, and it shows
  in whichever plot of the shown result holds that signal; where the signal does not exist the
  probe is shown as unavailable instead of failing.
- The circuit is edited after the simulation so that a net's name changes: the probe keeps the
  name it had, and the message of User Story 4 explains when the shown result no longer holds it.
- More probes than the plot has distinct trace colors: colors repeat as they already do for
  displayed signals; the marker still matches its trace.
- A probe on a net whose label the designer adds later: the probed signal and the labeled voltage
  are one signal and appear once in the plot.
- Large circuits: clicking a probe must feel instant; adding a probe must not stall the
  interface.

## Requirements *(mandatory)*

### Functional Requirements

- **FR-001**: The application MUST offer a **Probe** tool in the same group as the **Select**,
  **Wire** and **Node Label** tools, reachable from the tool bar and by a single-key shortcut that
  does not collide with an existing one.
- **FR-002**: With the Probe tool, a click on a wire, a junction or a component pin MUST add a
  voltage probe for the net that holds the clicked point.
- **FR-003**: A voltage probe MUST work for labeled and unlabeled nets alike, and MUST display its
  signal from the shown result without starting a simulation.
- **FR-004**: Probing a net or element that is already probed by a single probe MUST remove that
  probe and stop displaying its signal.
- **FR-005**: With the Probe tool, a click on the body of an element MUST add a current probe for
  that element when the shown result holds its current.
- **FR-006**: A current probe's marker MUST show the reference direction of the current, and its
  signal MUST have the same sign as the same signal in the signal list.
- **FR-007**: The Probe tool MUST have two modes, **Single** and **Differential**, chosen by a
  control in the tool bar that shows the active mode. In the differential mode, one click on a net
  and one click on a different net MUST add one signal equal to the voltage of the first net minus
  that of the second. The signal MUST be a math signal, usable in the **Math…** dialog and
  exportable like any other. The Single mode is the default whenever the tool is chosen.
- **FR-007a**: After the first click of a differential probe, the application MUST mark the first
  net with a temporary `+` marker and show a hint that asks for the second net. A completed
  differential probe MUST be drawn with a `+` marker on its first net and a `−` marker on its
  second, joined by a line.
- **FR-007b**: Holding `Shift` while clicking a net in the Single mode MUST make that click the
  first click of a differential probe for that one probe only.
- **FR-008**: `Esc` MUST cancel a differential probe that has had its first click only, removing
  the temporary marker, and MUST leave the Probe tool otherwise, as it leaves the other tools.
  Clicking the same net for the second click MUST NOT cancel anything: it MUST say that both nets
  are the same and keep waiting.
- **FR-009**: Probed signals MUST be listed in the signal list under a group named **Probed**, in
  the order in which they were added, and MUST obey the filter, **Show listed**, **Hide all** and
  **Only** like other listed signals.
- **FR-010**: A probe MUST override the hiding of unlabeled voltages of specification 011 for the
  signal it names only. The signal list MUST still not offer unlabeled voltages that nobody
  probed, and the **Math…** dialog MUST still not offer them.
- **FR-011**: A probe whose signal the shown result does not hold MUST NOT add a trace. The
  application MUST say why in a message that names the net or element and the way out, for these
  cases: no result yet, a circuit that changed since the simulation, a net or element absent from
  the result, and a current absent from the result. For a current that ngspice does not save by
  default, such as that of a resistor, the message MUST say how to have it saved.
- **FR-012**: Probes MUST be kept in the application's memory only. Saving a circuit MUST NOT write
  any trace of them, and opening a circuit MUST NOT create any.
- **FR-013**: Probes MUST stay across simulations of the same open circuit, and their traces MUST
  follow the new result.
- **FR-014**: Deleting the net or element that a probe sits on MUST remove the probe.
- **FR-015**: Probes MUST NOT be part of the undo history, and MUST NOT mark the circuit as
  changed.
- **FR-016**: Every marker MUST be drawn in the color of its trace and MUST be readable on the
  dark and the light theme. A probe whose trace is not displayed MUST be drawn in a neutral color.
- **FR-017**: Selecting a probed trace MUST highlight its net or element on the drawing, and
  selecting a marker or its net MUST highlight its trace in the plot. Traces that are not probed
  MUST highlight nothing.
- **FR-018**: A click on a ground symbol MUST NOT add a probe and MUST say why.
- **FR-019**: Adding or removing a probe MUST leave the other traces, the cursors, the
  measurements and the zoom of the plot as they were.
- **FR-020**: The user manual MUST describe the Probe tool, its shortcut, the differential mode,
  the current probe, the messages of User Story 4, and that probes are not saved. The manual page
  that tells the designer to add a label to see an unlabeled node MUST mention the Probe tool as
  the faster way.

### Key Entities

- **Probe**: a marker with a kind (voltage, differential, current), the place it sits on, the
  signal it names and a color derived from its trace. It lives with the open circuit and is not
  saved.
- **Probed signal**: the signal a probe names. It is looked up in the shown result by name; it is
  never stored in the file.
- **Probe message**: a short text that names why a click added nothing and what to do.

## Success Criteria *(mandatory)*

### Measurable Outcomes

- **SC-001**: After a simulation, a designer can have the voltage of any labeled or unlabeled
  net on the plot in one click, and in under 1 second, without a new simulation.
- **SC-002**: A designer who has never used the tool can plot an unlabeled node in under 15
  seconds, where before they had to add a label and simulate again.
- **SC-003**: In a test of ten circuits of varied kinds, 100 % of voltage probes on top-level nets
  and 100 % of current probes on top-level elements display a trace equal, sample for sample, to
  the same signal read from the result by name.
- **SC-004**: 100 % of the clicks that cannot add a probe show a message that names the reason; in
  review, no case ends silently.
- **SC-005**: A circuit saved with probes and the same circuit saved without them give identical
  files in every test.
- **SC-006**: With 40 displayed signals of a thousand samples and 20 probes, adding a probe,
  removing it and moving the pointer over the markers keep the 95th percentile frame time at most
  16.7 ms (constitution, Principle X). The probe's own work adds only a small part of that.
- **SC-007**: In a review of ten probes on a busy plot, a designer matches each marker to its
  trace by color alone, without error, on both themes.

## Assumptions

- The Probe tool's shortcut is `P`; if it is taken by the time of planning, the plan picks another
  free key and records it.
- The mode control is a two-state switch next to the Probe tool in the tool bar; the plan chooses
  its exact look, as long as the active mode is always visible. `Shift` is only a one-click
  shortcut for the Differential mode and is not shown as a mode of its own.
- The plus side of a differential probe is the first net clicked; the designer swaps the sides by
  removing the probe and probing again in the other order.
- The data of the unlabeled voltages of the last run is still available to the application, even
  though specification 011 keeps them out of the signal list. The plan keeps that data instead of
  discarding it (research R1).
- Currents are those the signal list already offers for the circuit's own elements; elements
  inside subcircuits and device models have no current probe, as in specification 011.
- A differential probe is one math signal whose name is derived from the two nets; it does not
  need an expression typed by the designer.
- Probes are not drawn in the exported image of the schematic, since they are not part of the
  circuit. This can be revisited in a later feature.
- Probes do not carry over between circuits: each open circuit has its own, and they are not
  copied with cut, copy and paste.
- Dependencies: the signal list (specifications 004 and 011), math signals (003), the plot pane
  colors and the net connectivity of the core crate.
