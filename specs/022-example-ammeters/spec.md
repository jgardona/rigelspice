# Feature Specification: Ammeters in the Ported Examples

**Feature Branch**: `022-example-ammeters`

**Created**: 2026-12-04

**Status**: Draft

**Input**: User description: "We have examples that were ported using a voltage source as an ammeter (0 V source). Now that the tool has probes, enhance those examples by removing these ammeter sources and adding probes instead."

## User Scenarios & Testing *(mandatory)*

### User Story 1 - See the meter on the drawing (Priority: P1)

A user opens a ported example and sees an ammeter wherever the circuit measures a current, in place
of a voltage source of 0 V that looks like part of the circuit.

**Why this priority**: it is the point of the change: the drawing says what is measured.

**Independent Test**: open each listed example and compare the drawing with the table below.

**Acceptance Scenarios**:

1. **Given** a listed example, **When** the user opens it, **Then** an ammeter stands in each place
   where a 0 V ammeter source stood, and no such source remains.
2. **Given** a listed example, **When** the user runs it, **Then** every current has the same value
   and sign as before.
3. **Given** the bias point of a listed example that runs an operating point and shows its values,
   **When** the run ends, **Then** each ammeter shows its current under its symbol.

---

### User Story 2 - Read the current under the meter's name (Priority: P2)

A user follows the instructions written in an example and finds the signals they name.

**Why this priority**: renaming the part renames its signal; stale text or scripts would break the
example.

**Independent Test**: run each listed example and check every signal named in its texts.

**Acceptance Scenarios**:

1. **Given** an example whose script computes results from a measured current, **When** it runs,
   **Then** the same results appear, with no error in the output log.
2. **Given** a text in an example that names a current signal or "the current probe", **When** the
   user reads it, **Then** it names the ammeter and its signal as they now are.
3. **Given** the list of examples, **When** the user reads the differences of a listed example,
   **Then** it no longer says that the current probe is a 0 V source.

### Edge Cases

- A 0 V source that is not an ammeter stays: a source with an AC or time-varying part, a source
  whose value a script sets (V3 of the distortion example), and a sensing source that a controlled
  source depends on (the transformer example).
- A current that the example measures through a real source (Thevenin, Norton, resonance and
  impedance examples) stays as it is.
- Current direction: the ammeter is oriented so that the sign does not change.
- The larger ammeter symbol must not overlap parts, wires or texts of the drawing.

## Requirements *(mandatory)*

### Functional Requirements

- **FR-001**: Each 0 V ammeter source in these 17 examples MUST be replaced by an ammeter:

  | Category | Examples | Ammeter source |
  |----------|----------|----------------|
  | B Sources | tunnel-diode-b-source | VPr1 |
  | Devices | bjt-dc-curves, bjt-temperature-sweep, bjt-temper-sweep, diode-sweep, diode-double-sweep | VPr1 |
  | Devices | bjt-characteristics | VIc |
  | General Electronics | 2n3904-follower | VPr1, VPr3, VPr4 |
  | General Electronics | dac-output-filter | VNeg, VPos |
  | NGspice features | parameter-sweep | VPr1 |
  | Passive Circuits | wheatstone-bridge | V2 |
  | RF | distortion, bjt-fourier, bjt-noise, bjt-load-sweep, bjt-amplifier, rcl-resonance | VPr1 |

- **FR-002**: Each ammeter MUST keep the position in the circuit, the connections and the current
  direction of the source it replaces.
- **FR-003**: Every analysis, script result and named signal of a listed example MUST give the
  same values as before.
- **FR-004**: Scripts and texts inside the examples MUST use the ammeters' signal names.
- **FR-005**: The list of examples MUST be updated, including its recorded differences.
- **FR-006**: Each changed drawing MUST remain tidy: no overlapping parts, wires or texts.
- **FR-007**: Automated checks MUST fail if a listed example again contains a 0 V ammeter source
  or names a signal that its run does not produce.
- **FR-008**: The application's behavior MUST NOT change, except as FR-009 requires.
- **FR-009**: A script that names a meter's element, such as `i(vam1)`, MUST read that meter. A
  mention alone MUST NOT rename the element; an element of that name defined by the user still
  does. (Added 2026-12-04, approved by the user: the conversion exposed this defect.)

## Success Criteria *(mandatory)*

### Measurable Outcomes

- **SC-001**: All 17 listed examples show ammeters; none has a 0 V source used only as an ammeter.
- **SC-002**: All 17 run without errors, and every current matches its earlier value, with the same
  sign, within the simulator's tolerance.
- **SC-003**: No text, script or list entry refers to a removed source.

## Assumptions

- "Probes" means the Ammeter instrument, since the sources measure current. Voltmeters are not
  added where the original read a voltage from a node name.
- Ammeters get names that say what they measure where the source had one (such as Neg, Pos, Ic),
  and the default names otherwise. Signal names therefore change.
- The teaching examples of the simulation guide stay as they are: they explain the 0 V source
  technique itself.
- The manual needs a change only if it shows or describes one of the listed examples. The icon and
  thumbnail are reviewed as the constitution requires.
- This changes no interface element, so no new frame time test is needed.
