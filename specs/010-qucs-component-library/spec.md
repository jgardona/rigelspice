# Feature Specification: Qucs-S Component Model Library

**Feature Branch**: `feature/bring-component-library-to-rigelspice`

**Created**: 2026-11-29

**Status**: Implemented, awaiting acceptance

**Input**: User description: "We need to get the component library of qucs-s to rigel spice, so, diodes, mosfets, opamp, transistors... can load their models using a list (as in attached picture). The symbol editor will not be implemented for this spec. User can load models by a list in component dialog editor. Each model for their specific symbol. Ex. Diode models list for diode symbol, mosfet models for mosfet symbol and so on. The component library is in qucs spice source folder, in Rust root folder. A button to show the model is needed. Also, the model code is shown in a dialog (as in attached image)."

The attached pictures showed: the Qucs-S "Libraries" side panel (search field, tree of libraries and their parts, "Show model" button); the RigelSpice diode dialog with "External" selected and the place marked where a list is wanted; and the Qucs-S window that displays the code of the selected part's model.

## Changes after Review

- **2026-11-29**, maintainer: the model window shows only the code used for simulation, not the
  original Qucs-S code that the reference picture also showed, and wraps long lines instead of
  scrolling sideways.

## User Scenarios & Testing *(mandatory)*

### User Story 1 - Choose a Library Model for a Diode (Priority: P1)

A circuit designer opens the dialog of a diode, chooses an external model, picks a real part such as a 1N4148 from a list of library parts, confirms, and simulates. The simulation uses that part's behavior, and the designer never types a model name or model text.

**Why this priority**: This is the core of the request: real part models from a list. It proves the whole path from library to simulation with the simplest component.

**Independent Test**: Place a diode in a working circuit, pick a library diode in its dialog, run the simulation, and confirm that the results match that part and differ from the built-in model.

**Acceptance Scenarios**:

1. **Given** a diode dialog, **When** the user selects "External", **Then** a list of library diode parts is shown, grouped by library, and it holds no part that belongs to another kind of component.
2. **Given** the list, **When** the user picks a part and confirms, **Then** the schematic shows the part's name at the component and the dialog accepts the choice without a model name error.
3. **Given** a component with a library part, **When** the user runs the simulation, **Then** it completes without the user adding any model or include line.
4. **Given** the list, **When** the user types part of a name into its search field, **Then** only matching parts remain, and clearing the field restores the full list.
5. **Given** a component with a library part, **When** the user saves, closes and reopens the circuit, **Then** the component still has that part and the same dialog selection.
6. **Given** a component with a library part, **When** the user returns to "Built-in", **Then** the built-in model fields return, and undo restores the library part.

---

### User Story 2 - Show the Model Code (Priority: P2)

Before choosing a part, or to check one already chosen, the designer presses "Show model" and reads the part's name, description and model code in a separate window.

**Why this priority**: Users need to verify what a part contains before trusting its results. It depends on the list of story 1.

**Independent Test**: Select a part in the list, press "Show model", compare the displayed code with the part's entry in the library, then close the window and find the component dialog as it was.

**Acceptance Scenarios**:

1. **Given** a part selected in the list, **When** the user presses "Show model", **Then** a window shows the part name, its library, its description and the model code used for simulation.
2. **Given** no part selected, **When** the user looks at "Show model", **Then** the button is disabled.
3. **Given** model code with long lines or many lines, **When** it is shown, **Then** long lines are wrapped to the window, the user can scroll up and down, and can select and copy the text, which cannot be edited.
4. **Given** the model window, **When** the user closes it with its "Close" button or the Escape key, **Then** the component dialog remains open with its entries unchanged.

---

### User Story 3 - Library Models for Transistors and Op-Amps (Priority: P3)

The designer does the same for bipolar transistors, MOS transistors, op-amps and the other diode symbols (Zener, Schottky, light-emitting). Each symbol offers only the parts that fit it.

**Why this priority**: Extends the proven path to the remaining component families. Each family can be delivered and checked on its own.

**Independent Test**: For each supported symbol, open its dialog, check that every listed part fits it, pick one in a test circuit and simulate.

**Acceptance Scenarios**:

