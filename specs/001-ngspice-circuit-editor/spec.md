# Feature Specification: ngspice Circuit Editor

**Feature Branch**: `001-ngspice-circuit-editor`

**Created**: 2026-11-27

**Status**: Draft

**Input**: User description: "We will implement a circuit editor for ngspice. Load and create ngspice netlists. Use the egui framework. Desktop application. It will run ngspice netlists as a frontend for ngspice. ngspice will be launched as a child process from RigelSpice, and RigelSpice will pass the netlist to ngspice. A top menu bar with File, Edit and Simulation. The File menu has Open, Save, Save As, New and Exit. A right-hand bar with components (resistor, capacitor, AC source, DC source, inductor, switches, ground), each with its ngspice parameters, editable in the editor space through a popup window. A text-block component placed in the editor space to hold parameters, variables and other ngspice simulation commands. An oscilloscope-like plot component that is static but supports X and Y cursors to take measurements and delta values."

## User Scenarios & Testing *(mandatory)*

### User Story 1 - Draw a circuit and simulate it (Priority: P1)

A circuit designer starts a new document, picks components from the right-hand component bar, places them in the editor space, connects their terminals with wires, adds a ground, and adds a text block holding the simulation command (for example a transient analysis). They choose **Simulation → Run**. RigelSpice turns the drawing into an ngspice netlist, hands it to ngspice, and reports whether the run succeeded, showing ngspice's messages.

**Why this priority**: drawing a circuit and getting a simulation result is the core value of the product. Without it, file handling and plotting have nothing to work on.

**Independent Test**: draw an RC low-pass circuit (DC source, resistor, capacitor, ground, text block with `.tran`), run the simulation, and confirm that ngspice completes without errors and that the generated netlist lists every placed component with the correct nodes and values.

**Acceptance Scenarios**:

1. **Given** an empty document, **When** the user drags a resistor from the component bar into the editor space, **Then** a resistor appears at the drop location with an automatically assigned unique designator (R1, R2, …) and default parameter values.
2. **Given** two placed components, **When** the user draws a wire from a terminal of one to a terminal of the other, **Then** the terminals are electrically connected and end up on the same node in the generated netlist.
3. **Given** a circuit with a ground symbol, **When** the netlist is generated, **Then** every terminal connected to ground is assigned ngspice node `0`.
4. **Given** a complete circuit with a text block containing `.tran 1u 1m`, **When** the user selects **Simulation → Run**, **Then** ngspice runs the circuit and RigelSpice reports success along with ngspice's output messages.
5. **Given** a circuit that ngspice rejects (for example, a floating node or an invalid value), **When** the user runs the simulation, **Then** RigelSpice shows ngspice's error messages and the application stays usable.
6. **Given** a running simulation, **When** the user selects **Simulation → Stop**, **Then** the ngspice run is terminated and the user is told it was stopped.

---

### User Story 2 - Edit component parameters (Priority: P1)

The designer double-clicks (or otherwise opens) a placed component. A popup window lists that component's ngspice parameters with their current values. The designer changes values, for example the resistance or the AC source amplitude and frequency, confirms, and the new values appear on the drawing and in the generated netlist.

**Why this priority**: a circuit is only meaningful with correct component values; it is part of the minimum usable product alongside Story 1.

**Independent Test**: place one of each supported component, open each parameter popup, change every parameter, confirm, and check that the generated netlist line for each component reflects the new values.

**Acceptance Scenarios**:

1. **Given** a placed component, **When** the user opens it, **Then** a popup shows its designator and all its parameters, each with its current value and a short description.
2. **Given** an open parameter popup, **When** the user changes a value and confirms, **Then** the component shows the new value and the change can be undone.
3. **Given** an open parameter popup, **When** the user cancels, **Then** no parameter changes.
4. **Given** a parameter value written with an SI suffix (`10k`, `4.7u`, `1meg`) or a parameter reference (`{rload}`), **When** the user confirms, **Then** the value is accepted and passed to ngspice unchanged.
5. **Given** a designator that duplicates another component's designator, **When** the user confirms, **Then** the popup rejects it and explains why.

---

### User Story 3 - Save, open and start new netlists (Priority: P2)

The designer uses the **File** menu to save the current circuit to a file, save it under a new name, open an existing file, start a new empty document, and exit the application. When a document has unsaved changes, RigelSpice asks before discarding them.

