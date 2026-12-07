# Feature Specification: Polarized Capacitor Symbol

**Feature Branch**: `feature/missing-capacitor-polarized-icon`

**Created**: 2026-12-07

**Status**: Draft

**Input**: User description: "Add a polarized capacitor symbol to RigelSpice. When the capacitor shortcut `C` is pressed twice, the tool changes to the polarized icon."

## Context

RigelSpice has one capacitor symbol, two plain parallel plates. Electrolytic and tantalum
capacitors are drawn differently in every schematic convention: one straight plate, one curved
plate, and a `+` mark at the positive pin. A designer who ports a circuit that uses such
capacitors (for example the Qucs-S JFET cascode amplifier) cannot reproduce the drawing, and a
reader of the schematic cannot tell which side of the part must be at the higher voltage.

ngspice has no polarized capacitor. A polarized capacitor is the same `C` element as a plain one,
so this feature changes the drawing, not the simulation. Modeling of series resistance (ESR),
leakage, or reverse-voltage failure is out of scope: a designer who needs them adds ordinary
resistors and inductors around the capacitor.

## User Scenarios & Testing *(mandatory)*

### User Story 1 - Place a Polarized Capacitor (Priority: P1)

A designer drawing an amplifier chooses the polarized capacitor in the component panel, places it
on the canvas, wires it, sets its capacitance, and simulates. The drawing shows the curved plate
and a `+` mark at the positive pin, and the simulation gives the same result as with a plain
capacitor of the same value.

**Why this priority**: This is the whole feature: without the part there is nothing else to
deliver.

**Independent Test**: Draw a source, a resistor and a polarized capacitor as a low-pass filter,
run an AC simulation, and compare the response with the same circuit drawn with a plain
capacitor. The two responses are identical.

**Acceptance Scenarios**:

1. **Given** an empty circuit, **When** the designer chooses the polarized capacitor in the
   component panel and clicks the canvas, **Then** a capacitor with one straight plate, one curved
   plate and a `+` mark at the positive pin is placed with a designator (`C1`).
2. **Given** a placed polarized capacitor, **When** the designer opens its parameters, **Then**
   the same fields as for a plain capacitor appear: **Capacitance** and the optional initial
   voltage **IC**.
3. **Given** a circuit with a polarized capacitor and the same circuit with a plain capacitor of
   equal value, **When** both are simulated, **Then** every signal is identical.
4. **Given** a placed polarized capacitor, **When** the designer rotates or mirrors it, **Then**
   the `+` mark stays at the same pin and the symbol stays readable.
5. **Given** a polarized capacitor with an initial voltage IC, **When** a transient analysis uses
   initial conditions, **Then** IC applies from the positive pin to the other pin.

---

### User Story 2 - Reach It With the `C` Key (Priority: P1)

A designer who works from the keyboard presses `C` and gets a plain capacitor attached to the
pointer. Pressing `C` again changes the attached part to the polarized capacitor, and pressing it
once more returns to the plain capacitor. This is the same "press again for the next variant"
behavior that `D`, `Q`, `M` and `J` already have.

**Why this priority**: The shortcut system is how designers place parts quickly; the new part
must be reachable the same way as its siblings.

**Independent Test**: With the schematic focused, press `C` once, then twice, then three times,
and check which symbol is attached each time.

**Acceptance Scenarios**:

1. **Given** the schematic has the keyboard and no other tool is active, **When** the designer
   presses `C` once, **Then** a plain capacitor is attached to the pointer.
2. **Given** a plain capacitor is attached by the `C` key, **When** the designer presses `C`
   again, **Then** the attached part becomes the polarized capacitor.
3. **Given** the polarized capacitor is attached by the `C` key, **When** the designer presses
   `C` again, **Then** the attached part becomes the plain capacitor.
4. **Given** a capacitor is attached, **When** the designer clicks the canvas, **Then** a copy of
   the shown variant is placed and the part stays attached; `Esc` returns to Select.
