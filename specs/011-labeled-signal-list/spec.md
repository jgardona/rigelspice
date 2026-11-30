# Feature Specification: Signal List of Labeled Signals

**Feature Branch**: `feature/hide-signals-unused`

**Created**: 2026-11-30

**Status**: Draft

**Input**: User description: "We will hide all signals that dont have label(present by red arrow)
and show all that has labels in the list. Signals that was created by the script(present by blue
arrow) also appear in the list. This will enhance organization and visibility for the system."

## Context

The signal list (specification 004) offers every signal that a simulation returns. This includes
voltages of nodes the designer never named: the application names them `n001`, `n002` and so on,
and these names say nothing about the circuit. In the example that motivates this feature, a voltage
divider with the net labels `Vin`, `Vin1` and `Vin2` also lists `v(n001)`, next to a signal
`first_drop` that a script in a text block calculates. The designer wants to see what they named and
what they calculated, and nothing else.

Terms used below:

- **Signal list**: the list opened by the **Signals** control of the plot pane.
- **Labeled voltage**: the voltage of a node whose name the user wrote, either as a net label on the
  drawing or as a node name in netlist text (a text block, an included file or an opened netlist).
- **Unlabeled voltage**: the voltage of a node the user did not name: a node that the application
  named because it has no label, or a node inside a subcircuit or a device model.
- **Script signal**: a signal created by a command in a `.control` section, such as
  `let first_drop = v(vin) - v(vin1)`.
- **Math signal**: a signal defined in the **Math…** dialog.
- **Listed signal**: a signal that the signal list offers.
- **Hidden voltage**: an unlabeled voltage that is not a script signal.
- **Internal current**: the current of an element inside a subcircuit.
- **Hidden signal**: a hidden voltage or an internal current that is not a script signal. No part of
  the plot pane offers it.

## Clarifications

### Session 2026-11-30

- Q: Currents such as `i(v1)` cannot carry a net label; are they listed? → A: Yes, currents stay
  listed.
- Q: Can the user reveal hidden signals from the list? → A: No. The user adds a label and simulates
  again.
- Q: Does the rule also apply to math signals? → A: Yes. The **Math…** dialog follows the same rule
  as the signal list, so that hidden voltages cannot be used in expressions either.
- Q: Are subcircuit voltages hidden also when an included file uses the subcircuit? → A: Yes. Every
  voltage without a label is hidden, those of subcircuits included.
- Q: Are currents inside subcircuits listed? (revises the first answer) → A: No. Internal currents
  of subcircuits are hidden; the currents of the circuit's own elements stay listed.
- Q: Does the rule apply to the operating-point table? → A: Yes. The behavior holds for all kinds
  of simulations.
- Q: How does the user get a voltage or current inside a subcircuit? → A: Only by a script that
  copies it. The **Math…** dialog does not offer or accept it.

## User Scenarios & Testing *(mandatory)*

### User Story 1 - See only the voltages that have a label (Priority: P1)

The designer labels the nodes of interest, simulates and opens the signal list. The list shows the
voltages of the labeled nodes and leaves out the voltages of all other nodes.

**Why this priority**: it is the clutter the designer wants removed, and it is useful on its own.

**Independent Test**: simulate a divider with three labeled nodes and one unlabeled node and compare
the list with the labels on the drawing.

**Acceptance Scenarios**:

1. **Given** a circuit with the labels `Vin`, `Vin1` and `Vin2` and one further node without a
   label, **When** the user simulates it and opens the signal list, **Then** `v(vin)`, `v(vin1)` and
   `v(vin2)` are listed and `v(n001)` is not.
2. **Given** that result, **When** the signal list is closed, **Then** the number of available
   signals on the **Signals** control counts only listed signals.
3. **Given** an unlabeled node, **When** the user adds a label to it and simulates again, **Then**
   its voltage is listed under the label's name.
4. **Given** results that include nodes inside a subcircuit, **When** the list is open, **Then**
   those internal voltages are not listed.
5. **Given** a node named only in a text block, for example by an element line typed there, **When**
   the list is open, **Then** its voltage is listed.