1. **Given** an NPN transistor dialog, **When** the list opens, **Then** it offers only NPN parts; a PNP dialog offers only PNP parts.
2. **Given** an N-channel MOS transistor dialog, **When** the list opens, **Then** it offers only N-channel parts; a P-channel dialog offers only P-channel parts.
3. **Given** a Zener, Schottky or light-emitting diode dialog, **When** the list opens, **Then** it offers only parts of that diode type.
4. **Given** an op-amp, **When** the user picks a library op-amp and confirms, **Then** the symbol shows a positive and a negative supply terminal in addition to its inputs and output, existing wires stay connected, and after the supplies are wired the simulation uses the part's behavior.
5. **Given** a library part that is made of several internal elements, **When** the user picks it, **Then** it works on the single RigelSpice symbol in the same way as a simple part.

---

### Edge Cases

- "External" is selected but no part is chosen and no name is typed: the dialog says that a part or a model name is needed, in plain words, and "OK" stays disabled. It does not show a message about forbidden characters for an empty field.
- The user types a model name that is not in the library: it stays an external model that the user defines in a text block or library file, as today.
- A text block of the circuit defines a model with the same name as a chosen library part.
- Two libraries hold parts with the same name, or with names that differ only in letter case: both are listed, distinguishable by library, and can be used in the same circuit.
- Several components use the same library part.
- A component with a library part is copied, pasted into another circuit, or deleted (its model must travel with it, and unused models must not remain).
- A saved circuit refers to a part that the installed RigelSpice library no longer holds or holds in a changed form.
- A part has a number of terminals, or a terminal order, that does not match the symbol.
- A library op-amp has a supply terminal that is not wired: the user is told which component and terminal before the simulation runs.
- A library op-amp returns to the ideal one while wires are attached to its supply terminals: the wires stay in the drawing, unconnected to the component, and one undo restores the previous state.
- The new supply terminals fall on top of existing wires or terminals, including on a rotated or mirrored op-amp.
- A library entry is incomplete, uses a form that cannot be turned into a working simulation model, or needs an extra file or simulator add-on.
- A part's license does not allow RigelSpice to distribute it.
- A MOS part whose geometry is fixed inside its model, while the dialog offers width and length.
- A search matches nothing.
- Existing circuits made before this feature, with built-in or typed external models, open and simulate unchanged.

## Requirements *(mandatory)*

### Functional Requirements

**Library**

- **FR-001**: RigelSpice MUST come with a component model library derived from the Qucs-S component libraries (`library/*.lib` in the Qucs-S source), usable without a Qucs-S installation or source folder.
- **FR-002**: Each library part MUST keep its name, source library, description and model data.
- **FR-003**: Library parts MUST be offered for these symbols: diode, Zener diode, Schottky diode, light-emitting diode, NPN and PNP transistor, N-channel and P-channel MOS transistor, and op-amp. Families without a RigelSpice symbol today (for example junction FETs, thyristors and vacuum tubes) are not part of this feature.
- **FR-004**: A part MUST be offered only for a symbol whose type, polarity and terminals it matches.
- **FR-005**: Every offered part MUST produce a model that the simulator accepts and that behaves as the same part does in Qucs-S. Where Qucs-S reads a library value differently from what a reliable source shows was meant, RigelSpice MUST use the meant value, record the correction with its source, and tell the user when showing the model. Parts that cannot meet this MUST NOT be offered.
- **FR-006**: The project MUST record which Qucs-S libraries and parts are not offered, with the reason, and MUST cite the source of those that are.
- **FR-007**: Every distributed part MUST have terms compatible with GPL-3.0-or-later, with its copyright notices preserved. Parts whose terms are unclear or incompatible MUST be left out and recorded as FR-006 requires, unless the maintainer approves them; each approval MUST be recorded in the plan.

**Choosing a part**

- **FR-008**: The component dialog of every supported symbol MUST offer, when "External" is selected, a list of the matching library parts, grouped by library, with groups that can be opened and closed.
- **FR-009**: The list MUST have a search field that filters parts by name, ignoring letter case, and a way to clear it.
- **FR-010**: Choosing a part MUST fill in the model reference; the dialog MUST show which part is chosen, its library and its description.
- **FR-011**: Users MUST still be able to type the name of a model they define themselves.
- **FR-012**: Opening the dialog of a component that has a library part MUST show that part selected and visible in the list.
- **FR-013**: An op-amp with a library part MUST show positive and negative supply terminals that the user wires; the ideal op-amp MUST keep its three terminals. The change MUST follow the component's rotation and mirroring.
- **FR-014**: Choosing, changing or removing a part MUST be one undoable step when the dialog is confirmed, and MUST change nothing when it is cancelled.
- **FR-015**: The dialog and its list MUST fit the application window, scrolling where needed, in both the light and the dark theme.

