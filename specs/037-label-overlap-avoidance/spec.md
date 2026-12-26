# Feature Specification: Labels That Do Not Overlap

**Feature Branch**: `enhancement/labels-overlapping`

**Created**: 2026-12-26

**Status**: Draft

**Input**: User description: "We need to enhance our labeling system to make sure labels do not overlap others or the wires. Ex. in image. We can do like other schematic simulators do." The image shows an ammeter whose name, "AM1", is written on top of the vertical wire that enters the meter from above.

## User Scenarios & Testing *(mandatory)*

In this specification a **label** is any text that the schematic writes for an item: the designator and value of a component, the name of a meter, and the name in a node label.

### User Story 1 - Labels find a free place by themselves (Priority: P1)

A designer draws a circuit and never has to think about where the labels go. Each label is written next to the item it belongs to, on a side where it covers no wire, no symbol and no other label. When the circuit changes, for example because a wire is drawn across the place a label occupies, the label moves to another free place next to its item.

**Why this priority**: this is the reported defect. A label crossed by a wire is hard to read and can be taken for the label of something else, and it happens today with an ordinary series circuit.

**Independent Test**: draw the circuit of the image (an ammeter in a vertical branch, two resistors and a ground) and check that no label touches a wire, a symbol or another label.

**Acceptance Scenarios**:

1. **Given** an upright meter with a wire on the lead above it, **When** the schematic is drawn, **Then** the meter's name stands clear of that wire, close to the meter.
2. **Given** a component whose labels stand on its default side, **When** the designer draws a wire through that place, **Then** the labels move to a free side of the same component.
3. **Given** that wire is deleted or undone, **When** the schematic is drawn, **Then** the labels return to the default side.
4. **Given** two parts side by side whose default label places collide, **When** the schematic is drawn, **Then** both labels are readable and each is clearly nearer to its own part than to the other.
5. **Given** a node label at a point where the default place of its name would cover a wire or a symbol, **When** it is drawn, **Then** the name stands on another side of the same point, and the label stays connected to the same net.
6. **Given** a schematic whose labels already stand clear, **When** it is opened, **Then** every label is where it was before this feature.

---

### User Story 2 - The designer puts a label where they want it (Priority: P2)

Where the automatic place is not the one the designer prefers, they drag the label to another place. It stays there, follows its item when the item moves or turns, and is saved with the schematic. A move can be undone like any other edit.

**Why this priority**: no automatic rule fits every drawing, and dense circuits can leave no good free place. It builds on story 1 but is not needed to fix the reported defect.

**Independent Test**: drag a component's label, move and rotate the component, save, reopen, and check the label kept its place relative to the component; then drag it again and undo and redo that move.

**Acceptance Scenarios**:

1. **Given** the Select tool, **When** the designer drags a label, **Then** only the label moves; its item and the circuit's connections do not change.
2. **Given** a label placed by hand, **When** its item is moved, **Then** the label keeps its position relative to the item.
3. **Given** a label placed by hand, **When** the schematic is saved, closed and reopened, **Then** the label is at the same place.
4. **Given** a label was just dragged, **When** the designer undoes, **Then** the label returns to where it was, and to automatic placement if it was automatic before.
5. **Given** that undo, **When** the designer redoes, **Then** the label is again where it was dragged.

---

### Edge Cases

- No free place exists near an item (a very dense drawing): the label takes the nearby place that covers the least, never covering another label if any place avoids it, and stays next to its item.
- A component is rotated or mirrored: labels stay upright and are placed again for the new shape.
- Values are long (a source with many parameters, a long model name): the whole text block is kept clear, not only its first line.
- A value or designator is edited and the text grows: the label moves if it no longer fits.
- A meter gains or loses its reading after a run: labels do not jump because of it.
- A net glows or an item is selected: labels change color only, never place.
- The view is zoomed or panned: labels keep the same place in the drawing.
- A label placed by hand is later crossed by a wire: it stays where the designer put it.
- A schematic saved by an earlier version: it opens unchanged apart from labels that overlapped, which are now placed clear.

## Requirements *(mandatory)*

### Functional Requirements

- **FR-001**: Automatically placed labels MUST NOT cover wires, junction dots, component symbols (including their pins and polarity marks), text blocks or other labels, whenever a free place exists next to the item.
- **FR-002**: A label MUST stay next to the item it names, such that a reader can tell which item it belongs to.
- **FR-003**: An item's default label place MUST be kept when it is free, so that drawings without overlaps look as they do today.
- **FR-004**: Labels MUST be placed again after every change to the drawing that affects them: adding, moving, rotating, mirroring, deleting, editing, pasting, undo and redo.
- **FR-005**: Placement MUST be predictable: the same drawing always gives the same label places, independent of zoom, pan, selection, glow, theme and the order of past edits.
- **FR-006**: An edit MUST NOT move labels that are not affected by it.
- **FR-007**: When no free place exists, the label MUST be written at the nearby place with the least overlap, and MUST never be hidden.
- **FR-008**: Clicking, double-clicking and probing a label MUST keep working at the place where the label is drawn.
- **FR-009**: Label placement MUST NOT change the netlist, the connections or the simulation results.
- **FR-010**: Users MUST be able to drag a label of a component, meter or node label to a place of their choice; undo and redo MUST work for such a move.
- **FR-011**: A place chosen by hand MUST be kept relative to its item and saved with the schematic; schematics without such places MUST open as before.

### Key Entities

- **Label**: the text of one item as one block (designator and value together, a meter name, or a node name). It has an owner item, a size given by its text, and a place relative to the owner.
- **Label place**: either automatic (derived from the drawing, not stored) or chosen by the designer (stored with the schematic).

## Success Criteria *(mandatory)*

### Measurable Outcomes

- **SC-001**: In the circuit of the reported image, no label touches a wire, a symbol or another label.
- **SC-002**: In all example circuits shipped with the application, no automatically placed label covers a wire, a symbol or another label, except where no place next to the item is free.
- **SC-003**: Editing stays smooth on a schematic with 200 components: a frame is produced within 16.7 ms while placing, dragging, panning and zooming.
- **SC-004**: A designer can move a label to a chosen place with a single drag.

## Assumptions

- The designator and value of a component move together as one block, as they are drawn today.
- Labels stay horizontal; they are not rotated to fit.
- Painted shapes and pictures are decoration and are not treated as obstacles; labels may be drawn over them.
- Text written inside a symbol (pin names, the letter of a meter, polarity marks) belongs to the symbol and does not move.
- Wires and components are never moved to make room for a label.
- Plot, panel and dialog text are out of scope; this feature covers the schematic drawing only.
- The user manual is updated with this feature, and the icon and thumbnail are reviewed, as the project constitution requires.
