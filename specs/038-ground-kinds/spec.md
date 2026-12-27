# Feature Specification: Ground Kinds

**Feature Branch**: `enhancement/ground-kinds`

**Created**: 2026-12-27

**Status**: Draft

**Input**: User description: "We need new kinds of ground like chassis and digital ground icons to use in our circuits. We can select them pressing many times the key \"g\"."

## User Scenarios & Testing *(mandatory)*

### User Story 1 - Choose a ground kind with the G key (Priority: P1)

A circuit designer presses `G` and the ordinary ground is attached to the pointer. Pressing `G`
again changes the attached symbol to chassis ground, again to digital ground, and once more back
to ordinary ground. A click places the kind that is shown.

**Why this priority**: this is the requested way of working, and with the two new symbols it is a
complete, usable feature on its own.

**Independent Test**: press `G` one to four times, place a ground after each, and check the symbol
of each placed ground.

**Acceptance Scenarios**:

1. **Given** the schematic with nothing attached, **When** the user presses `G` once, **Then** the
   ordinary ground is attached to the pointer, as it is today.
2. **Given** an ordinary ground attached, **When** the user presses `G`, **Then** a chassis ground
   is attached in its place; a further press attaches a digital ground, and a further one the
   ordinary ground again.
3. **Given** a chassis or digital ground attached, **When** the user clicks a wire or a terminal,
   **Then** that kind is placed and connected there, and it stays attached for the next click.
4. **Given** another part attached, **When** the user presses `G`, **Then** the ordinary ground is
   attached first.

---

### User Story 2 - Simulate and keep a circuit with the new grounds (Priority: P2)

A designer uses chassis and digital grounds where the drawing calls for them, runs the simulation,
saves the circuit and opens it again.

**Why this priority**: a symbol that cannot be simulated or is lost on saving is of no use, but
this story needs the symbols of story 1.

**Independent Test**: build a source and resistor circuit using each ground kind, simulate it,
save it, reopen it and compare.

**Acceptance Scenarios**:

1. **Given** a circuit whose reference symbols are chassis or digital grounds, **When** the user
   simulates it, **Then** each of them is node 0 and the results equal those of the same circuit drawn with
   ordinary grounds.
2. **Given** a saved circuit with all three kinds, **When** it is opened again, **Then** every
   ground has the same kind, position and rotation.
3. **Given** a circuit saved before this feature, **When** it is opened, **Then** it looks and
   simulates as before.
4. **Given** a selection that holds chassis or digital grounds, **When** the user moves, copies,
   pastes, rotates, mirrors, deletes or undoes, **Then** they behave as the ordinary ground does.

---

### User Story 3 - Find the new grounds without the keyboard (Priority: P3)

A user who does not know the shortcut finds each ground kind in the component panel, with its own
icon and name, and reads about them in the manual.

**Why this priority**: it makes the feature discoverable, while stories 1 and 2 already deliver it
to keyboard users.

**Independent Test**: open the component panel, place each ground kind from it, and read the
tooltips and the manual.

**Acceptance Scenarios**:

1. **Given** the component panel, **When** the user looks at the group that holds ground, **Then**
   three grounds are listed, each with a distinct icon and a tooltip with its name and how many
   presses of `G` reach it.
2. **Given** a ground is attached, **When** the user reads the status line, **Then** it names the
   kind and says that `G` changes it.

---

### Edge Cases

- Rotating or mirroring an attached ground and then pressing `G`: the next kind behaves as other
  keys that cycle through kinds already do.
- `G` typed in a text field or dialog only types the letter.
- A circuit with no ground of any kind still warns that there is no ground.
- A chassis or digital ground, like the ordinary one, has no designator, value, label or settings,
  and probing its node gives the same answer as probing ordinary ground.
- Labels moved automatically to avoid overlaps keep clear of the new symbols.
- A circuit using the new kinds, opened in an older version of the application, is not silently
  changed: the older version reports that it cannot read it.
- Netlist import continues to produce ordinary grounds, because a netlist does not record a symbol.

## Requirements *(mandatory)*

### Functional Requirements

- **FR-001**: The system MUST offer three ground kinds: ordinary ground (the existing one), chassis
  ground and digital ground.
- **FR-002**: Each kind MUST have a symbol that is told apart at a glance, on the canvas and in the
  component panel, in every theme. Chassis and digital ground MUST follow their customary drawings:
  a horizontal bar with slanted strokes under it, and a downward-pointing triangle.
- **FR-003**: Repeated presses of `G` MUST cycle ordinary, chassis, digital and back to ordinary,
  following the same rules as the other keys that cycle through part kinds.
- **FR-004**: All three kinds MUST be placeable from the component panel.
- **FR-005**: All three kinds MUST connect through a single terminal and support the same editing
  operations as the ordinary ground.
- **FR-006**: In a simulation, chassis and digital ground MUST be node 0, the same as ordinary
  ground. The kinds differ only in their drawing and name.
- **FR-007**: Saving and opening a circuit MUST preserve the kind of every ground.
- **FR-008**: Circuits saved before this feature MUST open and simulate unchanged.
- **FR-009**: Tooltips, menus, the status line and the user manual, with illustrations, MUST name
  the three kinds, describe the `G` cycle and state what each kind means in a simulation.

### Key Entities

- **Ground symbol**: a one-terminal mark on the schematic, with a kind (ordinary, chassis,
  digital), a position and an orientation, and no name or value.

## Success Criteria *(mandatory)*

### Measurable Outcomes

- **SC-001**: A user places any of the three grounds with at most three key presses and one click.
- **SC-002**: All existing circuits and examples produce the same simulation results as before.
- **SC-003**: After saving and reopening, 100% of grounds keep their kind.
- **SC-004**: Cycling the attached ground and moving it over a large circuit stays at 60 frames per
  second.

## Assumptions

- Separate ground nets, such as an isolated chassis or digital return, are out of scope.
- Two new kinds are enough for this feature; earth, analog or power ground variants can be added
  later.
- The existing ground keeps its symbol and remains the first kind of the cycle.
- `G` chooses the kind for placement. A placed ground is changed by deleting it and placing another.
- User-drawn ground symbols are out of scope.
- The application icon and repository thumbnail are reviewed during planning, as the project rules
  require.
