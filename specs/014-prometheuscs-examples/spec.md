# Feature Specification: prometheuscs Examples

**Feature Branch**: `feature/bring-prometheus-examples`

**Created**: 2026-12-01

**Status**: Draft

**Input**: User description: "Bring the prometheuscs example circuits into RigelSpice and adapt them: port every circuit from the sibling prometheuscs project (CircuitJS1 examples in assets/circuits, plus its own neon lamp relaxation oscillator) that RigelSpice can draw and ngspice can simulate, into the examples folder, following the conventions of the Qucs-S examples of feature 009 (drawn .cir files, title and description on the drawing, source reference, index with ported and not-ported entries and reasons, automated checks, license attribution)."

**Clarification (2026-12-01)**: "No need to port the neon example. Only the examples that rigel spice can simulate without any modification in its source code. You can put together with the qucs ones. Also remove any mentions to qucs in its examples."

## User Scenarios & Testing *(mandatory)*

### User Story 1 - Open an Adapted Circuit and Simulate It (Priority: P1)

A learner opens one of the circuits brought from prometheuscs in the examples folder, sees a readable schematic with a short description of what it demonstrates, runs it without changing anything, and sees waveforms that show the behavior the description names.

**Why this priority**: This is the value of the feature: classic teaching circuits that work in RigelSpice. A handful of them, starting with the basic RLC and filter circuits, already delivers it.

**Independent Test**: Open one adapted example, run it, and confirm that the schematic is readable, the run succeeds and the named signals show the described behavior.

**Acceptance Scenarios**:

1. **Given** RigelSpice with ngspice available, **When** the user opens an adapted example, **Then** the circuit appears as a drawn schematic with connected wires, no overlapping components or text, and a visible title and description.
2. **Given** an opened example, **When** the user runs the simulation without editing anything, **Then** the run completes without errors and shows the results the description refers to.
3. **Given** an adapted example, **When** its results are compared with those prometheuscs computes for the original circuit, **Then** they agree within the stated tolerance.
4. **Given** an example file, **When** the user runs it with ngspice alone in batch mode, **Then** it completes without errors.

---

### User Story 2 - One Collection of Examples (Priority: P2)

A user browses a single examples folder, where the circuits from both origins sit together by topic and read as RigelSpice examples: no drawing mentions Qucs or Qucs-S.

**Why this priority**: The maintainer asked for one collection; it shapes where every new file goes.

**Independent Test**: Search every example circuit file for "qucs" in any letter case and find nothing, then confirm that the credits are still in the index.

**Acceptance Scenarios**:

1. **Given** the examples folder, **When** the user browses it, **Then** circuits on the same topic are in the same folder whatever their origin.
2. **Given** any example circuit file, **When** its drawing and text blocks are read, **Then** they do not mention Qucs, and the technical content of their notes is unchanged.
3. **Given** the examples index, **When** the user reads it, **Then** the authors, license and source file of every example are still there.

---

### User Story 3 - Find a Circuit and Know What Was Left Out (Priority: P3)

A user who knows the prometheuscs or CircuitJS example menu looks for a circuit by topic in the index, and finds either the adapted file or the reason it is not there.

**Why this priority**: With this many circuits, they are useful only if users can find the one they need, and the list of omissions tells maintainers what to add next.

**Independent Test**: Pick circuits from the prometheuscs example menu and locate each one in the index, as a file or as a reason for omission.

**Acceptance Scenarios**:

1. **Given** the examples index, **When** the user reads it, **Then** every adapted example is listed under a topic with its file, a one-line description, the kind of analysis it runs, its source circuit and its differences from the source.
2. **Given** any circuit file of prometheuscs, **When** the user looks it up in the index, **Then** they find the adapted file or the reason it was not ported.
3. **Given** the index, **When** the user looks for candidates for later features, **Then** they see which missing parts keep the most circuits out.

---

### User Story 4 - Examples Stay Working (Priority: P4)

A maintainer changing RigelSpice learns immediately when a change breaks any example, old or new.

