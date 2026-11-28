# Feature Specification: Icon Component Panel and Extended ngspice Components

**Feature Branch**: `feature/complete_right_panel`

**Created**: 2026-11-28

**Status**: Draft

**Input**: User description: "We need to enhance the right menu panel. Change the names item for icon items and complete the ngspice components." Scope as agreed from the follow-up proposal: the icon panel plus all Priority 1 components (diodes, bipolar and MOS transistors, current sources, pulse and piecewise-linear sources, an ideal op-amp and the four controlled sources), plus behavioral sources, which were added from Priority 2 on request. The other Priority 2 components are left for a later feature. Also added on request: fixes for existing netlist errors when a value is a parameter name written without braces (FR-025).

This feature extends [001-ngspice-circuit-editor](../001-ngspice-circuit-editor/spec.md).
References written as "001 FR-xxx" point to that specification. Everything it requires stays in
force unless this document says otherwise.

## User Scenarios & Testing *(mandatory)*

### User Story 1 - Pick components from an icon panel (Priority: P1)

A circuit designer looks at the right-hand panel and sees each component and tool as a schematic icon instead of a written name. The icons are arranged in named groups. Hovering over an icon shows its name and keyboard shortcut. Clicking or dragging an icon places the component, exactly as the named items did before.

**Why this priority**: the number of items more than triples in this feature, and a list of names that long is slow to scan and needs scrolling. The panel also delivers value on its own with the components that exist today.

**Independent Test**: with only the components of 001, open the application, identify each item by its icon and tooltip, and place one of each by clicking and by dragging.

**Acceptance Scenarios**:

1. **Given** the main window, **When** it opens, **Then** the right-hand panel shows every component and tool as an icon, without a written name beside it, arranged in the groups of FR-003.
2. **Given** the panel, **When** the user hovers over an icon, **Then** a tooltip shows the item's full name and, if it has one, its keyboard shortcut.
3. **Given** the panel, **When** the user clicks a component icon and then clicks in the editor space, **Then** that component is placed there.
4. **Given** the panel, **When** the user drags a component icon into the editor space, **Then** the component is placed where it is dropped.
5. **Given** a selected component or tool, **When** the user looks at the panel, **Then** the active item is visibly highlighted, and only that one.
6. **Given** a held component, **When** the user clicks its icon again or presses Esc, **Then** placement is cancelled and the Select tool is highlighted.
7. **Given** the light or the dark theme, **When** the panel is shown, **Then** every icon is clearly legible, including its hovered and highlighted states.
8. **Given** a window too small to show every item, **When** the user scrolls the panel, **Then** every item can be reached.

---

### User Story 2 - Build circuits with diodes and transistors (Priority: P1)

The designer places diodes (general-purpose, Zener, Schottky, light-emitting), bipolar transistors (NPN, PNP) and MOSFETs (N-channel, P-channel), wires them, and simulates. Each device works immediately with sensible built-in model values, which the designer can edit. Alternatively the designer names a model defined in a text block or in an included library file.

**Why this priority**: without semiconductors, rectifiers, regulators, amplifiers, switches and logic gates cannot be drawn. This is the largest gap in the current component set.

**Independent Test**: draw a half-wave rectifier, a common-emitter amplifier and a CMOS inverter, simulate each, and compare the results with equivalent hand-written netlists.

**Acceptance Scenarios**:

1. **Given** an empty document with a diode, a source, a resistor, ground and a `.tran` line, **When** the user runs the simulation without editing the diode, **Then** ngspice runs successfully and the waveform shows rectification.
2. **Given** a placed transistor, **When** the user opens it, **Then** the popup shows its model parameters with current values and descriptions, and changing one changes the simulation result.
3. **Given** a text block containing a `.model` line, **When** the user sets a diode or transistor to use that model name, **Then** the netlist refers to that name and RigelSpice writes no model line of its own for the component.
4. **Given** a placed MOSFET in its default three-terminal form, **When** the netlist is generated, **Then** the bulk node is the same as the source node.
5. **Given** a MOSFET, **When** the user switches it to expose the bulk terminal, **Then** a fourth terminal appears that can be wired independently, and the netlist uses the node connected to it.
6. **Given** two devices of the same kind with different model values, **When** the netlist is generated, **Then** each uses its own values.
7. **Given** a placed NPN and a placed PNP (or NMOS and PMOS), **When** the user looks at the drawing, **Then** the two polarities and each terminal are distinguishable from the symbol.

