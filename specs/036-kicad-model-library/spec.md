# Feature Specification: KiCad Model Library

**Feature Branch**: `feature/integrate-kicad-library`

**Created**: 2026-12-17

**Status**: Draft

**Input**: User description: "We will integrate KiCad-Library with its models in rigelspice project.
1 - We needs to make sure this models will work in ngspice 47. 2 - We will integrate this models,
running with quality in our project, just putting in a folder by category. 3 - For a while, create
docs with example of usage for ne555 model, with a example circuit (only in docs with svg
schematics)"

## Context

The KiCad SPICE Library (`../../KiCad-Spice-Library`, beside the Rust root folder) is a community
collection of about 1,984 model files holding roughly 50,000 parts: diodes, transistors, op-amps,
optocouplers, timers, regulators and digital parts. The files come from many simulators (PSpice,
LTspice, HSPICE and SPICE3), so not all of them run in ngspice.

A survey made before this specification, on 2026-12-17 with ngspice 47:

- 1,779 of the 1,984 files (90 %) load without an error; 205 fail. ngspice's compatibility modes
  recover only 4 of the 205.
- In a random sample of 400 parts placed in a test circuit, 194 (48 %) simulated. The failures were
  syntax of another simulator, parts that need a definition held in another file, and the test
  circuit itself (every pin floating on a load).
- Some files that load still fail when used: many diode models carry labels such as
  `mfg=OnSemi type=silicon` that ngspice rejects, and some part names contain characters such as
  `/` (`LM358/NS`).
- A file can fail as a whole because of one broken part although its other parts work when taken
  alone.
- None of the three `NE555` definitions in the library runs in ngspice 47 (they use devices of
  another simulator). The transistor-level `LM555` of `timers.lib`, the same 555 die with the same
  pins, runs in the LTspice/PSpice compatibility mode and oscillated at 739 Hz in an astable circuit
  whose textbook frequency is 686 Hz.

RigelSpice can already use such files: the SPICE library device (feature 023) reads a model file,
lists its parts and gives the chosen part a symbol, and the compatibility list (feature 013) tells
ngspice which dialect to expect.

Terms used below:

- **Source library**: the KiCad SPICE Library folder as cloned beside the Rust root folder.
- **Bundled library**: the verified models placed in this repository by this feature.
- **Part**: one `.subckt` or `.model` definition.
- **Verification**: the automated check that decides whether a part runs in ngspice 47.
- **Category**: a folder of the bundled library grouping parts of one kind.

## User Scenarios & Testing *(mandatory)*

### User Story 1 - Use a Verified Part from the Bundled Library (Priority: P1)

A circuit designer needs a real part, such as a 1N4148 diode or an LM358 op-amp. They place a SPICE
library device, open the bundled library, go to the category of the part, choose the file and the
part, wire it and simulate, without downloading anything.

**Why this priority**: it is the purpose of the feature: thousands of real parts ready to use.

**Independent Test**: from the bundled library, place a 1N4148 in a resistor-diode circuit and an
LM358 as a voltage follower; both simulate and give the expected values.

**Acceptance Scenarios**:

1. **Given** a placed SPICE library device, **When** the user browses for a model file, **Then**
   the bundled library can be reached and its categories are shown as folders.
2. **Given** a file chosen from the bundled library, **When** the user chooses one of its parts,
   **Then** the part simulates in ngspice 47 without an edit by the user.
3. **Given** a part that needs a compatibility mode, **When** the user looks for it, **Then** the
   mode it needs is stated where the user can see it before simulating.
4. **Given** a 1N4148 fed from 5 V through 1 kΩ, **When** simulated, **Then** the diode voltage is
   between 0.6 V and 0.7 V.

---

### User Story 2 - Trust That Every Bundled Part Works (Priority: P1)

The maintainer runs the verification against the source library. It decides, part by part, what
runs in ngspice 47, places only those parts in the bundled library by category, and writes a report
of what was left out and why.

**Why this priority**: the request is for models "running with quality"; a library holding parts
that fail would make users distrust all of it.

**Independent Test**: run the verification on the source library; every bundled part passes when
checked again on its own, and every part of the source library is either bundled or listed in the
report with a reason.

**Acceptance Scenarios**:

1. **Given** the source library, **When** the verification runs, **Then** every part is classed
   as bundled or excluded, and each exclusion has a reason such as "syntax of another simulator",
   "needs a definition that is missing" or "fails to simulate".