**Why this priority**: Protects the value of the first two stories over time; it matters once the examples exist.

**Independent Test**: Run the automated checks, then deliberately damage one adapted example and confirm that the checks report that file.

**Acceptance Scenarios**:

1. **Given** all examples, **When** the automated checks run, **Then** every example is confirmed to open in RigelSpice and to be listed in the index.
2. **Given** a machine with ngspice, **When** the simulation checks run, **Then** every example is confirmed to simulate without errors and to give its expected results.
3. **Given** the examples delivered by feature 009, **When** the checks run after this feature, **Then** their circuits and results are still verified as strictly as before.

---

### Edge Cases

- A circuit uses a part that RigelSpice has no symbol for, such as a logic gate, flip-flop, logic input or output, timer, relay, junction field-effect transistor, transformer or neon lamp.
- A circuit depends on the user acting while it runs: clicking a switch, moving a slider or pressing a push button.
- A circuit uses an idealized behavior of the original that ngspice does not reproduce by itself, such as an op-amp that clips at its supply limits, a switch that opens an inductor, or a diode defined only by its forward voltage.
- An oscillator starts in the original from numerical noise or a stored capacitor voltage and stays at rest in ngspice.
- A circuit is stored in the newer of the two file formats of the original, or holds expressions that read other parts by name.
- A circuit file exists in prometheuscs but is not in its example menu.
- A circuit exists mainly for an effect that RigelSpice does not show, such as moving current dots, sound output or a light that glows.
- Two circuits differ only in a switch position or a slider value, or a circuit repeats one already in the examples folder.
- An adapted circuit would take the file name of an existing example.
- A note on an existing drawing mentions Qucs inside a sentence that also holds technical information.
- A circuit takes a long time to simulate or produces a very large amount of data.

## Requirements *(mandatory)*

### Functional Requirements

- **FR-001**: The circuits adapted from prometheuscs MUST be stored in the existing `examples` folder, together with the examples already there: in the same topic folder where one fits, and in a new topic folder otherwise.
- **FR-002**: Every prometheuscs example circuit that satisfies FR-003, FR-004 and the other requirements of this specification MUST be ported, except the neon lamp relaxation oscillator. All others MUST be listed in the index with the reason.
- **FR-003**: A circuit qualifies only if RigelSpice, with no change to the application's source code, can open and simulate it. No component symbol, analysis, plot type or other application behavior may be added for it.
- **FR-004**: Every circuit part MUST be drawn with existing RigelSpice symbols. A part without a symbol of its own MAY be replaced by an electrically equivalent arrangement of existing symbols, such as two resistors for a potentiometer or a fixed or timed switch for a clicked switch. Text blocks MAY hold only what is not a circuit part, such as simulation commands, parameters, device models and result calculations.
- **FR-005**: Topic folders and file names MUST be descriptive, in English and without spaces; new topics follow the prometheuscs example menu.
- **FR-006**: Each example MUST open in RigelSpice as a schematic that resembles the original arrangement: drawn wires, no overlapping components or text, and named signals for the nodes the description refers to.
- **FR-007**: Each new example MUST show on its drawing a title and a short description of what it demonstrates and which results to look at. Its source circuit MUST be cited in the index.
- **FR-008**: Each example MUST run one or more analyses chosen to show the behavior the original demonstrates, with a duration or range that makes that behavior visible.
- **FR-009**: Each new example MUST preserve the circuit, component values and device characteristics of the original. Every intentional difference, including a replaced part, a fixed switch or slider position, or an added start condition, MUST be recorded in the index.
- **FR-010**: Each example MUST simulate without errors as delivered, with no editing and no setup beyond a standard ngspice installation.
- **FR-011**: Each example file MUST be a valid ngspice netlist that also runs with ngspice alone.
- **FR-012**: Examples MUST be self-contained within the examples folder: no reference to prometheuscs, CircuitJS or absolute paths on any machine.
- **FR-013**: Every new example MUST have at least one expected result taken from prometheuscs running the source circuit, stored in this repository, so that checks do not need prometheuscs to be present.
- **FR-014**: The one index MUST list every example and every source circuit that was not ported, of both origins, with the reason, and MUST name the missing parts that exclude the most circuits.
- **FR-015**: No example circuit file, existing or new, may mention Qucs or Qucs-S in its drawing or text blocks. Source references are removed, and other notes are reworded so that their technical content remains. Circuit parts, values, analyses and results MUST NOT change.
- **FR-016**: The material MUST be included only where its license is compatible with GPL-3.0-or-later. The index MUST keep the license notice, the author credits and the source file of every example of both origins, since the license and the constitution require them. It MUST credit Paul Falstad and Iain Sharp as authors of the original CircuitJS1 simulator and its circuits, and Julio C. B. Gardona as author of the prometheuscs port.
- **FR-017**: Automated checks MUST confirm that every example opens in RigelSpice, appears in the index and, where ngspice is available, simulates without errors and gives its expected results. They MUST fail if an example circuit file mentions Qucs. The existing checks keep their strictness, except that the source reference is now verified in the index instead of on the drawing.
- **FR-018**: The user manual and the project's front page MUST tell users about the new examples, with an illustration showing one opened, and the project icon and thumbnail MUST be reviewed against this feature.
- **FR-019**: All text in the examples and the index MUST be in English.