---

### User Story 3 - Drive circuits with current, pulse and piecewise-linear sources (Priority: P1)

The designer places current sources (DC and AC/sine) and pulse or piecewise-linear sources in both voltage and current form, to bias circuits and to apply square waves, steps and arbitrary waveforms.

**Why this priority**: transient analysis is the most common use of a simulator, and today it can only be driven by a DC level or a sine wave unless the user writes element lines by hand.

**Independent Test**: drive an RC circuit with a pulse voltage source and a resistor with each current source, simulate, and compare the results with equivalent hand-written netlists.

**Acceptance Scenarios**:

1. **Given** a pulse voltage source with default values, **When** the circuit is simulated, **Then** the result shows a square wave with the configured levels, delay, edge times, width and period.
2. **Given** a piecewise-linear source, **When** the user enters time and value pairs and runs a transient analysis, **Then** the waveform passes through each entered point.
3. **Given** a piecewise-linear source, **When** the user enters an incomplete pair or times that do not increase, **Then** the popup rejects the input and explains why.
4. **Given** a current source in the drawing, **When** the user looks at its symbol, **Then** an arrow shows the direction of positive current, matching ngspice's convention.
5. **Given** a DC current source of 1 mA feeding a 1 kΩ resistor to ground, **When** an operating-point analysis runs, **Then** the node voltage has a magnitude of 1 V and the sign given by the arrow direction.

---

### User Story 4 - Use controlled sources, behavioral sources and an op-amp (Priority: P2)

The designer places voltage-controlled and current-controlled voltage and current sources to model gain stages, behavioral sources whose output is any ngspice expression, and an ideal op-amp to build amplifiers and filters without writing a subcircuit.

**Why this priority**: these enable behavioral and analog signal-processing circuits, but they matter after real devices and sources are available.

**Independent Test**: draw an inverting amplifier with the op-amp, one test circuit for each controlled source and a multiplier with a behavioral source, simulate, and compare the outputs with the analytical values.

**Acceptance Scenarios**:

1. **Given** an ideal op-amp with a 1 kΩ input resistor and a 10 kΩ feedback resistor, **When** it is simulated, **Then** the output is −10 times the input within 0.1 %.
2. **Given** several op-amps in one circuit, including ones with different settings, **When** the netlist is generated and simulated, **Then** each behaves according to its own settings and ngspice reports no duplicate definitions.
3. **Given** a voltage-controlled source, **When** the user wires its two control terminals across a node pair, **Then** its output follows that voltage multiplied by its gain.
4. **Given** a current-controlled source, **When** the user wires a branch through its two control pins, **Then** its output follows the current in that branch multiplied by its gain, without the user adding a source to measure it.
5. **Given** a simulated current-controlled source, **When** the user chooses signals to plot, **Then** its control current is available and identifiable by the component's designator.
6. **Given** two nodes labelled `a` and `b` at 2 V and 4 V, **When** a behavioral voltage source has the expression `v(a)*v(b)`, **Then** its output is 8 V.
7. **Given** a behavioral current source, **When** the user enters a conditional expression or one that uses a `.param` name, **Then** it is passed to ngspice as typed and the output follows it.
8. **Given** a behavioral source whose expression reads a node name that does not exist, **When** the user runs the simulation, **Then** RigelSpice warns before starting ngspice, naming the component and the node.

---

### User Story 5 - Save, reopen and import circuits with the new components (Priority: P2)

The designer saves and reopens circuits containing the new components, runs saved files directly in ngspice, and opens hand-written netlists in which the new element types appear as symbols.