**Why this priority**: work must survive between sessions, but a user can already get value from drawing and simulating in one session.

**Independent Test**: draw a circuit, save it, choose **New**, open the saved file, and confirm the circuit is restored exactly: components, positions, wires, parameters and text blocks.

**Acceptance Scenarios**:

1. **Given** a new unsaved document, **When** the user chooses **Save**, **Then** RigelSpice asks for a file location (behaving as **Save As**) and writes the file.
2. **Given** a previously saved document, **When** the user chooses **Save**, **Then** the file is overwritten without asking for a location.
3. **Given** any document, **When** the user chooses **Save As** and picks a new name, **Then** the file is written there and the document title shows the new name.
4. **Given** a saved file, **When** the user chooses **Open** and selects it, **Then** the circuit is restored as it was saved.
5. **Given** a document with unsaved changes, **When** the user chooses **New**, **Open** or **Exit**, or closes the window, **Then** RigelSpice offers Save, Discard and Cancel.
6. **Given** a file that cannot be read or is not a valid netlist, **When** the user opens it, **Then** an error message explains the problem and the current document is left untouched.
7. **Given** a saved file, **When** it is run directly with ngspice outside RigelSpice, **Then** ngspice accepts it as a valid netlist.
8. **Given** a hand-written ngspice netlist with resistors, capacitors, sources and a `.tran` line, **When** the user opens it, **Then** the supported elements appear as placed symbols connected through node labels, the `.tran` line appears in a text block, and simulating it gives the same results as running the file in ngspice.
9. **Given** a hand-written netlist containing an element RigelSpice does not support (for example a diode), **When** the user opens it, **Then** that line is kept verbatim in a text block and the user is told which lines were not converted to symbols.

---

### User Story 4 - View results on the oscilloscope and measure with cursors (Priority: P2)

After a successful simulation, a plot pane opens inside the main window next to the schematic pane, as in LTspice (docked at the top by default). The designer picks one or more result signals (node voltages, branch currents) and sees them plotted against the analysis axis (time for transient, frequency for AC, swept value for DC sweep). They place two vertical (X) cursors and two horizontal (Y) cursors and read the values at each cursor together with the differences between them (ΔX, ΔY, and 1/ΔX for time measurements).

**Why this priority**: seeing and measuring waveforms is how a user judges the result, but it depends on Story 1 producing data.

**Independent Test**: simulate the RC circuit, plot the capacitor voltage, with the capacitor starting at 0 V (`ic=0` with `.tran … uic`), place X cursors at the 10 % and 90 % points, and check that ΔX matches the expected rise time (≈ 2.2·R·C) within the plot's reading resolution.

**Acceptance Scenarios**:

1. **Given** a completed simulation, **When** the user opens the plot, **Then** they can choose which result signals to display, and each displayed signal has its own color and a legend entry.
2. **Given** a plotted signal, **When** the user places X cursor 1 and X cursor 2, **Then** the plot shows each cursor's X position, each displayed signal's value at those positions, ΔX, and 1/ΔX.
3. **Given** a plotted signal, **When** the user places Y cursor 1 and Y cursor 2, **Then** the plot shows each cursor's Y value and ΔY.
4. **Given** placed cursors, **When** the user drags a cursor, **Then** the readouts update continuously.
5. **Given** an AC analysis result, **When** it is plotted, **Then** magnitude (in dB) and phase can be displayed against a logarithmic frequency axis.
6. **Given** a plot, **When** a new simulation completes, **Then** the plot shows the new results and the user's signal selection is kept for signals that still exist.
7. **Given** the main window, **When** a simulation completes for the first time, **Then** the plot pane appears above the schematic pane, and both are visible at the same time.
8. **Given** the plot pane, **When** the user moves it to the bottom, left or right of the schematic pane, **Then** it docks there, and the position is restored the next time RigelSpice starts.

---

### User Story 5 - Add simulation commands and parameters with a text block (Priority: P2)

The designer places a text block in the editor space and types ngspice directives into it: parameters (`.param rload=1k`), analysis commands (`.tran`, `.ac`, `.dc`, `.op`), model and include lines, options, and a `.control` section. The contents are included in the netlist given to ngspice.

