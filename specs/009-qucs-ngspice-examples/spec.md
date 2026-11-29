# Feature Specification: Qucs-S ngspice Examples

**Feature Branch**: `009-qucs-ngspice-examples`

**Created**: 2026-11-29

**Status**: Implemented, awaiting acceptance

**Input**: User description: "We need examples to rigel spice. We can port to rigel spice the qucs-spice examples/ngspice ones. We can put them in the examples folder."

## User Scenarios & Testing *(mandatory)*

### User Story 1 - Open an Example and Simulate It (Priority: P1)

A person who has just installed RigelSpice opens a circuit from the examples folder, sees a readable schematic with a short description of what it demonstrates, runs the simulation without changing anything, and sees the waveforms that show the circuit's behavior.

**Why this priority**: This is the value of the feature: a working circuit to learn from, and proof that the installation and the simulator work. A handful of working examples already delivers it.

**Independent Test**: Open one ported example, run it, and confirm that the schematic is readable, the run succeeds and the signals named in the description show the described behavior.

**Acceptance Scenarios**:

1. **Given** RigelSpice with ngspice available, **When** the user opens a file from the examples folder, **Then** the circuit appears as a drawn schematic with connected wires, no overlapping components or text, and a visible title and description.
2. **Given** an opened example, **When** the user runs the simulation without editing anything, **Then** the run completes without errors and produces the results the description refers to.
3. **Given** a ported example, **When** its results are compared with those of the corresponding Qucs-S circuit run with the same ngspice, **Then** they agree within the stated tolerance.
4. **Given** an example file, **When** the user runs it with ngspice alone in batch mode, **Then** it completes without errors.

---

### User Story 2 - Find the Right Example (Priority: P2)

A user looking for a particular topic, such as a rectifier, an amplifier, a filter, an oscillator or a parameter sweep, browses the examples folder, reads an index, and picks the circuit that matches.

**Why this priority**: Once there are many examples, they are only useful if users can find the one they need.

**Independent Test**: Starting at the examples folder, locate an example for a named topic using only the folder names and the index.

**Acceptance Scenarios**:

1. **Given** the examples folder, **When** the user opens its index, **Then** every example is listed under a category with its file name, a one-line description and the kind of analysis it runs.
2. **Given** the user manual or the project's front page, **When** the user looks for examples, **Then** they find where the examples are and how to open one.
3. **Given** a Qucs-S ngspice example, **When** the user looks it up in the index, **Then** they find either the ported file or the reason it was not ported.

---

### User Story 3 - Examples Stay Working (Priority: P3)

A maintainer changing RigelSpice learns immediately when a change breaks any example, so that published examples never fail for users.

**Why this priority**: Protects the value of the first two stories over time; it matters once examples exist.

**Independent Test**: Run the project's automated checks, then deliberately damage one example and confirm that the checks report that file.

**Acceptance Scenarios**:

1. **Given** the full set of examples, **When** the automated checks run, **Then** every example is confirmed to open in RigelSpice and to be listed in the index.
2. **Given** a machine with ngspice, **When** the simulation checks run, **Then** every example is confirmed to simulate without errors.
3. **Given** an example that no longer opens or simulates, **When** the checks run, **Then** they fail and name the file.

---

### Edge Cases

- A Qucs-S example uses a part that RigelSpice has no symbol for (library component, subcircuit, S-parameter port, junction FET, coupled inductors, relay, digital block, user-compiled model): it is not ported, and the index names the missing part.
- A Qucs-S example only defines a subcircuit or a symbol and has no simulation of its own: it is not ported, and the index says so.
- A Qucs-S example depends on an external file (model or library file). The example must keep working when the examples folder is copied elsewhere.
- A model or library an example needs has a license that is unclear or not compatible with GPL-3.0-or-later.
- A Qucs-S example computes results with post-processing equations or scripts (derived signals, spectra, sweeps) that RigelSpice presents differently.
- A Qucs-S example does not run correctly with the installed ngspice even in Qucs-S, or needs an ngspice capability or add-on that is not part of a standard installation.
- An example takes a long time to simulate or produces a very large amount of data.
- The user saves changes over an example file and wants the original back.

## Requirements *(mandatory)*

### Functional Requirements

