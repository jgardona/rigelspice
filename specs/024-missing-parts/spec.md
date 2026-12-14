# Feature Specification: Missing Parts and Part Shortcuts

**Feature Branch**: `feature/add-missing-parts`

**Created**: 2026-12-06

**Status**: Draft

**Input**: User description: "I had created this branch feature/add-missing-parts for the item 5: Add missing parts. So, we can add the transformers, the jfets and transmission lines. We can follow the qucs-s source code."

**Added 2026-12-06**: "I would like to add in this spec, to develop also some keyboards shortcuts for resistors, transistors, mosfets, grounds like other simulators do. This makes the workflow easier to perform." Decision of the maintainer on key conflicts: keys in the style of other simulators, so the existing `R`, `L` and `M` shortcuts move (see User Story 4).

## Context

Today a designer who needs a transformer, a junction field-effect transistor (JFET) or a
transmission line must write its lines by hand in a text block. The part then has no symbol on the
drawing, cannot be wired like other parts, and does not appear in the component panel. The manual
lists this under "Limits".

Qucs-S, the program whose symbols, parameter sets and model library RigelSpice already follows,
offers all three families as ordinary parts: an ideal transformer, an ideal symmetrical
transformer, mutual inductors (two and three coupled inductors), an n-channel and a p-channel
JFET, and an ideal transmission line with two or four terminals. This feature brings these parts
to RigelSpice, with the same parameters and behavior as in Qucs-S wherever ngspice can express
them.

## User Scenarios & Testing *(mandatory)*

### User Story 1 - Place a Transformer or Coupled Inductors (Priority: P1)

A designer building a power supply or an isolation stage picks a transformer from the component
panel, drops it on the canvas, wires its terminals, sets its turns ratio (or its inductances and
coupling), and simulates. The voltage on the secondary side follows the ratio.

**Why this priority**: Transformers are the most requested of the missing parts, they appear in
nearly every power and RF example, and they have no workaround other than text blocks.

**Independent Test**: Draw a source, a transformer with ratio 2 and a resistor load, run a
transient simulation, and check that the load voltage has the expected ratio to the source
voltage.

**Acceptance Scenarios**:

1. **Given** the component panel, **When** the user looks at it, **Then** it offers an ideal
   transformer, an ideal symmetrical (center-tapped) transformer, two mutual inductors and three
   mutual inductors, each with a symbol that shows its terminals.
2. **Given** an ideal transformer on the canvas, **When** the user sets its ratio and simulates,
   **Then** the secondary voltage equals the primary voltage divided by the ratio.
3. **Given** two mutual inductors with inductances and a coupling factor, **When** the user
   simulates a circuit that drives the first, **Then** a voltage appears at the second, and a
   coupling of 0 gives none.
4. **Given** a symmetrical transformer with a tapped secondary, **When** the user simulates,
   **Then** the two halves of the secondary give voltages according to their own ratios.
5. **Given** any of these parts, **When** the user rotates, mirrors, copies, deletes, undoes and
   redoes it, **Then** it behaves as every other part does and keeps its parameters.

---

### User Story 2 - Place a JFET (Priority: P2)

A designer building an amplifier, a switch or a current source picks an n-channel or p-channel
JFET, wires its drain, gate and source, edits its parameters in the popup, and simulates. The
device curves follow the parameters.

**Why this priority**: JFETs are a standard analog building block and the only common
semiconductor still missing from the panel.

**Independent Test**: Draw a JFET with a drain supply and a swept gate voltage, run a DC sweep, and
check that the drain current follows the threshold voltage and transconductance that were set.

**Acceptance Scenarios**:

1. **Given** the component panel, **When** the user looks at it, **Then** it offers an n-channel
   and a p-channel JFET with their symbols.
2. **Given** a JFET, **When** the user opens its popup, **Then** it lists the same main
   parameters as Qucs-S (threshold voltage, transconductance coefficient, channel-length
   modulation, source and drain resistance, junction capacitances, area) with defaults and units.
3. **Given** a JFET with edited parameters, **When** the user simulates, **Then** the drain
   current responds to the edited values.