**Why this priority**: without simulation commands ngspice has nothing to analyze; the text block is the way to supply them in this first version.

**Independent Test**: place a text block with `.param rval=2k` and `.tran 1u 1m`, set a resistor's value to `{rval}`, run, and confirm the simulation uses 2 kΩ.

**Acceptance Scenarios**:

1. **Given** the component bar, **When** the user drags a text block into the editor space, **Then** an editable multi-line text block appears at that location.
2. **Given** a text block, **When** the user edits its text, **Then** the text is placed verbatim in the generated netlist after the component lines and before `.end`.
3. **Given** several text blocks, **When** the netlist is generated, **Then** their contents appear in a stable, predictable order (top to bottom, then left to right in the editor space).
4. **Given** a circuit with no analysis command anywhere, **When** the user runs the simulation, **Then** RigelSpice warns that no analysis is defined before invoking ngspice.

---

### User Story 6 - Edit the drawing (Priority: P3)

The designer uses the **Edit** menu and the usual keyboard shortcuts to undo and redo, cut, copy, paste, delete, select all, and rotate or mirror selected components. They can move components and wires, and pan and zoom the editor space.

**Why this priority**: these speed up work considerably, but a minimal circuit can be drawn without them.

**Independent Test**: place and wire three components, then exercise every Edit command and confirm each has the expected effect and can be undone.

**Acceptance Scenarios**:

1. **Given** any sequence of edits, **When** the user chooses **Undo** repeatedly, **Then** each edit is reversed in reverse order, and **Redo** reapplies them.
2. **Given** selected components, **When** the user copies and pastes, **Then** copies appear with new unique designators and the same parameter values.
3. **Given** a selected component, **When** the user rotates it, **Then** it turns 90° and its wires stay attached to its terminals.
4. **Given** a selected component with wires attached, **When** the user deletes it, **Then** the component is removed and the dangling wire ends remain visible so the user can reconnect or delete them.

---

### Edge Cases

- ngspice is not installed or cannot be found: running a simulation shows a clear message naming the problem and how to set the ngspice location; editing and saving still work.
- ngspice hangs or runs very long: the user can stop it, and the interface stays responsive during the run.
- ngspice exits with an error or crashes: its output is shown, partial results are not presented as valid, and the application stays usable.
- A simulation is started while another is running: the second request is refused, or the user is asked to stop the first.
- Circuit without a ground: the user is warned before simulation that ngspice needs a reference node.
- A component terminal is left unconnected: the user is warned, naming the component and terminal.
- Two wires cross without a junction: they are not connected unless the user explicitly joins them.
- A hand-written netlist is opened: supported elements are placed automatically; unsupported elements, subcircuit calls and directives are kept verbatim in a text block, and the user is told which lines were not converted to symbols (FR-031a).
- An imported netlist names a node `gnd` or `0`: both are treated as ground.
- A current-controlled switch refers to a voltage source that does not exist in the circuit: the user is warned before simulation, naming the switch.
- The plot has no data yet: the plot shows an empty state explaining that a simulation must be run first.
- A cursor is placed outside the data range, or the X axis is logarithmic: readouts show "no data" instead of extrapolated values, and ΔX is computed on the real (not logarithmic) values.
- A result contains many points (for example, a long transient with 1,000,000 points): the plot stays responsive while panning, zooming and dragging cursors.
- A file is saved to a location without write permission or a full disk: an error is shown and the document stays marked as unsaved.
- A file path contains spaces or non-ASCII characters: open, save and simulation all work.

## Requirements *(mandatory)*

### Functional Requirements

**Application and menus**

- **FR-001**: RigelSpice MUST run as a desktop application with a single main window.
- **FR-002**: The main window MUST have a top menu bar with the menus **File**, **Edit** and **Simulation**.
- **FR-003**: The **File** menu MUST provide **New**, **Open**, **Save**, **Save As** and **Exit**, each with a standard keyboard shortcut where one exists.
- **FR-004**: The **Edit** menu MUST provide **Undo**, **Redo**, **Cut**, **Copy**, **Paste**, **Delete**, **Select All**, **Rotate** and **Mirror**.
- **FR-005**: The **Simulation** menu MUST provide **Run**, **Stop**, **Show Netlist** (displays the netlist that would be sent to ngspice, read-only) and **Settings…**.
- **FR-006**: The window title MUST show the document name and an indicator when there are unsaved changes.