2. **Given** a file holding one broken part and several working ones, **When** the verification
   runs, **Then** the working parts are bundled and the broken one is excluded.
3. **Given** a part with labels ngspice rejects, such as `mfg=` or `type=`, **When** the
   verification runs, **Then** the bundled copy has those labels removed and still simulates.
4. **Given** a part that needs a definition from elsewhere in the same file, such as a `.model` or
   an inner `.subckt`, **When** it is bundled, **Then** the definitions it needs are bundled with it.
5. **Given** the verification run twice on the same source library, **When** the results are
   compared, **Then** they are the same.

---

### User Story 3 - Learn to Use a 555 Timer from the Manual (Priority: P2)

A user who wants to build a 555 timer circuit opens the user manual, finds a page on the bundled
library with a worked example of an astable 555 oscillator: a schematic drawn as SVG, the part to
choose, the values to enter and the waveform and frequency to expect.

**Why this priority**: it shows a complete use of the bundled library with a popular part, but the
library is usable without it.

**Independent Test**: following only the manual page, a user builds the circuit and measures a
frequency within the tolerance the page states.

**Acceptance Scenarios**:

1. **Given** the manual, **When** the user opens its table of contents, **Then** a page on the
   bundled library is listed.
2. **Given** the page, **When** the user reads the 555 example, **Then** it shows an SVG schematic
   of an astable circuit with every component value and pin name.
3. **Given** the page, **When** the user follows its steps in RigelSpice, **Then** the output
   oscillates at the frequency the page states, within the tolerance it states.
4. **Given** the page, **When** the user looks for which 555 part to choose, **Then** the page
   names the part and file in the bundled library and explains that it is the NE555 die.

---

### Edge Cases

- A part name that ngspice cannot read on an instance line, such as one containing `/`: the part is
  bundled only if it can be used through the SPICE library device; otherwise it is excluded with
  that reason.
- Two files defining a part with the same name, possibly with different values: both are kept in
  their own files and categories; neither replaces the other.
- A part that needs a definition held in another file of the source library: it is excluded with
  that reason, unless the definition is bundled with it.
- A part that loads but stops the simulation (no convergence, a time step too small): it is
  excluded.
- A part whose source file has no copyright or license header: the bundled copy cites its source
  file.
- A file the verification cannot read, or one that holds no part: it is listed in the report and
  skipped.
- A part that loops forever in ngspice: the verification gives up after a time limit and excludes
  it.
- The source library missing when the verification runs: the verification stops with a message
  naming the folder it expected; the bundled library already in the repository is untouched.

## Requirements *(mandatory)*

### Functional Requirements

#### Verification

- **FR-001**: The verification MUST check every part of the source library on its own, with only
  the definitions the part needs, so that a broken neighbor in the same file does not exclude it.
- **FR-002**: A part MUST be bundled only if, in ngspice 47, it loads without an error and a circuit
  using it completes an operating-point analysis.
- **FR-003**: The verification MUST try a part first without a compatibility mode, then with the
  compatibility modes RigelSpice offers, and MUST record the first one under which it passes.
- **FR-004**: The verification MAY make only these mechanical corrections to a bundled copy, and
  MUST record each one in the report: removing descriptive labels ngspice rejects (such as `mfg=`,
  `type=`, `Iave=`, `Vpk=`), and replacing device names of other simulators with their ngspice
  equivalent where the change does not alter the behavior. Any other change MUST NOT be made.
- **FR-005**: The verification MUST NOT pass on commands found in a source file (`.control`
  blocks, analyses, shell commands); only definitions are bundled.
- **FR-006**: The verification MUST write a report listing, for every part of the source library,
  whether it was bundled, its category and file, the compatibility mode it needs, the corrections
  made, or the reason it was excluded.
- **FR-007**: The verification MUST give up on a part after a time limit and exclude it with that
  reason.
- **FR-008**: The verification MUST give the same result when run twice on the same source library
  with the same ngspice version.
- **FR-009**: The verification MUST be runnable again by the maintainer, so that a newer source
  library or a newer ngspice can be checked.

#### Bundled Library

- **FR-010**: The bundled library MUST be stored in this repository in one folder, divided into
  category folders by kind of part: at least diodes, bipolar transistors, MOSFETs, JFETs, op-amps,
  comparators, timers, voltage regulators, optocouplers, digital logic and other.
- **FR-011**: A part MUST be placed in a category by what it is, not by the folder it came from;
  parts of the source library's `uncategorized` folder MUST be sorted as well.