### Key Entities

- **Example**: a circuit file that opens and simulates as delivered. Has a topic, name, title, description, analyses, expected results, source reference and recorded differences.
- **Topic**: a folder of related examples, such as devices, general electronics, RF or passive filters.
- **Example index**: the catalogue of examples and of source circuits not ported, with reasons.
- **Source circuit**: the prometheuscs circuit file or Qucs-S schematic an example comes from.

## Success Criteria *(mandatory)*

### Measurable Outcomes

- **SC-001**: A new user can open an adapted example and see its simulation results in under 1 minute, without editing anything.
- **SC-002**: 100% of delivered examples open and simulate without errors.
- **SC-003**: 100% of the expected results agree with prometheuscs within 1% for circuits made only of resistors, capacitors, inductors and independent sources, and within 5% for circuits with other parts.
- **SC-004**: 100% of the prometheuscs circuit files (374 at the time of writing) are accounted for in the index, as ported or with a reason for omission.
- **SC-005**: A user can find an example for a given topic in under 1 minute using only the folder names and the index.
- **SC-006**: Every delivered example finishes simulating in under 30 seconds on a typical desktop computer.
- **SC-007**: No example circuit file mentions Qucs (46 of 46 do at the time of writing).
- **SC-008**: The feature changes no application source code.

## Assumptions

- The source is the copy of prometheuscs beside this repository. It is read-only reference material, and the build and tests do not depend on it being present.
- "Every circuit" means the files of its example circuit folder: 373 from CircuitJS1 and the neon lamp oscillator, which is listed as not ported at the maintainer's request. Its Rust tutorial program is not a circuit and is out of scope.
- "No modification in its source code" refers to the application. The automated checks of the examples change as FR-017 requires, and the version number moves as the constitution requires.
- Equivalent arrangements of existing symbols (FR-004) change nothing in the application, so they are allowed.
- "Mentions to qucs in its examples" means the example circuit files. Credits and source paths in the index and the user manual stay.
- A rough count by part type, not verified by conversion, gives about 140 qualifying circuits, of which about 90 need no replaced part.
- Porting is a one-time conversion whose results are stored in the repository. An importer of CircuitJS files in the application is out of scope.
- Users open examples with the existing **Open** command. An examples menu in the application is out of scope.
- Gaps in RigelSpice are recorded in the index as candidates for later features.
- The live display of the original (wire colors, current dots, sliders, embedded scopes) is not recreated; the description says which signals to look at.
- The circuit files are covered by GPL version 2 or later, as prometheuscs records; this is confirmed during planning.
- A circuit that repeats an existing example is still ported under its own file name, since its source and values differ.