6. **Given** results where the first voltage by name is unlabeled and no signal is displayed yet,
   **When** the plot is shown, **Then** the signal displayed by default is a listed one.
7. **Given** results with currents of the circuit's own elements, such as `i(v1)`, **When** the
   list is open, **Then** each of them is listed.
8. **Given** results with a current inside a subcircuit, such as `i(e.x1.e1)`, **When** the list is
   open, **Then** it is not listed.
9. **Given** an operating-point result with hidden signals, **When** its table is shown, **Then**
   the table leaves them out.

---

### User Story 2 - See the signals that the script creates (Priority: P1)

The designer calculates values in a `.control` section. Every signal the script creates appears in
the signal list beside the labeled voltages and can be displayed like any other signal.

**Why this priority**: the designer asked for it together with story 1; hiding signals must never
take away what the designer calculated.

**Independent Test**: add a script that defines `first_drop`, simulate, and display `first_drop`
from the list.

**Acceptance Scenarios**:

1. **Given** a script with `let first_drop = v(vin) - v(vin1)` after `run`, **When** the user
   simulates and opens the list, **Then** `first_drop` is listed and can be displayed.
2. **Given** a script signal calculated from an unlabeled voltage, **When** the list is open,
   **Then** the script signal is listed although its source voltage is not.
3. **Given** a script signal of the same kind as a voltage or a current, **When** the list is open,
   **Then** it is listed even though no node or component carries its name.

---

### User Story 3 - Calculate only with the signals that are listed (Priority: P2)

The designer opens the **Math…** dialog and finds the same result signals as in the signal list.
Hidden voltages are neither offered nor accepted in an expression.

**Why this priority**: the designer asked for consistency; it follows stories 1 and 2, which decide
what is listed.

**Independent Test**: in the example divider, compare the signals that the dialog offers with the
signal list, then type an expression that names `v(n001)`.

**Acceptance Scenarios**:

1. **Given** results with a hidden voltage, **When** the user opens **Math…**, **Then** the buttons
   that insert a signal offer the listed result signals and no hidden voltage.
2. **Given** that dialog, **When** the user reads its examples, **Then** no example names a hidden
   voltage.
3. **Given** that dialog, **When** the user types an expression that names a hidden voltage and adds
   or applies it, **Then** no math signal is created or changed, and the dialog says that the node
   needs a label.
4. **Given** a math signal that uses a labeled voltage, **When** the label is removed and the user
   simulates again, **Then** the math signal is listed as unavailable.
5. **Given** that unavailable math signal, **When** the user restores the label and simulates again,
   **Then** it is available again.
6. **Given** currents and script signals, **When** the user uses them in an expression, **Then** it
   is accepted.

---

### Edge Cases

- A circuit without any label and without script signals: no voltage is listed. Currents of its own
  elements and math signals are still listed.
- A label that the user wrote in the form of a generated name, such as `n001`: the node is labeled,
  and its voltage is listed.
- A node with two different labels: its voltage is listed once, under the name that the simulation
  uses for the node.
- Labels and signal names that differ only in letter case: they refer to the same node.
- A displayed voltage whose label is removed before the next simulation: after that simulation it is
  neither listed nor displayed.
- A drawing changed after the last simulation: the list follows the circuit as it was simulated,
  until the next simulation.
- No signal to display by default: the plot is empty and the **Signals** control shows `0`
  displayed.
- A netlist opened from another tool: the node names it contains count as labels.
- A subcircuit defined or used in an included file: the voltages of its inner nodes are hidden like
  those of any other subcircuit.
- Math signals: all are listed, including unavailable ones, as today. Their names are chosen in the
  dialog, so they need no net label.
- A result without any listed voltage: the dialog still opens and offers the other listed signals.
- A hidden voltage typed in another letter case or in double quotes: it is refused all the same.
- Operating-point results, and any other result of a single point: the table leaves out the hidden
  signals, also the first one. A table with nothing left says that the nodes need labels.
- Results of a transfer function, such as the input impedance, name a source but are no hidden
  signal.

## Requirements *(mandatory)*

### Functional Requirements