- **FR-012**: Within a category, parts MUST stay grouped by their source file, and each bundled file
  MUST cite the source file it came from.
- **FR-013**: Each bundled file MUST keep the copyright and license notices of its source file.
- **FR-014**: The bundled library MUST include a notice of its origin (the KiCad SPICE Library),
  the licensing decision recorded in Assumptions, and the date and ngspice version of the
  verification.
- **FR-015**: The SPICE library device MUST offer the bundled library as a place to choose a model
  file from, without the user having to know where RigelSpice is installed.
- **FR-016**: Where a bundled part needs a compatibility mode, the user MUST be told which one
  before simulating, from the file or the part's description.
- **FR-017**: The bundled library MUST be installed with RigelSpice on every platform it is
  released for.

#### Documentation

- **FR-018**: The user manual MUST have a page on the bundled library: what it holds, its
  categories, how to choose a part, what compatibility modes mean for it and where the report is.
- **FR-019**: The page MUST include a worked example of a 555 timer in astable mode, with a
  schematic drawn as an SVG figure showing every component value and the pin names of the timer.
- **FR-020**: The example MUST name the 555 part and file to choose in the bundled library, the
  compatibility mode it needs, the expected oscillation frequency and duty cycle, both by the
  textbook formula and as simulated, and the tolerance between them.
- **FR-021**: The example MUST exist only in the manual; no example circuit file is added for it.
- **FR-022**: Every figure of the page MUST carry a text alternative.

### Key Entities

- **Source library**: the cloned KiCad SPICE Library; read-only input.
- **Part**: one definition, with its name, its pins, the definitions it needs, its source file and
  its kind.
- **Category**: a kind of part and the folder that holds it.
- **Verification result**: for one part, bundled or excluded, compatibility mode, corrections and
  reason.
- **Report**: all verification results, with the date and ngspice version.
- **Bundled file**: a file of the bundled library holding the verified parts of one source file,
  with that file's notices and citation.

## Success Criteria *(mandatory)*

### Measurable Outcomes

- **SC-001**: 100 % of bundled parts load and complete an operating-point analysis in ngspice 47
  when checked again, one by one.
- **SC-002**: 100 % of the parts of the source library appear in the report, bundled or with a
  reason for exclusion.
- **SC-003**: At least 80 % of the parts found in the source library's manufacturer, diode,
  transistor and op-amp folders are bundled.
- **SC-004**: A user finds and places a named part, such as the LM358, from the bundled library in
  under 2 minutes.
- **SC-005**: The 1N4148 test circuit of User Story 1 gives a diode voltage between 0.6 V and
  0.7 V, and the LM358 follower follows a 4 V to 8 V input within 0.1 V.
- **SC-006**: A user following the manual's 555 example obtains an oscillation within 15 % of the
  frequency the page states as simulated, and the page states the textbook frequency
  (1.44 / ((RA + 2·RB)·C)) beside it.
- **SC-007**: No part in the bundled library differs from its source except by the corrections
  listed in the report.

## Assumptions

- **Licensing**: the maintainer stated on 2026-12-17 that the KiCad SPICE Library models are open
  source and may be included in RigelSpice. This is the maintainer approval the constitution's
  License section requires and the plan MUST record it. Copyright notices of each file are kept.
- The source library is the clone at `../../KiCad-Spice-Library` (the `Workspace` folder above the
  Rust root folder). The build and the tests MUST NOT depend on it being present; only the
  verification needs it.
- ngspice 47 is the reference version, as elsewhere in RigelSpice.
- The 555 timer of the example is the transistor-level `LM555` of `timers.lib`, since no NE555
  definition of the library runs in ngspice 47; the LM555 and the NE555 are the same die with the
  same pins. If the verification finds a working NE555 definition, the example uses it instead.
- The operating-point check of FR-002 places each pin on a load to ground and, for parts with
  supply pins it can recognize, applies a supply; a part that needs a specific circuit to settle
  may be excluded although it works in that circuit. This is accepted: the report says so.
- Parts of the bundled library are reached through the existing SPICE library device and the
  file chooser; adding them to the built-in part list of the parameter dialog (feature 010) is out
  of scope.
- Symbols: parts get the generated box symbol of the SPICE library device; new drawn symbols are
  out of scope.
- The bundled library may be tens of megabytes; this is accepted for a model library.
- The verification tool is a maintainer tool, run when the source library or ngspice changes; it
  is not part of the application users run.