**Why this priority**: required for the new components to be usable across sessions, and it builds on the file handling that already exists.

**Independent Test**: save a circuit containing one of every new component, reopen it and compare; run the file with ngspice from the command line; open the reference netlists and compare their simulation results with the originals.

**Acceptance Scenarios**:

1. **Given** a circuit with every component kind, **When** it is saved, closed and reopened, **Then** every kind, variant, position, orientation, wire, parameter, model setting and terminal form is restored.
2. **Given** a saved file, **When** it is run with ngspice outside RigelSpice, **Then** ngspice accepts it without modification.
3. **Given** a hand-written netlist with a diode and its `.model` line, **When** the user opens it, **Then** the diode appears as a symbol and the simulation gives the same results as the original file.
4. **Given** an imported device whose model uses parameters the popup does not offer, **When** it is opened, **Then** the device appears as a symbol referring to that model by name and the model line is kept verbatim in a text block.
5. **Given** a file saved by the previous version of RigelSpice, **When** it is opened, **Then** it is restored as it was saved.

---

### Edge Cases

- A device names an external model that is defined nowhere in the drawing and the circuit has no `.include` or `.lib` line: the user is warned before simulation, naming the component and the model.
- A device names an external model and the circuit includes a library file: no warning is given, because RigelSpice does not read included files; ngspice reports the error if the model is missing.
- The model name field of an external-model device is empty: the popup rejects it.
- A user's text block defines a model or subcircuit with the same name RigelSpice would generate: RigelSpice picks a different generated name so that the user's definition is never shadowed or duplicated.
- An imported transistor refers to a model whose polarity cannot be determined (for example, the model is only in an included file): the line is kept verbatim and the user is told.
- An imported element carries options the component does not support (for example, an area factor, a substrate node, or a pulse source with a pulse count): the line is kept verbatim and the user is told; no information is silently dropped.
- An imported MOSFET connects its bulk to a node other than its source: it appears with the bulk terminal exposed.
- A MOSFET with an exposed bulk is switched back to three terminals while a wire is attached to the bulk: the wire remains as a dangling end, and the change can be undone.
- A pulse source parameter or a piecewise-linear value is a parameter reference (`{name}`): it is accepted and passed to ngspice unchanged, and ordering of such times is not checked.
- Terminals of a new component are left unconnected, including control terminals and an exposed bulk: the user is warned, naming the component and terminal.
- A pulse or piecewise-linear voltage source is named as the control source of a current-controlled switch: it is accepted.
- Both control pins of a current-controlled source are on the same node: ngspice cannot simulate this, so the user is warned before simulation, naming the component.
- An imported current-controlled source is controlled by a voltage source that is not a dedicated zero-volt sense source (it has a value or waveform, or something else also refers to it as a control): the source line is kept verbatim and the user is told.
- A behavioral source expression is empty: the popup rejects it.
- A behavioral source expression is invalid in ngspice: the run fails and ngspice's messages are shown.
- A node label used in an expression is renamed or removed: the expression is not changed, and the next run warns about the missing node.
- An expression reads a node that is defined only by element lines in a text block, or reads ground as `0` or `gnd`: no warning is given. Node names are compared without regard to letter case.
- A diode, transistor, controlled source or behavioral source fails to converge in ngspice: the failure and ngspice's messages are shown as for any other run (001 FR-029).
- The user tries to give a component a designator with the wrong element letter: the popup rejects it and explains why.
- A value is a parameter name without braces (`rload`): the simulation uses the parameter's value (FR-025).
- A resistor, capacitor or inductor value is the name of a model defined in a text block: it keeps referring to the model.

## Requirements *(mandatory)*

### Functional Requirements

**Component panel**