5. **Given** any other tool or part is active, **When** the designer presses `C`, **Then** that
   tool ends without losing work and a plain capacitor is attached (first press of a new cycle).
6. **Given** a text field, text block or dialog has focus, **When** the designer presses `C`,
   **Then** nothing is attached.

---

### User Story 3 - Save, Reopen and Import (Priority: P2)

A designer saves a circuit that holds polarized capacitors, closes it, and opens it again: the
symbols are still polarized, with their `+` marks at the same pins. A circuit opened from a plain
netlist keeps its capacitors plain.

**Why this priority**: Without persistence the part would turn plain at every reopening, but the
part is useful in a session before that works.

**Independent Test**: Save a circuit with one plain and one polarized capacitor, reopen it, and
check that each keeps its kind; run the saved file with `ngspice -b` and check that it simulates.

**Acceptance Scenarios**:

1. **Given** a circuit with a polarized capacitor, **When** it is saved and reopened, **Then** the
   capacitor is still polarized with the same value, IC, position, rotation and mirroring.
2. **Given** a saved file, **When** it is read by ngspice directly, **Then** the polarized
   capacitor is an ordinary capacitor element line and the file simulates.
3. **Given** a netlist with a capacitor line and no hint that it is polarized, **When** it is
   imported, **Then** the capacitor is a plain capacitor.
4. **Given** a file written with the polarized hint, **When** it is opened, **Then** the capacitor
   is polarized, and the positive pin is the first pin of the element line.
5. **Given** a file saved by this version with a polarized capacitor, **When** an older version
   opens it, **Then** the older version refuses it with the message it already uses for newer
   files, instead of opening it with the part missing or plain.

---

### User Story 4 - Find It in the Documentation (Priority: P3)

A designer reads the manual to learn what the `C` key and the new panel icon do, and the
shortcut table lists the repeated-press cycle for the capacitor.

**Why this priority**: Documentation is required for every user-visible change in this project
but does not block use of the feature.

**Independent Test**: Read the manual's component and shortcut pages and find the polarized
capacitor and its key.

**Acceptance Scenarios**:

1. **Given** the manual's components page, **When** the designer looks up the capacitor, **Then**
   the polarized variant is described, with the statement that it simulates exactly like the
   plain one.
2. **Given** the manual's shortcut table, **When** the designer looks up `C`, **Then** it reads
   "attach a capacitor; again: polarized capacitor".
3. **Given** the keyboard-shortcut contract of the missing-parts feature, **When** it is read,
   **Then** the `C` row matches the manual.

### Edge Cases

- A polarized capacitor wired backwards (positive pin at the lower voltage): the simulation runs
  normally, because the simulator has no notion of polarity; no error or warning is raised.
- A designer wants to turn a placed plain capacitor into a polarized one: as for every other
  family (NPN/PNP, N-/P-JFET), the part is deleted and the other kind placed; changing the kind
  in the parameter popup is out of scope.
- Rotation by 0, 90, 180 and 270 degrees, and mirroring: the `+` mark and the curved plate stay
  on the positive side, and the mark never overlaps a wire end or the designator.
- Copy, paste, duplicate, undo and redo keep the kind of the capacitor.
- A netlist whose capacitor line has a parameter expression or a `.param` name as value is
  imported as before; the kind is not affected.
- The `C` key pressed with a modifier (`Ctrl+C` is copy) never attaches a capacitor.
- A semiconductor capacitor model (`C` element with a `.model` line) is not affected.

## Requirements *(mandatory)*

### Functional Requirements

- **FR-001**: The component panel MUST offer a polarized capacitor next to the plain capacitor,
  with its own icon and a tooltip that names it and shows its shortcut.
- **FR-002**: The polarized capacitor symbol MUST show one straight plate, one curved plate and a
  `+` mark at the positive pin, with its designator and value shown as for the plain capacitor.
- **FR-003**: The polarized capacitor MUST have the same parameters as the plain capacitor:
  capacitance, and an optional initial voltage IC.
