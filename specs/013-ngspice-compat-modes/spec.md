# Feature Specification: ngspice Compatibility Modes in Simulation Settings

**Feature Branch**: `feature/add-compatibility-mode`

**Created**: 2026-12-01

**Status**: Approved on 2026-12-01 (mockup and list of offered modes)

**Input**: User description: "Add in menu simulation->settings a list box with compatibility modes
that are supported by ngspice 47. Show a mockup before implement."

## Context

Models and netlists from semiconductor makers are often written for PSpice, LTspice, HSPICE or
another simulator. ngspice reads many of them only when told which dialect to expect, its
*compatibility mode*. RigelSpice offers no way to tell it, so such a model fails or is read with
other values, unless the user edits the configuration files of ngspice by hand.

**Simulation → Settings…** holds one setting today, the location of ngspice.

Terms used below:

- **Compatibility mode**: the netlist dialect that ngspice is told to read.
- **Compatibility list**: the new drop-down list in the **Simulation settings** dialog.
- **Library mode**: a mode that translates the files a netlist includes.
- **Netlist mode**: a mode that translates the whole netlist, included files too.
- **ngspice configuration**: the start-up files of ngspice that a user may write, which can set a
  compatibility mode of their own.

## Offered Modes

The list offers these entries, in this order. The codes are those of the ngspice 47 manual,
section 12.11, and each was accepted by ngspice 47 on 2026-12-01.

| Entry | Code | What it does |
|-------|------|--------------|
| **Not set** | none | RigelSpice sets nothing; the ngspice configuration decides |
| **PSpice libraries (ps)** | `ps` | translates included files from PSpice syntax |
| **PSpice netlist (psa)** | `psa` | translates the whole netlist from PSpice syntax |
| **LTspice libraries (lt)** | `lt` | translates included files from LTspice syntax; reads `4K7` as 4.7 kΩ everywhere |
| **LTspice netlist (lta)** | `lta` | translates the whole netlist from LTspice syntax |
| **LTspice and PSpice libraries (ltps)** | `ltps` | both translations, for included files |
| **LTspice and PSpice netlist (ltpsa)** | `ltpsa` | both translations, for the whole netlist |
| **HSPICE (hs)** | `hs` | reads libraries as HSPICE process design kits need |
| **HSPICE netlist (hsa)** | `hsa` | HSPICE mode for the whole netlist |
| **Spectre (spe)** | `spe` | limited: only the `nf` finger count of MOS transistors |
| **KiCad (ki)** | `ki` | accepts signal names that contain `/` |
| **SPICE3 (s3)** | `s3` | turns off some newer ngspice features |

Left out, although ngspice 47 knows them:

- `eg` (EAGLE): its documented effect is to name voltages `out` instead of `v(out)`, which
  RigelSpice relies on to list signals and to compute math signals.
- `mc`: serves the test suite of ngspice and silences its mode report.
- `ll`: the manual calls it "currently not used".
- `a` alone: it only widens another mode.

## User Scenarios & Testing *(mandatory)*

### User Story 1 - Simulate with a vendor's dialect (Priority: P1)

A designer has a model or netlist written for another simulator. They open **Simulation →
Settings…**, choose the matching entry in the compatibility list, confirm, and run the circuit.

**Why this priority**: This is the whole purpose of the feature.

**Independent Test**: Simulate a 1 V source across a resistor written `4K7` in a text block, once
with **Not set** and once with **LTspice netlist (lta)**, and compare the source current.

**Acceptance Scenarios**:

1. **Given** the settings dialog, **When** it opens, **Then** it shows the compatibility list with
   the mode in use, below the controls for the ngspice location.