**Showing the model**

- **FR-016**: The component dialog MUST have a "Show model" button, enabled when a library part is selected.
- **FR-017**: "Show model" MUST open a read-only window with the part name, library, description and the model code used for simulation, with long lines wrapped to the window. The text MUST be scrollable and copyable, and the window MUST close with "Close" or Escape without changing the component dialog.

**Simulation and files**

- **FR-018**: The netlist of a circuit MUST include the definitions of all library parts in use, once each, without names clashing between libraries or with the user's own definitions. A clash that cannot be avoided MUST be reported with the names involved.
- **FR-019**: A saved circuit MUST be complete by itself: it MUST reopen with the same part choices, and MUST simulate with the same results on another machine and with the simulator alone, without access to the library.
- **FR-020**: A circuit that refers to a part no longer in the library, or changed there, MUST open and keep simulating with the definition it was saved with, and the dialog MUST say so.
- **FR-021**: Circuits created before this feature MUST open and simulate unchanged.

**Documentation and identity**

- **FR-022**: The user manual MUST explain, with illustrations, how to choose a library part, search the list and show a model, and which component families are covered.
- **FR-023**: The application icon and repository thumbnail MUST be reviewed against this feature and updated if it makes them inaccurate or incomplete.

### Key Entities

- **Model Library**: A named group of parts, derived from one Qucs-S library file; has a name and its parts.
- **Library Part**: One real component model; has a name, library, description, the symbol types it fits, a terminal order, the simulation model code and any copyright notice.
- **Part Reference**: The link from a component in a circuit to a library part, together with the model definition saved with the circuit.
- **External Model Name**: A model the user defines themselves, referred to by name; exists today and remains.

### Reference Sources (Qucs-S)

- Libraries and the list of libraries hidden for ngspice: `library/*.lib`, `library/ngspice.blacklist`
- Library panel, search and "Show model": `qucs/qucs.cpp`, `qucs/dialogs/displaydialog.cpp`
- Turning library parts into simulator netlists: `qucs/components/libcomp.cpp`, `qucs/extsimkernels/qucs2spice.cpp`

## Success Criteria *(mandatory)*

### Measurable Outcomes

- **SC-001**: A user assigns a library diode to a placed diode and starts a simulation in under 30 seconds without typing any model text.
- **SC-002**: A user who knows a part's name finds it in the longest list (more than 1,000 parts) in under 10 seconds.
- **SC-003**: 100% of the offered parts load and run without simulator errors in a test circuit for their symbol.
- **SC-004**: For at least two parts of every offered library, simulation results agree within 1% with those of Qucs-S using the same simulator; a corrected part is compared with a circuit that holds the corrected values.
- **SC-005**: Every listed part fits the symbol that offers it: no wrong type, polarity or terminal count.
- **SC-006**: A saved circuit that uses library parts gives the same results when run by the simulator alone on a machine without the library.
- **SC-007**: While the user opens, scrolls and searches the longest list, and opens the longest model code, 95% of screen updates take at most 16.7 ms.

## Assumptions

- The symbol editor, creating or editing library parts, and importing user libraries into the list are out of scope.
- Existing RigelSpice symbols keep their appearance; a part's own Qucs-S drawing is not used.
- Library parts are chosen only in the component dialog. A "Libraries" side panel for browsing or placing parts is out of scope; the Qucs-S panel picture guides the look of the list.
- New component symbols are out of scope. The only symbol change is the two supply terminals of a library op-amp.
- Op-amp parts needing terminals beyond inputs, output and the two supplies (such as offset or compensation pins) are not offered.
- Digital, magnetic, substrate, transmission line and Xyce-only libraries are out of scope.
- The list appears in the component dialog below the "Built-in / External" choice, as marked in the attached picture.
- MOS transistor width and length are offered only where the chosen part uses them.
- ngspice is the only simulator considered, as in earlier features; libraries that Qucs-S hides for ngspice are not offered unless they can be shown to work.
- The Qucs-S source folder (`../qucs_s`) is read-only reference material: it is not modified, and building, testing and running RigelSpice do not depend on it.
