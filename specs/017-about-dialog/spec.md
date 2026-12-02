# Feature Specification: About Dialog

**Feature Branch**: `feature/create-about-dialog`

**Created**: 2026-12-02

**Status**: Draft

**Input**: User description: "We need to create an about dialog giving credits for the author Julio C. B. Gardona, and cite the components used in this project. No need mention qucs spice."

## User Scenarios & Testing *(mandatory)*

### User Story 1 - See who made the application (Priority: P1)

A user opens the Help menu, chooses "About RigelSpice" and sees what the application is, which version is running, who wrote it and under which license it is distributed.

**Why this priority**: Crediting the author is the main purpose of the request, and this story alone is a usable About dialog.

**Independent Test**: Open the dialog from the Help menu, read the name, version, author and license, then close it.

**Acceptance Scenarios**:

1. **Given** the application is running, **When** the user chooses Help → About RigelSpice, **Then** a dialog shows the application name, a one-line description, the installed version, "Julio C. B. Gardona" as the author and the license (GPL-3.0-or-later).
2. **Given** the dialog is open, **When** the user presses Escape or activates its close button, **Then** the dialog closes and the circuit, selection and results are unchanged.

---

### User Story 2 - See which components the application uses (Priority: P2)

A user reads, in the same dialog, the third-party components that RigelSpice is built with or works with, each with its role and license.

**Why this priority**: It gives the other projects their credit, and builds on the dialog of Story 1.

**Independent Test**: Open the dialog and compare the listed components with the project's declared direct dependencies, bundled assets and external simulator.

**Acceptance Scenarios**:

1. **Given** the dialog is open, **When** the user reads the list of components, **Then** each entry shows a name, what it is used for and its license.
2. **Given** the dialog is open, **When** the user reads the list, **Then** it includes the ngspice simulator (identified as installed separately), the bundled Noto Sans font and the software libraries the application is built with.
3. **Given** the list is taller than the space available, **When** the user scrolls, **Then** every entry can be reached and the close button stays visible.
4. **Given** the dialog is open, **When** the user reads all of its text, **Then** Qucs-S is not mentioned.

### Edge Cases

- The window is small: the dialog stays within it, the list scrolls and the dialog can still be closed.
- The theme is light or dark, or the interface font size is changed: all text stays readable and nothing is cut off.
- The dialog is open: keyboard shortcuts and clicks do not edit the circuit behind it.
- A simulation is running: the dialog opens and the simulation continues.
- ngspice is not installed: the dialog opens and lists ngspice all the same.

## Requirements *(mandatory)*

### Functional Requirements

- **FR-001**: The Help menu MUST offer "About RigelSpice", which opens the About dialog.
- **FR-002**: The dialog MUST show the application name, a one-line description and the installed version, which MUST always match the version of the running build.
- **FR-002a**: The dialog MUST show the application icon.
- **FR-003**: The dialog MUST credit "Julio C. B. Gardona" as the author of RigelSpice.
- **FR-004**: The dialog MUST state that RigelSpice is distributed under GPL-3.0-or-later.
- **FR-005**: The dialog MUST list the third-party components the project uses: the external ngspice simulator, the bundled Noto Sans font and every third-party software library the application depends on directly. Tools used only to build or test it are not listed.
- **FR-006**: Each listed component MUST show its name, its role and its license.
- **FR-007**: The dialog MUST NOT mention Qucs-S (or "Qucs Spice").
- **FR-008**: A third-party library added to or removed from the application without the same change to the list MUST be caught by the project's automated checks.
- **FR-009**: The user MUST be able to close the dialog with a button or the Escape key, without any change to their work.
- **FR-010**: The dialog MUST work without a network connection.
- **FR-011**: The dialog MUST follow the look of the other dialogs in both themes.
- **FR-012**: The user manual MUST describe the dialog, with an illustration and its text alternative.

### Key Entities

- **Credited component**: a third-party work the application uses; has a name, a role and a license.

## Success Criteria *(mandatory)*

### Measurable Outcomes

- **SC-001**: A user reaches the About dialog from the main window in two clicks.
- **SC-002**: 100% of the application's direct third-party libraries, the bundled font and the simulator appear in the list, each with a license.
- **SC-003**: The dialog's text contains no mention of Qucs-S.
- **SC-004**: Opening, scrolling and closing the dialog stays smooth at 60 frames per second (95th percentile frame time at most 16.7 ms on an optimized build).

## Assumptions

- "Components used in this project" means third-party software and assets, not the electronic components of the schematic editor.
- Only direct dependencies are credited; the libraries they pull in are not listed.
- The project's own internal parts are not third-party components and are not listed.
- The dialog is in English, as the project constitution requires.
- Web links, a copy-to-clipboard action and the full license texts are out of scope.
- The version line already in the Help menu stays.
- Leaving Qucs-S out applies to the About dialog only. Existing notices of origin and license (README, library notice, source file headers) are not changed.
- The icon and thumbnail are reviewed, as the constitution requires; no change is expected.