- **FR-001**: The right-hand panel MUST show every component and tool as an icon, with no permanently visible item name. This replaces the named list of 001 FR-007; the panel stays on the right.
- **FR-002**: Each component icon MUST depict that component's schematic symbol, consistent with the symbol drawn in the editor space. No two items may have the same icon. Every item MUST have an icon, drawn as follows:

  | Item | Icon |
  |------|------|
  | Select | mouse pointer |
  | Wire | right-angled line with a dot at each end |
  | Node label | tag with a pointed end |
  | Text block | page with lines of text |
  | Resistor | zigzag |
  | Capacitor | two parallel plates |
  | Inductor | row of coil loops |
  | Ground | three bars of decreasing width |
  | DC voltage source | circle with plus and minus |
  | AC voltage source | circle with plus and a sine wave |
  | Pulse voltage source | circle with plus and minus, square wave beside it |
  | Piecewise-linear voltage source | circle with plus and minus, the letters PWL beside it |
  | DC current source | circle with an arrow |
  | AC current source | circle with an arrow, sine wave beside it |
  | Pulse current source | circle with an arrow, square wave beside it |
  | Piecewise-linear current source | circle with an arrow, the letters PWL beside it |
  | Behavioral voltage source | circle with plus and minus, the letter B beside it |
  | Behavioral current source | circle with an arrow, the letter B beside it |
  | Diode | triangle against a straight bar |
  | Zener diode | diode with one end of the bar bent |
  | Schottky diode | diode with both ends of the bar hooked into an S shape |
  | LED | diode with two arrows pointing away |
  | NPN | bipolar transistor, emitter arrow pointing out |
  | PNP | bipolar transistor, emitter arrow pointing in |
  | N-channel MOSFET | insulated gate and broken channel, arrow pointing toward the channel |
  | P-channel MOSFET | insulated gate and broken channel, arrow pointing away from the channel |
  | Voltage-controlled voltage source | output circle with plus and minus; open control branch with an arrow and two pins |
  | Voltage-controlled current source | output circle with an arrow; open control branch with an arrow and two pins |
  | Current-controlled current source | output circle with an arrow; unbroken control branch with an arrowhead and two pins |
  | Current-controlled voltage source | output circle with plus and minus; unbroken control branch with an arrowhead and two pins |
  | Voltage-controlled switch | open contact driven by a box with two control pins |
  | Current-controlled switch | open contact driven by a control-current mark |
  | Op-amp | triangle with plus and minus inputs |

  The control-current mark is a short arrow beside the symbol. Controlled sources, waveform
  sources, Zener and Schottky diodes and MOSFETs follow the Qucs-S symbols in
  `../qucs_s/qucs/components/{vcvs,vccs,cccs,ccvs,ipulse,irect,diode,mosfet}.cpp` and
  `../qucs_s/qucs/spicecomponents/{vPWL,iPWL}.cpp`.
- **FR-003**: Items MUST be arranged in these labelled groups, in this order:
  - **Tools**: select, wire, node label, text block
  - **Passives**: resistor, capacitor, inductor, ground
  - **Sources**: DC, AC, pulse and piecewise-linear voltage sources; DC, AC, pulse and piecewise-linear current sources; behavioral voltage and current sources
  - **Semiconductors**: diode, Zener diode, Schottky diode, LED, NPN, PNP, N-channel MOSFET, P-channel MOSFET
  - **Controlled**: voltage-controlled voltage source, voltage-controlled current source, current-controlled current source, current-controlled voltage source, voltage-controlled switch, current-controlled switch, op-amp
- **FR-004**: Hovering over an item MUST show a tooltip with its full name and its keyboard shortcut if it has one. Each item's name MUST also be available to assistive technology.
- **FR-005**: Placing by click or by drag-and-drop (001 FR-008) MUST work for every component icon, and existing keyboard shortcuts for tools MUST keep working.
- **FR-006**: The active item MUST be highlighted, including when it was activated by a keyboard shortcut or a menu. Exactly one item is highlighted at a time.
- **FR-007**: Icons MUST remain legible in light and dark themes in their normal, hovered and highlighted states.
- **FR-008**: The panel MUST remain usable at any window size: items rearrange to fit the panel width, and the panel scrolls when the items do not fit its height.

**New components**

