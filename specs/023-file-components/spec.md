# Feature Specification: File Components

**Feature Branch**: `feature/file-components-implementation`

**Created**: 2026-12-04

**Status**: Draft

**Input**: User description: "We will port the file components from qucs-s. 1. We have the source code to guide us in this implementation. 2. Create nice icons for this components. 3. We will put them in a section of our righ panel. 4. I need to know if it will unlock for rigelspice use external components(from semiconductors business) 5. If this feature permit, we will port the component library from qucs-s."

## Answers to the Questions in the Request

**Does this let RigelSpice use manufacturer models? Yes.** Semiconductor makers usually publish a
part as a text file holding either a `.model` line or a `.subckt` block.

- Today a `.model` file works for diodes and transistors (`.include` in a text block, then the
  model name as external model). A `.subckt` part, such as most op-amps, regulators and many power
  transistors, has no symbol and must be wired by typing netlist lines.
- With the SPICE library device of this feature, any readable `.subckt` part gets a symbol with one
  terminal per pin and is wired like any other component.
- Limits: encrypted models cannot be used; models using syntax of another simulator may need a
  compatibility mode, and some may still fail in ngspice.

**Does it permit porting the rest of the Qucs-S component library? Largely yes.** About 3,200
diodes, transistors and op-amps are already built in (feature 010). Most of what was left out
(JFETs, thyristors, tubes, integrated circuits, parts with unusual terminals) was left out for lack
of a matching symbol. A generated symbol with named pins removes that obstacle. Each part would
still need to be checked in ngspice, and some (digital, magnetic and other special libraries) may
remain unusable.

## Changes during Planning

- **2026-12-04**: FR-014 asked for a warning before simulating a model file that holds commands.
  Planning confirmed that ngspice runs shell commands found in an included file. Since only
  definitions are copied, commands are now never passed on (plan, research R5).

## User Scenarios & Testing *(mandatory)*

### User Story 1 - Use a Manufacturer's Part (Priority: P1)

A circuit designer downloads a model file from a semiconductor maker, places a SPICE library device,
chooses the file and one of the parts it holds, wires the pins and simulates.

**Why this priority**: it is what opens RigelSpice to parts it does not ship.

**Independent Test**: with a model file holding two `.subckt` parts, place the device, choose one,
wire it, and compare the results with a hand-written netlist.

**Acceptance Scenarios**:

1. **Given** a placed device, **When** the user chooses a model file, **Then** the parts it holds are
   listed by name.
2. **Given** a chosen part, **When** the dialog is confirmed, **Then** the symbol shows one terminal
   for each pin, labeled with the pin's name and in the file's order.
3. **Given** a wired device, **When** the user runs the simulation, **Then** it needs no typed
   include or instance line.
4. **Given** a part with parameters, **When** the user enters values for them, **Then** the results
   follow the values.
5. **Given** a file that is missing, unreadable or holds no part, **When** the user chooses it,
   **Then** the message names the component, the file and the reason.
6. **Given** a saved circuit with a chosen part, **When** it is opened without the model file,
   **Then** it simulates with the same results and the dialog says the file was not found.

---

### User Story 2 - Find the File Components in the Panel (Priority: P1)

The designer finds a "File components" section in the right-hand panel, with a distinct icon for
each, and places them by clicking or dragging.

**Why this priority**: without it the components cannot be reached.

**Independent Test**: open the panel in both themes; identify, hover and place each item.

**Acceptance Scenarios**:

1. **Given** the main window, **When** it opens, **Then** the panel has a "File components" section.
2. **Given** an item of the section, **When** the user hovers, clicks or drags it, **Then** it
   behaves as the other component items do.

---

### User Story 3 - Include a Netlist or a Generic Device (Priority: P2)

The designer reuses a netlist file as one block with chosen nodes as terminals, or places a generic or
XSPICE generic device by stating its element letter, number of pins, model and parameters.

**Why this priority**: covers files without a `.subckt` wrapper and elements with no symbol.

**Independent Test**: place each, wire it, and compare with the equivalent hand-written netlist.