**Component bar**

- **FR-007**: The main window MUST have a component bar on the right side listing: resistor, capacitor, inductor, DC voltage source, AC voltage source, voltage-controlled switch, current-controlled switch, ground, and text block.
- **FR-008**: Users MUST be able to place an item from the component bar into the editor space by drag-and-drop or by selecting it and clicking in the editor space.
- **FR-009**: Each placed component MUST receive a unique designator using the ngspice element letter as prefix (R, C, L, V, S, W) followed by the lowest unused number. Ground and text blocks have no designator.
- **FR-010**: Each component MUST offer the following ngspice parameters, with defaults:
  - Resistor: resistance (default `1k`); optional temperature coefficients `tc1`, `tc2`.
  - Capacitor: capacitance (default `1u`); optional initial condition `ic`.
  - Inductor: inductance (default `1m`); optional initial condition `ic`.
  - DC voltage source: DC value (default `1`).
  - AC voltage source: DC offset (default `0`), AC magnitude for small-signal analysis (default `1`), AC phase (default `0`), and for transient analysis a sine waveform with offset, amplitude (default `1`), frequency (default `1k`), delay (default `0`), damping factor (default `0`) and phase (default `0`).
  - Voltage-controlled switch (ngspice `S` element): four terminals (two switched, two control). Parameters: on resistance `ron` (default `1`), off resistance `roff` (default `1meg`), threshold voltage `vt` (default `0.5`), hysteresis voltage `vh` (default `0`), initial state (`on`/`off`, default `off`). RigelSpice generates the matching `.model … SW` line.
  - Current-controlled switch (ngspice `W` element): two switched terminals, plus the designator of the voltage source whose current controls it. Parameters: `ron` (default `1`), `roff` (default `1meg`), threshold current `it` (default `1m`), hysteresis current `ih` (default `0`), initial state (default `off`). RigelSpice generates the matching `.model … CSW` line.
  - Ground: no parameters; its terminal is always node `0`.
- **FR-011**: Each component MUST be drawn with a recognizable schematic symbol, its designator and its main value.

**Parameter popup**

- **FR-012**: Opening a placed component MUST show a popup window listing its designator and every parameter with its current value and a short description.
- **FR-013**: The popup MUST let users confirm (apply all changes) or cancel (discard all changes).
- **FR-014**: Parameter values MUST accept plain numbers, ngspice SI suffixes (`f p n u m k meg g t`, case-insensitive), and brace expressions (`{name}`, `{2*name}`). Values MUST be passed to ngspice exactly as typed.
- **FR-015**: The popup MUST reject an empty required value or a duplicate designator, with an explanation, and MUST NOT close until the problem is fixed or the user cancels.

**Editor space**

- **FR-016**: Users MUST be able to connect component terminals with wires made of horizontal and vertical segments.
- **FR-017**: Terminals and wire ends MUST snap to a grid so that connections are made reliably.
- **FR-018**: Connected terminals and wires MUST form one electrical node. Wires crossing without a junction MUST NOT be connected.
- **FR-019**: Users MUST be able to select, move, rotate (90° steps), mirror, delete, copy and paste components, wires and text blocks; moving or rotating a component MUST keep its wires attached.
- **FR-020**: Users MUST be able to pan and zoom the editor space.
- **FR-021**: Every editing action MUST be undoable and redoable.

**Text block**

- **FR-022**: Users MUST be able to place any number of multi-line text blocks in the editor space and edit their contents directly.
- **FR-023**: Text block contents MUST be inserted verbatim into the generated netlist, after all component lines and before `.end`, ordered top to bottom and then left to right by position.
- **FR-024**: Text blocks MUST accept any ngspice content, including `.param`, `.tran`, `.ac`, `.dc`, `.op`, `.model`, `.include`, `.lib`, `.options`, `.ic`, `.nodeset`, `.func` and `.control … .endc` sections.

**Netlist generation and simulation**