- **FR-009**: RigelSpice MUST add the following components, each with an automatically assigned unique designator (001 FR-009) using the element letter shown:

  | Component | Letter | Terminals |
  |-----------|--------|-----------|
  | Diode, Zener, Schottky, LED | D | anode, cathode |
  | NPN, PNP | Q | collector, base, emitter |
  | N-channel, P-channel MOSFET | M | drain, gate, source, and optionally bulk |
  | Current sources (DC, AC, pulse, piecewise-linear) | I | positive, negative |
  | Voltage sources (pulse, piecewise-linear) | V | positive, negative |
  | Behavioral voltage source | B | positive, negative |
  | Behavioral current source | B | positive, negative |
  | Voltage-controlled voltage source | E | two output, two control |
  | Voltage-controlled current source | G | two output, two control |
  | Current-controlled current source | F | two output, two control |
  | Current-controlled voltage source | H | two output, two control |
  | Ideal op-amp | X | non-inverting input, inverting input, output |

- **FR-010**: Source components MUST offer these parameters and defaults:
  - DC current source: DC value `1m`.
  - AC current source: as the AC voltage source (001 FR-010), with DC offset `0`, AC magnitude `1`, AC phase `0`, and sine offset `0`, amplitude `1m`, frequency `1k`, delay `0`, damping `0`, phase `0`.
  - Pulse source: initial value `0`; pulsed value `5` (voltage) or `1m` (current); delay `0`; rise time `1n`; fall time `1n`; pulse width `500u`; period `1m`; optional DC value, AC magnitude and AC phase.
  - Piecewise-linear source: an ordered list of at least two time and value pairs, default `(0, 0)` and `(1m, 5)` for voltage or `(1m, 1m)` for current; optional DC value, AC magnitude and AC phase. Users MUST be able to add and remove pairs.
  - Behavioral source: one required expression, default `0`, which gives the output voltage (`V=`) or output current (`I=`). It is passed to ngspice as typed and may use node voltages such as `v(a)` and `v(a,b)`, source currents, parameter names and ngspice functions.
- **FR-011**: Semiconductor components with a built-in model MUST offer these model parameters and defaults, and RigelSpice MUST generate the matching model definition:

  | Component | Parameters (default) |
  |-----------|----------------------|
  | Diode | `is` (`10f`), `rs` (`0`), `n` (`1`), `cjo` (`0`), `tt` (`0`) |
  | Zener diode | as the diode, plus `bv` (`5.1`), `ibv` (`1m`) |
  | Schottky diode | `is` (`1u`), `rs` (`0.5`), `n` (`1.05`), `cjo` (`0`), `tt` (`0`) |
  | LED | `is` (`1e-20`), `rs` (`2`), `n` (`2`), `cjo` (`0`), `tt` (`0`) |
  | NPN, PNP | `is` (`10f`), `bf` (`100`), `br` (`1`), optional `vaf`, `cje`, `cjc`, `tf` |
  | N-channel MOSFET | level 1: `vto` (`1`), `kp` (`200u`), `lambda` (`0`); instance `w` (`10u`), `l` (`1u`) |
  | P-channel MOSFET | level 1: `vto` (`-1`), `kp` (`100u`), `lambda` (`0`); instance `w` (`10u`), `l` (`1u`) |

  Every parameter in this table MAY be left empty. An empty parameter is not written to the
  netlist, so ngspice's own default applies.