4. **Given** the model library, **When** a JFET model exists in it, **Then** the popup offers it
   for the JFET symbols, as it already does for diodes, bipolar transistors and MOS transistors.
5. **Given** a saved circuit with a JFET, **When** the user reopens it, **Then** the part and all
   its parameters are unchanged.

---

### User Story 3 - Place a Transmission Line (Priority: P3)

A designer working on cables, interconnects or RF circuits places a transmission line, sets its
characteristic impedance and physical length, and simulates. A signal sent into one end appears at
the other after the delay that the length gives, and mismatched ends cause reflections.

**Why this priority**: It serves a smaller group of designers than the other two, and it is the
part where ngspice supports less than Qucs-S does.

**Independent Test**: Drive a line of 50 ohm and a known length from a matched source into a
matched load, run a transient simulation, and check that the output edge arrives after the
expected delay. Then mismatch the load and check that a reflection returns.

**Acceptance Scenarios**:

1. **Given** the component panel, **When** the user looks at it, **Then** it offers a
   transmission line with two terminals and one with four terminals.
2. **Given** a line with impedance and length, **When** the user simulates a transient, **Then**
   the delay between input and output edges equals the length divided by the speed of light.
3. **Given** a line, **When** the user runs an AC analysis, **Then** the response shows the
   phase shift of that length.
4. **Given** a line with a load different from its impedance, **When** the user simulates,
   **Then** a reflection is visible at the input.
5. **Given** a line with a loss value, **When** the user opens or saves the circuit, **Then** the
   value is kept, and the user is told that the simulator treats the line as lossless.

---

### User Story 4 - Place Common Parts with One Key (Priority: P2)

A designer draws a circuit without leaving the keyboard. Pressing a letter attaches the matching
part to the pointer, a click places it, and `Esc` returns to Select, as other simulators do: `R` for a
resistor, `C` for a capacitor, `L` for an inductor, `G` for a ground, `D` for a diode, `Q` for a
bipolar transistor and `M` for a MOS transistor. Pressing the same letter again while the part is
attached cycles through its variants (for the diode kinds, NPN and PNP, N-channel and P-channel), so no menu or panel click is needed.

**Why this priority**: The request is to make the workflow faster. It also settles which keys
the new parts of this feature use, so it is decided together with them. It is independent of
stories 1 to 3 and delivers value alone.

**Independent Test**: With the canvas focused, press `R`, click twice, press `Esc`, and find two
resistors placed; then do the same for each other key and for the cycling.

**Acceptance Scenarios**:

1. **Given** the canvas has focus and Select is active, **When** the user presses `R`, **Then** a
   resistor is attached to the pointer, and each click places one more until `Esc` is pressed.
2. **Given** a part is attached, **When** the user presses its key again, **Then** the next
   variant is attached (for example NPN, then PNP), and after the last the first returns.
3. **Given** the keys `C`, `L`, `G`, `D`, `Q` and `M`, **When** each is pressed, **Then** a
   capacitor, an inductor, a ground, a diode, a bipolar transistor and a MOS transistor is
   attached.
4. **Given** the user is typing in a field, a text block or a dialog, **When** they press a part
   key, **Then** nothing is placed and the text is typed normally.
5. **Given** the component panel, **When** the user hovers a part that has a key, **Then** the
   tooltip, the menu entry and the manual's shortcut table all name that key.
6. **Given** the old shortcuts, **When** the user presses `Ctrl+R`, **Then** the selection is
   rotated; **When** the user presses `N`, **Then** the Node Label tool is chosen; **When** the
   user presses `Ctrl+M`, **Then** the selection is mirrored.
7. **Given** a part is attached, **When** the user presses `Ctrl+R`, **Then** the part that is
   about to be placed is rotated, as the unmodified key did before.

---

### Edge Cases

- A transformer ratio, inductance, impedance or length of zero, a negative value, or a coupling
  outside the range from 0 to 1 is reported before the run, naming the part and the parameter,
  instead of reaching ngspice as an obscure error.
- A transformer with a floating secondary, or coupled inductors with no path to ground, is
  reported by the checks that exist before a run, as it is for other parts.