**Acceptance Scenarios**:

1. **Given** a netlist file, **When** the user selects which of its nodes are terminals, **Then** the
   symbol shows them and the simulation connects them.
2. **Given** a generic device with a letter, pin count, model and parameters, **When** the netlist is
   generated, **Then** it holds one line made of those entries and the connected nodes.
3. **Given** an XSPICE generic device with a port list and a model name, **When** the user wires it
   and simulates, **Then** the symbol has the terminals of the port list, including both of each
   differential port, and the netlist groups array ports as the list states.

---

### User Story 4 - Choose a Symbol from the Gallery (Priority: P2)

The designer shows a part with a symbol from a gallery ported from Qucs-S, such as an op-amp,
thyristor, tube or logic gate, instead of the generated box, and says which pin of the part goes to
which terminal of the symbol.

**Why this priority**: a circuit full of identical boxes is hard to read. It follows the P1 stories
because the generated symbol already works.

**Independent Test**: for each gallery symbol, choose it for a part with a matching pin count,
assign the pins, and check that results match the generated symbol.

**Acceptance Scenarios**:

1. **Given** a chosen part, **When** the user opens the gallery, **Then** it shows a picture and name
   of every symbol whose terminal count fits the part, and the generated box.
2. **Given** a chosen symbol, **When** the user assigns the pins and confirms, **Then** the drawing
   uses it and the netlist keeps the part's pin order.
3. **Given** an unassigned or doubly assigned pin, **When** the user tries to confirm, **Then** the
   dialog says which pin and does not accept.
4. **Given** a wired device, **When** the user changes its symbol, **Then** wires stay in the drawing
   and one undo restores the previous symbol and assignment.
5. **Given** a saved circuit using a gallery symbol, **When** it is reopened, **Then** the symbol and
   assignment are the same.

---

### Edge Cases

- A path is relative and the circuit has never been saved.
- The circuit is moved to another folder or computer, with or without the model file.
- The file changes or disappears after the part was chosen: pins added, removed or reordered, part renamed.
- Existing wires when the chosen part, and so the number of terminals, changes.
- A file with many parts (thousands) or of several megabytes.
- A file that includes further files, or has library sections (`.lib` corners).
- Two files defining a part or model of the same name, or a name used by a built-in library part or
  a text block.
- Several devices using the same file: it must be included once.
- A part with many pins (40 or more).
- Paths with spaces or non-English characters; files that are not UTF-8 or use Windows line ends.
- A model file holding commands that run programs or write files.

## Requirements *(mandatory)*

### Functional Requirements

- **FR-001**: RigelSpice MUST offer these file components: SPICE library device, SPICE netlist file,
  SPICE generic device and XSPICE generic device.
- **FR-002**: The right-hand panel MUST show them in a "File components" section.
- **FR-003**: Each MUST have its own original icon, legible in both themes at the panel's size.
- **FR-004**: The SPICE library device MUST let the user choose a file, list the parts in it with a
  name search, and show the chosen part's text read-only.
- **FR-005**: The symbol of a file component MUST have one terminal per pin, labeled and ordered as
  the file or the user's entries state.
- **FR-006**: Users MUST be able to enter parameters for a chosen part.
- **FR-007**: The netlist MUST include each referenced definition once and connect each device by its
  pin order, without further typing by the user.
- **FR-008**: A saved circuit MUST hold a copy of every definition it uses from external files,
  including those they pull in from further files, so that it opens and simulates with the same
  results without them, as built-in library parts do (feature 010, FR-019).
- **FR-009**: Relative paths MUST be resolved from the folder of the saved circuit.
- **FR-010**: Problems MUST be reported naming the component and file: a file or part that cannot be
  read when it is chosen, and a component with no definition before simulation. When the file is
  missing or differs from the saved copy, the circuit MUST keep using the copy and the dialog MUST
  say so; choosing the part again MUST take the new definition. The circuit MUST always open and
  stay editable.
- **FR-011**: When a change of part changes the terminals, wires MUST stay in the drawing and one
  undo MUST restore the previous state.