- **FR-012**: Every semiconductor component MUST let the user choose between its built-in model and an external model given by name. With an external model, the netlist refers to that name, no model definition is generated for the component, and the built-in model parameters are not applied. Instance parameters (`w`, `l`) still apply.
- **FR-013**: MOSFETs MUST default to three terminals with the bulk connected to the source, and MUST let the user expose the bulk as a fourth terminal.
- **FR-014**: Controlled sources MUST offer one gain parameter: voltage gain (default `1`) for E, transconductance (default `1m`) for G, current gain (default `1`) for F, and transresistance (default `1k`) for H. F and H measure the control current through their two control pins, which connect to each other with no voltage drop. Positive control current enters the first control pin and leaves the second, as the symbol's arrow shows. RigelSpice MUST add the zero-volt sense source that ngspice needs, and the control current MUST appear in the results under a name that identifies the component. The current-controlled switch keeps naming a controlling voltage source (001 FR-010), which may be any voltage source kind.
- **FR-015**: The ideal op-amp MUST offer open-loop gain (default `100k`), input resistance (default `10meg`) and output resistance (default `10`). It needs no supply connections, its output is referenced to ground, and RigelSpice MUST generate whatever definitions the netlist needs for it.
- **FR-016**: Each new component MUST be drawn with a recognizable schematic symbol that shows its polarity or terminal roles (for example, diode direction, transistor type, source polarity or current direction, op-amp input signs), with its designator and main value (001 FR-011).
- **FR-017**: The parameter popup (001 FR-012 to FR-015) MUST work for every new component, including model choice, bulk terminal choice, behavioral expressions and time and value pairs. Value formats accepted for existing parameters MUST be accepted for new ones.
- **FR-018**: Every new component MUST support all editor operations that existing components support: move, rotate, mirror, delete, cut, copy, paste, undo and redo.

**Netlist, checks and files**

- **FR-019**: The generated netlist (001 FR-025) MUST contain, for each new component, a valid ngspice element line with its nodes in ngspice order, plus any model definitions, subcircuit definitions and sense sources it needs. Generated names MUST NOT collide with each other or with names used in text blocks or behavioral expressions, so a node an expression reads is one the user named with a label, ground, or one defined in a text block.
- **FR-020**: Pre-simulation checks (001 FR-030) MUST additionally warn about an F or H component whose control pins are on the same node, about a behavioral expression that reads, as `v(name)` or `v(name1,name2)`, a node that exists neither in the drawing nor in a text block, and about an external model name that is not defined in the drawing when no library or include line is present.
- **FR-021**: Saving and opening (001 FR-031) MUST preserve every new component with its variant, parameters, model choice and terminal form. Saved files MUST run directly in ngspice. Files saved by the previous version MUST still open unchanged.
- **FR-022**: Importing a hand-written netlist (001 FR-031a) MUST place these as symbols: `D`, `Q` and `M` elements whose model type can be determined from the netlist; `I` elements; `B` elements that consist of a single `V=` or `I=` expression; `V` and `I` elements with `PULSE` or `PWL` specifications that the components can represent; `E` and `G` elements in their linear gain form; and `F` and `H` elements in their linear gain form whose controlling source is a zero-volt DC source that controls nothing else. Such a sense source becomes the component's control pins, connected across the same two nodes, and its name is preserved so that references to its current keep working.
- **FR-023**: When an imported model uses only parameters offered by the built-in model (a MOSFET model may also state level 1), the device MUST take those values as its built-in model; parameters absent from the line MUST be left empty, so results do not change. Otherwise the device MUST refer to the model by name and the model line MUST be kept verbatim. Imported diodes appear as general-purpose diodes.
- **FR-024**: Any imported line that cannot be represented exactly, including subcircuit calls, nonlinear or expression forms of `E`, `F`, `G` and `H` elements, and unsupported options, MUST be kept verbatim and reported, as 001 FR-031a requires.
- **FR-025**: A value that the popup accepts as a parameter name without braces MUST simulate with that parameter's value, in every value field of every component, including the existing ones. For resistance, capacitance and inductance this applies when a `.param` line in a text block defines the name; a name that a `.model` line defines keeps referring to that model. Files saved by the previous version that contain such names MUST open unchanged and simulate correctly.

### Key Entities