- Transformer and inductor values may be `.param` names or `{…}` expressions, as for every other
  part.
- Several transformers or lines in one circuit get distinct names and never collide with
  existing parts or with each other.
- Pins named by the symbol are shown in the same places the pin-name feature shows them for other
  parts, and the primary/secondary dot convention is visible on the symbol.
- A hand-written netlist that already holds a transformer, coupling statement, JFET or
  transmission line is imported as the new part where it fits, and stays as text where it does
  not, as it does today for other elements.
- A part key pressed while a wire is being drawn, a painting is being drawn, or a selection is
  being dragged first finishes or cancels that action, then attaches the part; nothing is
  lost.
- A part key pressed with `Ctrl`, `Alt` or `Meta` held is not a part key; `Ctrl+C` stays copy and
  `Ctrl+R` stays rotate.
- Non-Latin keyboard layouts place a part by the key's printed letter when the layout has one,
  and otherwise by its position; the manual states which.
- Files saved before this feature still open unchanged; a file that holds a new part needs a
  version of RigelSpice that has it, and an older version says so instead of failing silently.

## Requirements *(mandatory)*

### Functional Requirements

- **FR-001**: The component panel MUST offer these parts, each with its own symbol: ideal
  transformer, ideal symmetrical transformer, two mutual inductors, three mutual inductors,
  n-channel JFET, p-channel JFET, transmission line, and four-terminal transmission line.
- **FR-002**: Each part MUST be placed, wired, selected, moved, rotated, mirrored, copied,
  deleted and restored by undo and redo exactly as the existing parts are.
- **FR-003**: Each part MUST have a popup that edits its parameters, with the names, units and
  defaults of the matching Qucs-S part.
- **FR-004**: The ideal transformers MUST use a turns ratio (one per winding for the symmetrical
  one); the mutual inductors MUST use their inductances and coupling factors; the JFETs MUST use
  the Qucs-S parameter set; the lines MUST use impedance, length, loss and temperature.
- **FR-005**: A simulation of a circuit that holds any of these parts MUST run without the user
  writing any line in a text block, and its results MUST agree with the ideal behavior of the
  part: ratio for transformers, coupling for mutual inductors, device curves for JFETs, delay and
  reflection for lines.
- **FR-006**: The ideal transformers MUST work in transient, AC and operating-point analyses.
- **FR-007**: The transmission line MUST turn its physical length into a delay using the speed of
  light, as Qucs-S does.
- **FR-008**: A loss value on a line MUST be accepted and saved, and the user MUST be told that it
  has no effect in the simulation, in the popup and in the checks before a run.
- **FR-009**: Parameter values MUST accept SPICE number suffixes, `.param` names and `{…}`
  expressions, and values that cannot work (zero or negative impedance, length, ratio or
  inductance, coupling outside 0 to 1) MUST be reported before the run with the part and
  parameter named.
- **FR-010**: JFET popups MUST offer models from the model library that fit JFET symbols, and the
  user's own models by name, in the same way as the other semiconductors.
- **FR-011**: The new parts MUST be saved in the circuit file and restored on opening, MUST keep
  files readable by `ngspice -b`, and MUST NOT change how files saved before this feature are read.
- **FR-012**: Importing a hand-written netlist MUST recognize transformer, coupling, JFET and
  transmission-line elements as the new parts where they fit, and keep other lines as text.
- **FR-013**: The new parts MUST appear in the user manual (component list, parameter tables and
  a worked example for each family) and in the list of limits, which MUST be updated.
- **FR-014**: The example folder MUST gain at least one working circuit for each family: a
  transformer circuit, a JFET amplifier or curve tracer, and a transmission-line circuit.
- **FR-015**: These keys MUST attach a part for placing, with no modifier held: `R` resistor,
  `C` capacitor, `L` inductor, `G` ground, `D` diode, `Q` bipolar transistor, `M` MOS
  transistor, `J` JFET and `T` transformer. `V` and `I` MUST attach a voltage and a current source.