- **FR-012**: Placing, editing, moving, rotating, mirroring, copying, undo and saving MUST work as
  for other components, and existing circuits MUST open and simulate unchanged.
- **FR-013**: Users MUST be able to show a part of a SPICE library device with the generated box or
  a gallery symbol of matching terminal count, with a preview, and assign its pins.
- **FR-018**: The gallery MUST hold all 28 symbols of `library/symbols` in Qucs-S: diodes (diode,
  Zener, three-terminal Zener, Schottky, LED, varactor), Darlington NPN and PNP, four-terminal
  N- and P-channel MOSFET, thyristor, triac, diac, triode and pentode tubes, two optocouplers,
  op-amps with 3, 5, 6 and 7 terminals, and logic gates (buffer, inverter, AND, NAND, OR, NOR, XOR).
- **FR-019**: Gallery symbols MUST keep the terminal order of their Qucs-S originals, have their
  terminals on the drawing grid, match the look of RigelSpice symbols in both themes, and follow
  rotation and mirroring. Their source and copyright MUST be recorded.
- **FR-014**: Content of a model file that can run programs, load code or read further data files
  MUST NOT reach the simulator: command blocks are left out and the user is told, and a part that
  needs such content is refused with the reason. The same rule applies to the copies in an opened
  circuit file.
- **FR-015**: The user manual MUST explain, with illustrations, each file component and how to use a
  manufacturer's model, including the limits.
- **FR-016**: The application icon and thumbnail MUST be reviewed against this feature.
- **FR-017**: Porting further parts of the Qucs-S library is not part of this feature; it is a
  follow-up feature.

### Key Entities

- **File Component**: a component whose behavior comes from a file or from typed entries.
- **Model File**: a text file with one or more parts; has a path.
- **External Part**: a named definition in a model file; has ordered pins and parameters.
- **Gallery Symbol**: a drawing with a name and ordered terminals, ported from Qucs-S.
- **Pin Assignment**: the link between a part's pins and a symbol's terminals.

### Reference Sources (Qucs-S)

- Registration of the section: `qucs/module.cpp` ("file components")
- SPICE library device: `qucs/spicecomponents/spicelibcomp.cpp`
- SPICE netlist file: `qucs/components/spicefile.cpp`
- Symbol gallery: `library/symbols/*.sym`; offering them: `qucs/misc.cpp` (`getSymbolPatternsList`)
- Generic devices: `qucs/spicecomponents/spicegeneric.cpp`, `xspicegeneric.cpp`

## Success Criteria *(mandatory)*

### Measurable Outcomes

- **SC-001**: A user brings a downloaded `.subckt` model into a circuit and starts a simulation in
  under 2 minutes without typing netlist lines.
- **SC-002**: For at least five parts from at least three makers, results agree within 1% with a
  hand-written netlist run by the simulator alone.
- **SC-003**: A user finds a named part in a file of 1,000 parts in under 10 seconds.
- **SC-004**: Every file error of FR-010 is reported with the component and file name.
- **SC-005**: While the user uses the panel, dialog, part list a 40-pin symbol and the symbol gallery, 95% of screen
  updates take at most 16.7 ms.

## Assumptions

- Subcircuit (another circuit file as a block) and S-parameter file are out of scope.
- The user is responsible for a maker's terms when sharing a circuit that holds a copy of a model;
  the manual says so.
- S-parameter de-embedding is out of scope: Qucs-S offers it only for its own simulator, not ngspice
  (`qucs/components/spdeembed.cpp`).
- The Perl preprocessors of the Qucs-S SPICE netlist component are out of scope; compatibility modes
  cover other dialects.
- "The gallery symbols" means the shared symbols of `library/symbols`. Drawings that belong to a
  single Qucs-S library or part, user-made symbol files and a symbol editor are out of scope.
- Gallery symbols are chosen in the component dialog; they are not new items in the panel.
- RigelSpice does not download models; users obtain files and are responsible for their terms.
  No manufacturer file is distributed with RigelSpice.
- ngspice is the only simulator considered.
- The Qucs-S source folder is read-only reference material and not needed to build, test or run.