- **Panel Item**: an entry in the right-hand panel (component or tool). Has an icon, a name, a group and optionally a shortcut.
- **Component** (extended): now also diodes, transistors, current sources, pulse and piecewise-linear sources, controlled sources and the op-amp.
- **Device Model**: the electrical description of a semiconductor component. Either built in (editable parameter values owned by the component) or external (a name defined in a text block or library file).
- **Waveform Point**: one time and value pair of a piecewise-linear source.
- **Behavioral Expression**: the user's ngspice formula that sets the output of a behavioral source, possibly reading node voltages and source currents.
- **Control Reference**: the designator of the voltage source whose current drives a current-controlled switch.
- **Sense Source**: the zero-volt source RigelSpice adds across the control pins of a current-controlled source to measure its control current.
- **Generated Definition**: a model or subcircuit that RigelSpice adds to the netlist on behalf of components.

## Success Criteria *(mandatory)*

### Measurable Outcomes

- **SC-001**: In a window of 1280 × 720, all 33 panel items (29 components and 4 tools) are visible without scrolling.
- **SC-002**: A user who knows schematic symbols identifies the intended component from its icon, without hovering, for at least 90 % of the items, and any item with its tooltip in under 5 seconds.
- **SC-003**: For every new component, the generated netlist runs in ngspice and gives the same results as an equivalent hand-written netlist (values matching within 0.1 %).
- **SC-004**: With default values at 10 mA forward current, simulated forward voltage is 0.6–0.8 V for the diode, 0.2–0.4 V for the Schottky diode and 1.8–2.4 V for the LED; the default Zener holds 5.0–5.3 V at 5 mA reverse current.
- **SC-005**: A user can draw and simulate a half-wave rectifier, a common-emitter amplifier, a CMOS inverter and an inverting op-amp amplifier without typing any element, model or subcircuit line, each in under 5 minutes.
- **SC-006**: A circuit containing every component kind is restored with 100 % of its components, parameters, model choices, positions and wires after saving and reopening.
- **SC-007**: Every file in a reference set of at least 5 additional hand-written netlists kept with the project, covering every new element kind, external and built-in models and unsupported forms, opens with every supported element placed as a symbol and simulates with the same results as the original.
- **SC-008**: Editing actions still take effect visibly within 100 ms for a schematic of 200 components that includes the new kinds (001 SC-009).
- **SC-009**: In every value field of every component, a parameter name without braces gives the same simulation results as the number it stands for (within 0.1 %).

## Assumptions

- The user agreed to the previously proposed scope, the icon panel and Priority 1 components, and then added behavioral sources. Out of scope for this feature are coupled inductors and transformers, JFETs, generic subcircuit components, transmission lines and potentiometers (candidates for a later feature), and also lossy and coupled lines, MESFETs, Verilog-A devices and code models. All can still be written in text blocks.
- This feature supersedes the 001 assumption that current sources and semiconductors are out of scope, and the 001 scenario that treats a diode as an unsupported element on import.
- Icons are monochrome line drawings in the style of the editor symbols; the panel offers no option to switch back to names, since tooltips provide them. Group labels remain written.
- Built-in model defaults are generic textbook values, not models of particular commercial parts. Part-specific accuracy comes from external models.
- Vendor parts supplied as subcircuits cannot be assigned to these components; that needs the generic subcircuit component, which is out of scope.
- The op-amp is a linear ideal model without supply rails, output saturation or bandwidth limit.
- MOSFET built-in models use ngspice level 1. Other levels are available through external models.
- Controlled sources are linear with a single gain. Polynomial, table and expression forms are written in text blocks.
- RigelSpice does not check behavioral expressions beyond the node names of FR-020; ngspice reports other errors. Users are expected to label the nodes that expressions read.
- Behavioral sources offer no options besides the expression, such as temperature coefficients, and no behavioral resistors, capacitors or inductors.
- Pulse sources do not offer a pulse count, and piecewise-linear sources do not offer repeat or delay options or reading points from a file.
- Opening a file saved by this version in an older version of RigelSpice is not required to work.
- Text blocks in existing documents that contain element lines for newly supported kinds stay as text; they are not converted automatically.
- A resistance, capacitance or inductance named by a parameter that only an included file defines still needs braces (`{rload}`), because RigelSpice does not read included files.
- ngspice 47 on Linux remains the reference environment.