Which signals are listed:

- **FR-001**: The signal list MUST include every labeled voltage of the shown plot.
- **FR-002**: The signal list MUST NOT include unlabeled voltages. This covers every node inside a
  subcircuit, wherever the subcircuit is defined or used.
- **FR-003**: The signal list MUST include every script signal of the shown plot, whatever its kind
  and whatever signals it is calculated from.
- **FR-004**: The signal list MUST include every math signal, as today.
- **FR-005**: The signal list MUST include every current of the shown plot except internal currents.
- **FR-006**: Whether a voltage is labeled MUST be decided from the circuit as it was simulated, not
  from the spelling of its name.

Effects on the rest of the list and the plot:

- **FR-007**: The count on the **Signals** control, the filter, **Show listed**, **Hide all** and
  **Only** MUST apply to listed signals. Grouping, order and colors stay as today.
- **FR-008**: A signal that is not listed MUST NOT be displayed. When no signal remains displayed
  after a new simulation, the first listed voltage MUST be displayed; without a listed voltage, the
  first listed signal.
- **FR-009**: The signal list MUST NOT offer a way to reveal unlabeled voltages. The user sees such
  a voltage by naming its node and simulating again. A voltage or current inside a subcircuit is
  reached only through a script that copies it.

Every kind of simulation:

- **FR-014**: The rules of FR-001 to FR-006 MUST hold for the results of every analysis, the
  operating-point table included.
- **FR-015**: An operating-point table with nothing to show MUST say what the user can do.

Math signals:

- **FR-010**: The **Math…** dialog MUST offer, for insertion and in its examples, only listed result
  signals.
- **FR-011**: The **Math…** dialog MUST refuse to add or change a math signal whose expression names
  a hidden signal, and MUST say what to do: label the node, or, for what is inside a subcircuit or
  device, copy it in a script.
- **FR-012**: A math signal that uses a voltage which is hidden in the current result MUST be treated
  as unavailable, like one whose source signal is missing.

Quality:

- **FR-013**: The user manual MUST explain which signals the signal list and the **Math…** dialog
  offer and how to make a voltage appear.

### Key Entities

- **Signal entry**: one line of the signal list, as in specification 004. Only listed signals have
  an entry.
- **Labeled node**: a node of the simulated circuit that has a name written by the user.

## Success Criteria *(mandatory)*

### Measurable Outcomes

- **SC-001**: In the example divider (labels `Vin`, `Vin1`, `Vin2`, one unlabeled node, script
  signal `first_drop`), the list shows exactly five signals: the three labeled voltages, `i(v1)` and
  `first_drop`.
- **SC-002**: In every bundled example circuit, 100% of labeled voltages and script signals are
  listed and 0% of unlabeled voltages are.
- **SC-003**: A user who does not see a voltage they want makes it appear by adding a label and
  simulating again, without any other step.
- **SC-004**: With 1,000 signals, opening, scrolling and filtering the list, and opening, scrolling
  and typing in the **Math…** dialog, stay at 60 frames per second: 95% of frames take at most
  16.7 ms.
- **SC-005**: In the example divider, the **Math…** dialog offers the same five result signals as the
  list, and every expression that names `v(n001)` is refused.
- **SC-006**: In the results of every analysis of a circuit with an unlabeled node and a subcircuit,
  no list, table or dialog of the plot pane offers a hidden signal.

## Assumptions

- The rule applies to every circuit, with no setting to switch it on.
- The feature changes what the plot pane offers: the signal list, the **Math…** dialog, the plot and
  the operating-point table. Simulation, exported netlists and the output log, which is the
  simulator's own text, are unchanged.
- Scripts are not restricted: a `.control` section can still calculate with any voltage.
- Script signals keep the group that the list gives them today.
- Choosing signals by clicking nodes on the schematic is out of scope.
- This specification changes specification 004 where they differ: its success criterion that every
  signal remains displayable (SC-004) no longer holds for hidden voltages. It also narrows
  specification 003 (FR-026): math expressions use listed result signals only.
- The user manual and the visual identity review required by the constitution are part of the
  feature's tasks.
