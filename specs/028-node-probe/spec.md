# Feature Specification: Node and Part Probe

**Feature Branch**: `feature/cross-probing`

**Created**: 2026-12-11

**Status**: The probe (User Stories 1 and 2) and the plot-to-drawing link are implemented. The operating-point part (User Story 3) was removed; see the note below.

**Input**: User description: "Bring the cross-probe idea of RSpice to RigelSpice: click a wire or a part on the schematic and see its signal in the plot, without placing a meter. When an operating point is run, show its values on the drawing and stop the plot pane from keeping a large empty area for a table." Design notes are in [plan.md](plan.md).

> **Operating point**: Removed on 2026-12-11 at the maintainer's request: the operating-point work (values on the drawing, the plot pane that fits a table, the new table with sections, filter, order, a click on a row, nets with no label, the change since the previous run and the parameters of devices). It did not do what was wanted, which is the table of RSpice with its comparison against a baseline run chosen by the reader. A copy of that work is kept in `git stash` ("backup antes de remover a feature de operating point").

**RSpice is used only for implementation ideas** (maintainer decision of 2026-12-11; its license forbids derivative works). Nothing of its code, comments or text is copied.

## User Scenarios & Testing *(mandatory)*

### User Story 1 - Click a net or a part to see its signal (Priority: P1)

A designer has run a transient and wants to know what a node does. They click the wire. The trace of that net's voltage appears in the plot, and the wires of the net glow in the color of the trace. Clicking a part with a current shows that current the same way. No meter is placed and the circuit is not changed.

**Why this priority**: it is the core of the feature and the case the designer meets most often; a meter is a deliberate edit, a click is a look.

**Independent Test**: run a scripted transient on a circuit with a labeled net; click its wire; check that the signal is displayed, that the net's wires glow in its trace color, and that a click on empty space releases it.

**Acceptance Scenarios**:

1. **Given** results with `v(out)` and a wire on the net labeled `out`, **When** the designer clicks the wire, **Then** `v(out)` is displayed in the plot and the wires of the net glow in its trace color.
2. **Given** the probe is active, **When** the designer clicks empty canvas or presses `Esc`, **Then** the glow goes and a trace that the probe added goes with it.
3. **Given** the designer had checked `v(out)` in the signal list, **When** they probe the net and release it, **Then** `v(out)` stays displayed.
4. **Given** a part whose current ngspice gives, such as a voltage source, **When** the designer clicks it, **Then** `i(v1)` is displayed.
5. **Given** a part whose current ngspice does not give, **When** the designer clicks it, **Then** nothing is displayed and the status bar says to place an ammeter in series.
6. **Given** a click on the ground net, **Then** nothing is displayed and the status bar says that ground is 0 V.
7. **Given** no results yet, or results that no longer match the drawing, **When** the designer clicks a net, **Then** nothing is displayed and the status bar says to run the simulation.
8. **Given** a meter, **When** it is clicked, **Then** it behaves as before (spec 018).
9. **Given** the designer drags a part or a wire, or holds Shift or Space, or double-clicks, **Then** no probe starts.

### User Story 2 - Probe a net that has no label (Priority: P2)

Most nodes of a circuit drawn quickly have no label. Their voltages are not offered in the signal list, which is deliberate (spec 011). The designer clicks such a wire and sees its voltage anyway, without naming the node.

**Why this priority**: without it most nets of a quick drawing cannot be probed; it needs the data that spec 011 throws away, so it carries the most risk and ships after User Story 1.

**Independent Test**: run a scripted transient on a circuit with a net named `n001`; click its wire; check that `v(n001)` is displayed, that it is not in the signal list afterwards, and that math signals still refuse it.

**Acceptance Scenarios**:

1. **Given** results that held `v(n001)` before it was taken out, **When** the designer clicks the wire of that net, **Then** `v(n001)` is displayed.
2. **Given** the probe is released, **Then** `v(n001)` is no longer displayed and is again absent from the signal list, the operating-point table and the math signals.
3. **Given** a new run, **Then** the probe and what it added are gone.

### User Story 3 - See an operating point at a glance (REMOVED, not in force)

After an `.op`, the values are written on the drawing, and the plot pane does not keep a large empty area for a short table.