- **FR-004**: A polarized capacitor MUST produce the same simulation element line and the same
  results as a plain capacitor with the same parameters.
- **FR-005**: The positive pin MUST be the first pin of the element line, so that IC and the
  direction of any current measured through the part follow the plain capacitor's convention.
- **FR-006**: Pressing `C` with the schematic focused and no text entry active MUST attach a
  plain capacitor; pressing `C` again while that capacitor is attached MUST change it to the
  polarized capacitor; pressing it again MUST return to the plain capacitor.
- **FR-007**: The `C` key MUST follow the existing rules for part keys: it is ignored with a
  modifier, when a text field, text block or dialog has focus; it ends any other active tool
  without losing work; a click places a copy and keeps the part attached; `Esc` returns to Select.
- **FR-008**: The polarized capacitor MUST rotate, mirror, copy, paste, move, delete, and undo and
  redo like every other part, keeping the `+` mark at the positive pin.
- **FR-009**: The kind of a capacitor (plain or polarized) MUST be stored in the saved circuit
  file and restored on opening.
- **FR-010**: A saved file MUST remain an ordinary netlist that ngspice runs directly.
- **FR-011**: A circuit that contains a polarized capacitor MUST be refused by older versions of
  the program that cannot show it, as for earlier new parts; a circuit without one MUST still be
  written so that older versions open it.
- **FR-012**: Opening a netlist MUST keep a capacitor plain unless the file states that it is
  polarized.
- **FR-013**: (withdrawn: kind change in the parameter popup, see Edge Cases)
- **FR-014**: The manual's components and shortcut pages, and the shortcut contract of the
  missing-parts feature, MUST describe the polarized capacitor and the `C` key cycle.
- **FR-015**: The feature MUST NOT change how existing circuits, examples or saved files
  containing plain capacitors open, display or simulate.

### Key Entities

- **Capacitor kind**: a property of a capacitor, either plain or polarized. It changes the symbol
  and nothing else. It is kept in the saved file.
- **Positive pin**: the first pin of a capacitor, marked with `+` on the polarized symbol.

## Success Criteria *(mandatory)*

### Measurable Outcomes

- **SC-001**: A designer can place a polarized capacitor in under 5 seconds from the keyboard
  (`C`, `C`, click) and under 10 seconds from the panel.
- **SC-002**: For a set of at least three reference circuits (low-pass filter, coupling capacitor
  in an amplifier, initial-voltage discharge), results with a polarized capacitor equal results
  with a plain capacitor to the last printed digit.
- **SC-003**: 100% of polarized capacitors survive a save and reopen with the same kind, value,
  IC, position, rotation and mirroring.
- **SC-004**: 100% of netlists with capacitors and no polarized hint open with plain capacitors,
  and every existing example circuit still opens and runs as before.
- **SC-005**: In all eight orientations (four rotations, with and without mirroring) the `+` mark
  is visible, stays at the positive pin and does not overlap a wire end, as judged in a visual
  check of each.
- **SC-006**: A designer unfamiliar with the program finds the polarized capacitor from the
  manual's shortcut table within one minute.

## Assumptions

- The polarized capacitor is an additional kind of the capacitor, shown as its own item in the
  component panel group of passive parts; there is still one plain capacitor.
- The `C` key cycle has two entries (plain, polarized); no other capacitor variants are planned.
- The symbol follows the common schematic convention: straight plate at the positive pin, curved
  plate at the other, `+` beside the straight plate.
- The saved-file marker for the kind and the file-format version change follow the pattern used
  for the JFET and transformer parts (a kind hint on the part line and a higher version only when
  such a part is present).
- Series resistance, leakage, polarity violation warnings and other electrolytic effects are out
  of scope; a designer models them with ordinary elements.
- The Qucs-S example that motivates the feature (JFET cascode amplifier) is not part of this
  feature, but it can be ported as an example afterwards.