- **FR-025**: RigelSpice MUST generate an ngspice netlist from the drawing: a title line, one element line per component (designator, nodes, value and parameters), any model lines needed by components (for example, a switch model), the text block contents, and `.end`.
- **FR-026**: Nodes MUST be named `0` for ground; other nodes MUST receive stable automatic names. Users SHOULD be able to give a wire a node label, which then becomes the node's name in the netlist and in the plot.
- **FR-027**: **Simulation → Run** MUST start ngspice as a separate process, pass it the generated netlist, and collect its output messages and result data.
- **FR-028**: The interface MUST stay responsive during a run, show that a simulation is in progress, and allow **Stop** to terminate it.
- **FR-029**: After a run, RigelSpice MUST show ngspice's output messages and clearly state success or failure. On failure, no results are plotted as if valid.
- **FR-030**: Before starting ngspice, RigelSpice MUST check for and warn about: no ground, unconnected terminals, and no analysis command. The user MAY proceed anyway.

**Files**

- **FR-031**: **Save** and **Save As** MUST write the document as a file that is a valid ngspice netlist and that also preserves the drawing (component positions, orientations, wires, node labels, text block positions and contents) so that **Open** restores it exactly.
- **FR-031a**: **Open** MUST also import hand-written ngspice netlists that carry no RigelSpice drawing data. Every element of a supported kind (FR-007) MUST be placed automatically without overlaps and connected so that the imported circuit has the same nodes as the original, using node labels named after the original nodes. Every line that cannot become a symbol (unsupported elements, subcircuit calls, directives, `.control` sections) MUST be kept verbatim in a text block, and the user MUST be told how many lines were placed as symbols and how many were kept as text. Simulating an imported netlist MUST give the same results as running the original file in ngspice.
- **FR-032**: **New**, **Open**, **Exit** and closing the window MUST offer Save / Discard / Cancel when there are unsaved changes.
- **FR-033**: Open and save failures MUST be reported with a message naming the file and the reason, and MUST NOT change or lose the current document.

**Oscilloscope plot**

- **FR-034**: RigelSpice MUST provide an oscilloscope-style plot pane inside the main window, beside the schematic pane, that displays the result signals of the latest successful simulation (in the style of LTspice: schematic and waveform viewer shown together in one window).
- **FR-034a**: Users MUST be able to dock the plot pane at the top, bottom, left or right of the schematic pane, resize the split between them, and hide or show the plot pane. The default position is top. The chosen position MUST persist between sessions.
- **FR-035**: Users MUST be able to choose which result signals (node voltages and branch currents) are displayed; each displayed signal MUST have a distinct color and a legend entry.
- **FR-036**: The plot MUST label its axes with quantity and unit, and support transient (versus time), AC (magnitude in dB and phase versus frequency, logarithmic axis) and DC sweep (versus swept value) results. Operating-point results (a single value per signal) MUST be shown as a table of signal names and values with units instead of a line plot.
- **FR-037**: The plot is static: it shows a completed result and does not animate or update live during a run. Users MUST be able to zoom, pan and reset the view.
- **FR-038**: Users MUST be able to place and drag two X cursors and two Y cursors.
- **FR-039**: The plot MUST display: each X cursor's position and each displayed signal's value there (interpolated between points); ΔX and 1/ΔX; each Y cursor's value; and ΔY. Values MUST be shown with engineering notation and units.
- **FR-040**: Readouts for a cursor outside the data range MUST show "no data" instead of an extrapolated value.

**Configuration**

- **FR-041**: Users MUST be able to set the location of the ngspice program in **Simulation → Settings…**, for when it is not found automatically. The setting MUST persist between sessions and MUST apply to the next run without restarting the application.

### Key Entities

- **Document**: one circuit being edited. Holds the schematic, the file path (if saved), and whether there are unsaved changes.
- **Schematic**: the drawing in the editor space. Contains components, wires, node labels and text blocks.
- **Component**: a placed circuit element. Has a kind (resistor, capacitor, inductor, DC source, AC source, switch, ground), a designator, a position, an orientation (rotation, mirror), terminals, and a set of parameters.
- **Parameter**: a named value of a component, with a description, a default, and the text value the user entered.
- **Wire**: a connection made of horizontal and vertical segments between terminals and other wires. Optionally carries a node label.
- **Node (net)**: a set of electrically connected terminals and wires, with a name used in the netlist and the plot.
- **Text Block**: a positioned block of free text containing ngspice directives.
- **Netlist**: the text produced from the schematic and given to ngspice.
- **Simulation Run**: one execution of ngspice. Has a state (running, succeeded, failed, stopped), the output messages, and the result set.
- **Result Set**: the data from a completed run. Contains the analysis kind, the independent variable (time, frequency, swept value) and the signal vectors with their names and units.
- **Plot**: a view of selected signals from a result set, with axis ranges and up to two X and two Y cursors, shown in a plot pane docked beside the schematic pane.
- **Cursor**: a draggable marker on the plot with a position on one axis and the readouts derived from it.