2. **Given** the open list, **When** the designer looks at it, **Then** it offers exactly the
   entries of [Offered Modes](#offered-modes), in that order, with the one in use marked.
3. **Given** a chosen entry, **When** the dialog shows it, **Then** a line under the list says what
   that mode does.
4. **Given** **LTspice netlist (lta)** confirmed with **OK**, **When** the designer runs the test
   circuit, **Then** the source current is that of 4.7 kΩ, and the output log reports the mode.
5. **Given** **Not set** and no mode in the ngspice configuration, **When** the same circuit is
   run, **Then** the source current is that of 4 kΩ, as today.

---

### User Story 2 - Keep the choice and take it back (Priority: P2)

The designer's choice stays for later sessions, and they can return to the previous behavior at
any time.

**Why this priority**: A choice that must be repeated at every start is tiring, and a choice that
cannot be undone is risky. The first story works without it within one session.

**Independent Test**: Choose a mode, restart the application, and open the dialog. Then choose
**Not set** and run.

**Acceptance Scenarios**:

1. **Given** a confirmed mode, **When** the application is started again, **Then** the list shows
   that mode and runs use it.
2. **Given** another entry chosen in the list, **When** the designer presses **Cancel** or
   `Escape` closes the dialog, **Then** the mode in use is unchanged.
3. **Given** settings saved by an earlier version of RigelSpice, **When** they are loaded,
   **Then** the mode is **Not set** and the other settings are kept.
4. **Given** a mode in use, **When** the designer chooses **Not set** and confirms, **Then** the
   next run behaves as before this feature.

### Edge Cases

- The ngspice configuration sets a mode and the designer chooses another: the mode chosen in
  RigelSpice is used. The other settings of that configuration still apply.
- The ngspice configuration sets a mode and the list says **Not set**: the configured mode is
  used, as today.
- A mode makes ngspice reject a circuit, which the manual of ngspice warns of for netlist modes:
  the errors appear in the output log, and the results of the last successful run remain.
- A mode confirmed while a simulation runs takes effect at the next run.
- A stored mode that this version does not know is read as **Not set**.
- An ngspice older than 47 may not know a mode; its output log says which modes it selected.
- A faulty ngspice configuration, such as an unclosed `if`, can keep the chosen mode from being
  set; the output log says which modes ngspice selected.
- Closing the open list with `Escape` closes the list only, not the dialog.
- Circuit files and the netlist shown by **Show Netlist** do not change with the mode.

## Requirements *(mandatory)*

### Functional Requirements

- **FR-001**: The **Simulation settings** dialog MUST hold a labelled drop-down list of
  compatibility modes.
- **FR-002**: The list MUST offer exactly the entries of [Offered Modes](#offered-modes), in that
  order, and show the one in use when closed.
- **FR-003**: The dialog MUST describe the chosen entry in one or two lines under the list.
- **FR-004**: **Not set** MUST be the default, and with it RigelSpice MUST run ngspice as it does
  today.
- **FR-005**: With any other entry, every run MUST use that mode for the circuit and the files it
  includes, whatever mode the ngspice configuration sets, and MUST keep the other settings of
  that configuration.
- **FR-006**: The choice MUST take effect only on **OK**, from the next run on.
- **FR-007**: The choice MUST be kept between sessions with the other settings and apply to every
  circuit.
- **FR-008**: Settings without a mode, or with an unknown one, MUST load as **Not set** without
  losing other settings.
- **FR-009**: In every offered mode, signals MUST be listed and usable in math signals and
  measurements under the same names as with **Not set**, for a circuit that ngspice accepts.
- **FR-010**: Choosing a mode MUST NOT change circuit files, the netlist view or exported data.
- **FR-011**: The user manual MUST explain the compatibility list, its entries, that circuit files
  do not record the mode, and how a failing run may depend on it, with a current illustration and
  text alternative.

### Key Entities

- **Compatibility mode**: one entry of the list: a name, a code, a description. Exactly one is in
  use at a time.
- **Settings**: the application-wide choices kept between sessions; they now include the
  compatibility mode.

## Success Criteria *(mandatory)*

### Measurable Outcomes

- **SC-001**: A user changes the mode in at most four actions from the schematic: open the menu,
  open the settings, choose an entry, confirm.
- **SC-002**: With a 1 V source across a resistor written `4K7`, the source current is
  212.766 µA in magnitude with **LTspice netlist (lta)** and 250 µA with **Not set**, within
  0.1 %.
- **SC-003**: For each of the eleven modes, a run reports the flags of its code in the output
  log.
- **SC-004**: A reference circuit with transient and AC analyses shows the same signal names in all
  twelve entries.
- **SC-005**: While the user opens the list, moves through it and changes the entry, the
  application stays smooth at 60 frames per second.

## Assumptions

- "List box" means a drop-down list, as in the AC view list of feature 012: an open list of twelve
  entries would make the small dialog much taller.
- The mode is an application setting, like the ngspice location, because the request places it in
  **Simulation → Settings…**. It is not saved in circuit files, so a file run outside RigelSpice,
  or on another computer, does not carry it.
- One mode is chosen from a list of ready combinations; combining flags freely is out of scope.
- The target is ngspice 47. RigelSpice does not check the version or change the list for others.
- RigelSpice's checks of values typed in component popups are unchanged by the mode.
- Importing files of other simulators, such as LTspice `.asc` schematics, is out of scope.
- The dialog keeps its title, **Simulation settings**, and its other controls.
