# Feature Specification: Bottom Panel with Simulation and Compiler Tabs

**Feature Branch**: `feature/bottom-panel`

**Created**: 2026-12-03

**Status**: Draft

**Input**: User description: "We will create a bottom panel that will contain two tabs, Simulation and Compiler. The Simulation tab shows the logs and information about the simulation, and has Simulate and Stop buttons with icons. The Compiler tab is a placeholder for now. Simulate runs the simulation; Stop aborts it. The bottom panel must be retractable." A screenshot of the Qucs-S messages dock was attached as the visual reference.

## User Scenarios & Testing *(mandatory)*

### User Story 1 - Run a simulation and read what happened (Priority: P1)

A user has a circuit open. In the bottom panel, on the Simulation tab, they press **Simulate**. The panel shows that the simulation is running, then whether it succeeded, failed or was stopped, with the simulator's log below, without opening any other window.

**Why this priority**: This is the core of the request: starting a run and seeing its outcome in one permanent place.

**Independent Test**: Open an example circuit, press Simulate, and check the status line and log in the panel.

**Acceptance Scenarios**:

1. **Given** a valid circuit and no run in progress, **When** the user presses Simulate, **Then** a simulation starts and the status line says it is running.
2. **Given** a running simulation, **When** it succeeds, **Then** the status line shows a success mark and message, the log holds the simulator's output, and the results are plotted as they are today.
3. **Given** a running simulation, **When** it fails, **Then** the status line shows a failure mark and the reason, and error lines in the log stand out from the others.
4. **Given** no simulation has run, **When** the user looks at the tab, **Then** it says that no simulation has run yet.

---

### User Story 2 - Stop a running simulation (Priority: P2)

A simulation takes too long or was started by mistake. The user presses **Stop** and the run is aborted.

**Why this priority**: Without it a long run can only be waited out from the panel.

**Independent Test**: Start a long simulation, press Stop, and check that the run ends as stopped and a new one can be started.

**Acceptance Scenarios**:

1. **Given** no run in progress, **When** the user looks at the toolbar, **Then** Simulate is enabled and Stop is disabled.
2. **Given** a run in progress, **When** the user looks at the toolbar, **Then** Stop is enabled and Simulate is disabled.
3. **Given** a run in progress, **When** the user presses Stop, **Then** the run is aborted, the status line says it was stopped, the log keeps the output received, and the plot keeps the results of the last successful run.

---

### User Story 3 - Retract and restore the panel (Priority: P3)

The user wants more room for the schematic, so they retract the panel, and expand it again when they want the log.

**Why this priority**: It protects the drawing area, but the panel is usable without it.

**Independent Test**: Retract and expand the panel, resize it, restart the application, and check that the state is the same.

**Acceptance Scenarios**:

1. **Given** an expanded panel, **When** the user retracts it, **Then** only the tab strip remains and the schematic takes the freed space.
2. **Given** a retracted panel, **When** the user selects a tab, **Then** the panel expands on that tab at its previous height.
3. **Given** an expanded panel, **When** the user drags its upper edge, **Then** its height changes.
4. **Given** a retracted or resized panel, **When** the application is restarted, **Then** the panel returns as it was left.

---

### User Story 4 - See the Compiler tab (Priority: P4)

The user can switch to a **Compiler** tab, which only says that it is not available yet.

**Why this priority**: A placeholder with no function yet.

**Independent Test**: Switch to Compiler and back.

**Acceptance Scenarios**:

1. **Given** the panel, **When** the user selects Compiler, **Then** a short "not available yet" note is shown with no controls.
2. **Given** the Compiler tab, **When** the user returns to Simulation, **Then** the status line and log are unchanged.

### Edge Cases

- The circuit has check warnings: Simulate asks for confirmation exactly as running from the menu does.
- The simulator is not installed or the netlist cannot be generated: the status line shows the failure and its reason.
- The run finishes just as Stop is pressed: the panel shows whichever final state the run reached, once.
- A very long log (100,000 lines) or very long lines: the panel stays responsive and every line can be scrolled to.
- A new run starts: the previous log is replaced.
- Another circuit is opened: the log of the last run remains until the next run.
- The window is very small, or the plot pane is also docked at the bottom: panel, plot and schematic do not overlap, and the panel can still be retracted.
- A run is started from the menu or keyboard while the panel is retracted.

## Requirements *(mandatory)*

### Functional Requirements

**Panel**

- **FR-001**: The application MUST provide a panel at the bottom of the main window, above the status bar.
- **FR-002**: The panel MUST have two tabs, **Simulation** and **Compiler**, shown along its bottom edge, with the selected one marked. Simulation is selected by default.
- **FR-003**: Users MUST be able to retract the panel to its tab strip and expand it again.
- **FR-004**: Users MUST be able to change the height of the expanded panel, within limits that leave the schematic usable.
- **FR-005**: The application MUST remember whether the panel is retracted and its height across restarts.
- **FR-006**: Starting a run by any means MUST expand a retracted panel on the Simulation tab.

**Simulation tab**

- **FR-007**: The tab MUST show, from top to bottom: a toolbar with **Simulate** and **Stop**, a status line, and a scrollable log.
- **FR-008**: Both buttons MUST have an icon and a text label: a gear for Simulate and a square for Stop, readable in the dark and light themes.
- **FR-009**: Simulate MUST do exactly what Simulation → Run does, including the circuit checks.
- **FR-010**: Stop MUST do exactly what Simulation → Stop does, aborting the run in progress.
- **FR-011**: Simulate MUST be enabled only when no run is in progress, and Stop only while one is.
- **FR-012**: The status line MUST tell apart not yet run, running, succeeded, failed (with reason) and stopped, using text and a mark, not color alone.
- **FR-013**: The log MUST show the simulator's output lines in order, with errors and warnings distinguished from ordinary lines.
- **FR-014**: The log MUST grow while the simulation runs, and follow the newest line unless the user has scrolled away from the end.
- **FR-015**: Users MUST be able to select and copy log text.
- **FR-016**: A failed run MUST be reported in the panel, which expands if needed, in place of the log window that opens by itself today.
- **FR-017**: Simulation → Show Output Log MUST open the panel on the Simulation tab, replacing the separate log window.

**Compiler tab**

- **FR-018**: The Compiler tab MUST show only a note that it is not available yet.

### Key Entities

- **Panel state**: retracted or expanded, height, and selected tab.
- **Run report**: the state of the current or last run, its failure reason if any, and its log lines.

## Success Criteria *(mandatory)*

### Measurable Outcomes

- **SC-001**: A user can start a simulation and read its outcome and log with one click and no extra window.
- **SC-002**: New simulator output appears in the panel within 0.5 seconds while a run is in progress.
- **SC-003**: After Stop is pressed, the run is shown as stopped within 1 second.
- **SC-004**: Retracting or expanding the panel takes one click.
- **SC-005**: With a 100,000-line log, scrolling, resizing and switching tabs keep 95% of frames within 16.7 ms.

## Assumptions

- Menu entries and shortcuts for Run and Stop remain; the buttons are another way to reach them.
- The plot pane and the status bar remain as they are.
- The screenshot is a guide to the layout, not to be copied pixel for pixel. The text "Now place diagram on schematic" does not apply, since RigelSpice plots results by itself.
- The selected tab need not be remembered across restarts.
- Saving, searching and clearing the log are out of scope, as is anything the Compiler tab will later do.
- The reference behavior is the messages dock of Qucs-S (`../qucs_s`).
- As the constitution requires, the user manual is updated and the icon and thumbnail are reviewed.