## Success Criteria *(mandatory)*

### Measurable Outcomes

- **SC-001**: A user who has never used RigelSpice but knows SPICE can draw an RC low-pass circuit, simulate a transient response, and view the capacitor voltage in under 5 minutes.
- **SC-002**: For every supported component, the generated netlist runs in ngspice and gives the same results as an equivalent hand-written netlist (values matching within 0.1 %).
- **SC-003**: A circuit saved and reopened is restored with 100 % of its components, wires, parameter values, positions and text blocks unchanged.
- **SC-004**: Every file saved by RigelSpice runs directly in ngspice from the command line without modification.
- **SC-005**: For a transient simulation of a 50-component circuit, the time between selecting **Run** and seeing the results is no more than ngspice's own run time plus 1 second.
- **SC-006**: The application stays responsive (reacts to input within 100 ms) while a simulation runs and while dragging cursors on a plot of 1,000,000 points.
- **SC-007**: Cursor readings on the RC circuit give a rise time within 1 % of the analytical value 2.2·R·C, assuming enough simulation points.
- **SC-008**: Every simulation error reported by ngspice is shown to the user; no run ends silently.
- **SC-009**: Editing actions (place, move, connect, edit parameter, delete) take effect visibly within 100 ms for a schematic of 200 components.
- **SC-010**: At least 95 % of a reference set of at least 5 hand-written netlists kept with the project (covering every supported element kind, continuation lines, comments and unsupported elements) that use only supported element kinds open with every element placed as a symbol, and each one simulates with the same results as the original file.

## Assumptions

- **User-mandated constraints** (recorded for planning, not open for discussion in this spec): RigelSpice is a desktop application built with the egui framework; ngspice runs as a separate child process launched by RigelSpice, which gives it the netlist.
- Target users are engineers, students and hobbyists who already know basic SPICE concepts and directive syntax.
- ngspice is installed separately by the user; RigelSpice does not bundle it. It is found on the system path by default (ngspice 47 is available on the development machine).
- Linux is the primary platform for the first version; Windows and macOS are desirable but not required to pass acceptance in this feature.
- One document is open at a time; tabs or multiple windows are out of scope for now.
- Simulation commands are written by hand in text blocks; a dialog for configuring analyses is out of scope for now.
- Only the components listed in FR-007 are supported. Current sources, semiconductors, subcircuits, model libraries as components, and hierarchical schematics are out of scope, although models and includes can still be added in text blocks.
- Interactive ngspice commands in `.control` sections are passed through. The only change, made to the copy sent to ngspice and never to the saved file, is one added line at the end of the section that tells ngspice to save its results where RigelSpice can read them. RigelSpice plots the data vectors that ngspice saves, and does not interpret `.control` output beyond showing its text.
- The Edit menu contents (FR-004) and the Simulation menu contents (FR-005) are reasonable defaults for "File, Edit and Simulation for a while" and may be extended later.
- Component parameter sets are modeled on ngspice element syntax and informed by the Qucs-S component definitions: `../qucs_s/qucs/components/resistor.cpp`, `capacitor.cpp`, `inductor.cpp`, `volt_dc.cpp`, `volt_ac.cpp`, `switch.cpp`, `ground.cpp`, and the ngspice integration in `../qucs_s/qucs/extsimkernels/ngspice.cpp`.
- The plot is static as stated by the user: it shows completed results and supports cursors, zoom and pan, but no live updating during a run.
- Imported netlists are connected through node labels rather than drawn wires; the user may redraw wires afterwards. Automatic placement aims for a readable, non-overlapping layout, not an optimal one.
- Multi-run parameter sweeps with one trace per step (LTspice `.step`) are out of scope: ngspice has no `.step` directive, and the plot shows the vectors of one run.
- Pulse, piecewise-linear and other transient source shapes are out of scope for symbols in this feature; they can be written in a text block or added later as source variants.