- **FR-016**: Pressing the key of the attached part again MUST cycle its variants: the diode
  kinds (general, Zener, Schottky, light-emitting), NPN and PNP, N- and P-channel MOS, N- and
  P-channel JFET, voltage and current source kinds, and the transformer and mutual-inductor kinds.
  A key with a single part, such as `G` for the one ground symbol, needs no cycling.
- **FR-017**: The old unmodified shortcuts MUST change to make room: rotate keeps `Ctrl+R` only,
  Node Label becomes `N`, and mirror becomes `Ctrl+M`. `W` (wire), `F` (fit) and `Esc` stay.
  Menu entries, tooltips, the component panel and the manual MUST show the new keys.
- **FR-018**: Part keys MUST be ignored while text is being typed and while a dialog is open,
  as the existing schematic shortcuts are.
- **FR-019**: A part key MUST work the same whether the previous tool was Select, Wire, Label, a
  painting tool or another part.
- **FR-020**: The shortcut table in the manual and the list of keys in the menus MUST be updated
  in the same change, and release notes MUST say that `R`, `L` and `M` changed meaning.
- **FR-021**: Out of scope for this feature: lossy, coupled, microstrip, coaxial, twisted-pair and
  other physical line models, magnetic cores with saturation, and a symbol editor.

### Key Entities

- **Transformer**: an ideal two-winding device with a turns ratio; a symmetrical variant has two
  ratios for a center-tapped secondary.
- **Mutual inductors**: two or three inductors with their own inductances and coupling factors
  between pairs.
- **JFET**: an n-channel or p-channel junction transistor with drain, gate and source terminals,
  a parameter set and an optional library model.
- **Transmission line**: an ideal line with impedance and length, with two terminals or with
  four (separate signal and return at each end).

## Success Criteria *(mandatory)*

### Measurable Outcomes

- **SC-001**: A user can build and simulate a transformer circuit entirely from the panel and
  popups, without a text block, in under 3 minutes.
- **SC-002**: In every acceptance scenario, simulated results agree with the expected ideal value
  (ratio, coupling, delay, device current) within 1 percent.
- **SC-003**: Every part in the new set passes the same editing checks as existing parts:
  place, wire, rotate, mirror, copy, delete, undo, redo, save and reopen, with no loss of
  parameters.
- **SC-004**: All existing example circuits and saved files keep opening and producing the same
  results as before this feature.
- **SC-005**: Each family has at least one example circuit that runs from open to plotted result
  with one key press.
- **SC-006**: A circuit with an invalid value on a new part is stopped before the run with a
  message that names the part and the parameter in 100 percent of the tested cases.
- **SC-007**: A user can place ten resistors, capacitors and grounds in a circuit using only the
  keyboard for part choice, in at least 30 percent less time than by clicking the panel.
- **SC-008**: After the change no unmodified key has two meanings, and every key in the manual's
  shortcut table is tested.

## Assumptions

- The behavior and parameter names follow the Qucs-S parts (`transformer`, `symtrafo`, `mutual`,
  `mutual2`, `jfet`, `tline`, `tline_4port`) wherever ngspice can express them; where ngspice
  cannot (line loss), the value is kept and reported as having no effect.
- The Qucs-S ideal transformer is a small helper circuit supplied with Qucs-S rather than a
  built-in ngspice element; the feature supplies an equivalent, so that circuit files remain
  runnable by `ngspice -b` without extra installed files.
- Symbols are drawn in the style of the existing parts, translated from Qucs-S with the credit
  that the project already gives.
- The model library gains no new JFET parts in this feature; it offers those already present, if
  any.
- Support for lossy lines and for coupled or physical line models, and for the other Qucs-S
  families that remain, is left to later features.
- The keys are taken from a published article that lists `C`, `R`, `G`, `W` and `N`; the
  others (`L`, `D`, `Q`, `M`, `J`, `T`, `V`, `I`) are this project's choice in the same style and
  can be changed during planning without altering the scope.
- Moving `R`, `L` and `M` is a deliberate break with earlier versions, chosen by the maintainer;
  no setting to restore the old keys is part of this feature.
- The transmission line has no key, because it is rarely placed.
- The file format gets a minor version step, as earlier part additions did, and older files keep
  working.