- **FR-001**: The project MUST provide an `examples` folder at the top level of the repository containing example circuits ported from the Qucs-S ngspice examples (`examples/ngspice` in the Qucs-S source).
- **FR-002**: Every Qucs-S ngspice example that has a simulation of its own and whose circuit parts can all be drawn with RigelSpice component symbols MUST be ported. Text blocks MAY hold only what is not a circuit part, such as simulation commands, parameters, device models and result calculations; current and voltage probes MAY be replaced by electrically equivalent means. An example that meets this rule but cannot satisfy the other requirements (for example FR-006 or FR-011) MUST be listed in the index with the reason. All other examples are not ported.
- **FR-003**: Examples MUST be grouped into categories that follow the Qucs-S example folders, using descriptive file names without spaces.
- **FR-004**: Each example MUST open in RigelSpice as a schematic that resembles the original arrangement: drawn wires, no overlapping components or text, and named signals for the nodes the description refers to.
- **FR-005**: Each example MUST show on its drawing a title, a short description of what it demonstrates and which results to look at, and a reference to the original Qucs-S file.
- **FR-006**: Each example MUST simulate without errors as delivered, with no editing and no setup beyond a standard ngspice installation.
- **FR-007**: Each example MUST preserve the circuit, component values, device models and analyses of the original. Any intentional difference, including a post-processing step that is reproduced differently or omitted, MUST be recorded in the index.
- **FR-008**: Each example file MUST be a valid ngspice netlist that also runs with ngspice alone.
- **FR-009**: Examples MUST be self-contained within the examples folder: no reference to a Qucs-S installation, to the Qucs-S source, or to absolute paths on any machine.
- **FR-010**: The examples folder MUST contain an index that lists every example with its category, file, description, analysis and source file, and lists every Qucs-S ngspice example that was not ported together with the reason.
- **FR-011**: Qucs-S material MUST be included only when its license is compatible with GPL-3.0-or-later. Copyright notices MUST be preserved and the source of each example cited. Third-party models whose license is unclear MUST be replaced by freely usable equivalents, or the example MUST be listed as not ported.
- **FR-012**: Automated checks MUST confirm that every example opens in RigelSpice, appears in the index, and, where ngspice is available, simulates without errors.
- **FR-013**: The user manual and the project's front page MUST tell users where the examples are and how to open and run one, with an illustration showing an opened example, and the project icon and thumbnail MUST be reviewed against this feature.
- **FR-014**: All text in the examples and the index MUST be in English.

### Key Entities

- **Example**: a circuit file that opens and simulates as delivered. Has a category, name, title, description, analyses, expected results and a source reference.
- **Category**: a topic group of examples, such as devices, general electronics, power electronics or RF.
- **Example index**: the catalogue of ported examples and of originals not ported, with reasons.
- **Source example**: the Qucs-S schematic, and any files it depends on, that an example is ported from.

## Success Criteria *(mandatory)*

### Measurable Outcomes

- **SC-001**: A new user can open an example and see its simulation results in under 1 minute, without editing anything.
- **SC-002**: 100% of delivered examples open and simulate without errors.
- **SC-003**: 100% of delivered examples that have a comparable Qucs-S result agree with it within 1% at the points checked.
- **SC-004**: 100% of the Qucs-S ngspice schematics (109 at the time of writing) are accounted for in the index, either as ported or with a reason for omission.
- **SC-005**: A user can find an example for a given topic in under 1 minute using only the folder names and the index.
- **SC-006**: Every delivered example finishes simulating in under 30 seconds on a typical desktop computer.

## Assumptions

- "qucs-spice" means Qucs-S; the source is the copy beside this repository, as the constitution describes. The examples for other simulators (Qucsator, Xyce) are out of scope.
- Porting is a one-time conversion whose results are stored in the repository. A general importer of Qucs-S schematic files in the application is out of scope.
- Users open examples with the existing **Open** command. An examples menu or browser inside the application, and installing the examples with the application, are out of scope.
- This feature adds no new component symbols, analyses or plot types. Gaps found while porting are recorded in the index as candidates for later features.
- The Qucs-S result displays (diagrams) are not recreated; the description says which signals to look at.
- Qucs-S examples without their own license notice are covered by the Qucs-S project license (GPL version 2 or later); this is confirmed per file during planning.
- 47 of the 109 schematics meet the rule in FR-002; 46 are delivered, and the index explains the other 63.
- Where an original takes longer than the time limit in SC-006, its simulation settings may be reduced while still showing the same behavior, and the change is recorded in the index.