**Independent Test**: `tests/op_values.rs`.

**Acceptance Scenarios**:

1. **Given** an operating point, **Then** each labeled net shows its voltage and each part whose current is given shows it, in small boxes on the drawing; nets without a label and meters show none.
2. **Given** a box that would cover another, **Then** it is left out.
3. **Given** an edit that changes the netlist, **Then** the boxes go.
4. **Given** **Simulation → Show Values on Drawing** is off, **Then** there are none.
5. **Given** an operating point with its values on the drawing, **Then** there is no table: no plot pane when it is the only result, and with several results the pane keeps its list and a **Show table** button; the table, when asked for, takes only the room of its rows, up to most of the window, and the size the designer chose for the pane comes back with the next plot.

### Edge Cases

- A net named by a label whose name differs from ngspice's spelling only in case: the signal is found without regard to case.
- A net with two labels: the first one names it.
- A subcircuit's inner nodes (`x1.n001`) and device internals (`q1#c`): not probed; the status bar says so.
- The drawing is edited after the run: the probe's glow turns neutral and no trace is changed.
- Another circuit is opened: every probe and everything it added is forgotten.

## Requirements *(mandatory)*

### Functional Requirements

- **FR-001**: A click with the Select tool on a wire starts a probe of that wire's net; on a part, a probe of the part's current; on a meter, the behavior of spec 018.
- **FR-002**: A probe displays its signal in the plot and makes the wires of its net, or the pins of its part, glow in the color of that trace, or a neutral color when the trace is not displayed.
- **FR-003**: A probe is released by a click on empty canvas, by `Esc`, by another probe, by a new run and by opening another circuit. Releasing removes a trace the probe added and keeps one the designer had checked.
- **FR-004**: A probe never changes the circuit, and is not saved.
- **FR-005**: A probe that cannot show anything says why in the status bar: no results, results of another drawing, ground, a current that ngspice does not give, a node inside a subcircuit.
- **FR-006**: A click that starts a drag, or that holds Shift or Space, or that is the second of a double click, does not start a probe. Editing selection works as before.
- **FR-007**: The voltage of a net with a generated name can be probed (User Story 2); it appears in the plot only while probed, and spec 011 still holds for the signal list, the operating-point table and the math signals.
- **FR-008** (removed): After an operating point, each labeled net and each part with a current has its value written on the drawing, unless the designer turned this off; boxes that would overlap are left out, and none is drawn below a readable zoom (User Story 3).
- **FR-009** (removed): With the values on the drawing, an operating point has no table unless asked for (**Show table**, or **Simulation → Show Operating Point Table**); the table takes the room it needs, up to most of the window, and the size the designer chose for the pane is not changed.
- **FR-011**: Pointing at a signal in the signal list, in the legend or on its trace makes its place on the drawing stand out for as long as the pointer is there, in the color of the trace: the wires of the net of a voltage, the part of a current. A signal that is not of one net or one part, and a meter's signal, add nothing to what is shown today. The trace counts as pointed at within eight points of the pointer.
- **FR-010**: Every changed or new interface element keeps 16.7 ms frames (Constitution X).

### Key Entities

- **Probe**: what is being looked at: a net by its netlist name, or a part by its designator. Transient.
- **Badge** (removed with User Story 3): a value written on the drawing, with a reference point and a place relative to it.
- **Stash**: the signals that spec 011 took out of a result set, kept so a probe can bring one back for as long as it lasts.

## Success Criteria *(mandatory)*

- **SC-001**: A designer sees the voltage of any net of a drawing in one click after a run, with no label and no meter.
- **SC-002**: After a probe is released the plot and the signal list are as they were, except for what the designer changed by hand.
- **SC-003**: Frames stay within 16.7 ms (95th percentile, release build) while probing among 40 nets and while 200 badges are drawn.
- **SC-004**: All existing tests keep passing, including those of spec 011 and spec 018.

## Assumptions

- ngspice saves node voltages and the currents of voltage sources and inductors by default; a resistor's current is not saved unless a `.save` asks for it, which this feature does not add.
- Probing inside subcircuits, differential probes, a plot-to-drawing link and promoting a probe to a meter are later phases (plan.md, phases 3 and 4).
