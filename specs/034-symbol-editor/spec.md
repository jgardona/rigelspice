# Feature Specification: Symbol Editor

**Feature Branch**: `034-symbol-editor`

**Created**: 2026-12-14

**Status**: Draft

**Input**: User description: "Using our conversation, we will develop a symbol editor with the specs you read from the symbol collection. Only a symbol editor. The symbol library, will permit us to load a symbol from a file. Together with schematics editor, we will have an option like tabs to change schematics view and symbol editor. Also, you need to migrate all this symbols, and put them in a folder. Please, use our default design specs. Respect our interface design." Two screenshots accompany it: a **From file** button beside **Close** in the symbol gallery, and **Schematics** and **Symbol Editor** tabs above the canvas.

## Background

A part from a model file is drawn as a box with numbered pins, or with one of 28 built-in
symbols. A box hides what each pin does: with the `LM317-1` regulator, pin 2 (adjust) sits where a
user expects the output, which led to a wrongly wired circuit. An existing symbol collection holds
1228 symbol files with named, sensibly placed pins (at most 26 per symbol), drawn from a small set
of shapes: lines, rectangles, ellipses, arcs, triangles, coils, zigzags, texts and pins.

## Clarifications

### Session 2026-12-14

- Q: Which files does **From file…** read? → A: Only RigelSpice symbol files, which have the
  extension `.rsym`.

## User Scenarios & Testing *(mandatory)*

### User Story 1 - Edit a symbol in its own view (Priority: P1)

The user switches from the schematic to the **Symbol Editor** tab, draws or changes a symbol
(shapes, texts and pins), saves it to a file, and switches back to find the schematic as it was.

**Why this priority**: It is the core of the request. Without it there is no way to make or correct
a symbol.

**Independent Test**: Open the tab, draw a three-pin regulator, save it, restart the program, open
the file and compare. Switch back to the schematic and check that nothing changed there.

**Acceptance Scenarios**:

1. **Given** a schematic is open, **When** the user looks above the canvas, **Then** tabs
   **Schematics** and **Symbol Editor** are shown, with the current one marked.
2. **Given** the Symbol Editor tab, **When** the user places shapes, texts and pins, **Then** they
   appear on a grid drawn like the schematic's, and the component panel offers the symbol tools
   instead of circuit components.
3. **Given** an unsaved symbol, **When** the user saves it and opens it again, **Then** every
   shape, text and pin, with pin names and order, is the same.
4. **Given** changes in both views, **When** the user switches tabs, **Then** each view keeps its
   content, zoom, position, selection and undo history.
5. **Given** an unsaved symbol, **When** the user starts a new one, opens another or quits,
   **Then** the program asks whether to save, as it does for a circuit.

---

### User Story 2 - Use a symbol file for a part (Priority: P2)

In the symbol gallery of a SPICE library device the user presses **From file…**, chooses a `.rsym`
symbol file, says which part pin belongs to each symbol pin, and the part is drawn with that symbol.

**Why this priority**: It is what makes an edited or migrated symbol useful in a circuit.

**Independent Test**: With a symbol file that has three pins, apply it to `LM317-1`, wire the
circuit and simulate. The results equal those with the box symbol.

**Acceptance Scenarios**:

1. **Given** the gallery is open for a part, **When** the user looks at its button row, **Then**
   **From file…** stands beside **Close**.
2. **Given** a symbol file with as many pins as the part, **When** the user chooses it, **Then** its
   preview and a pin assignment table are shown, and after **OK** the schematic draws the part with
   it, its pins connecting where the symbol puts them.
3. **Given** a symbol file with another number of pins, **When** the user chooses it, **Then** a
   message states both numbers and the part keeps its symbol.
4. **Given** a saved circuit that uses a symbol from a file, **When** that file is moved or deleted
   and the circuit is opened, **Then** the circuit looks the same.
5. **Given** a part drawn with a symbol from a file, **When** the netlist is made, **Then** it is
   identical to the one made with the box symbol.

---

### User Story 3 - Have the collected symbols ready to use (Priority: P3)

All symbol files of the collection are converted once into RigelSpice `.rsym` files in a folder
outside the repository, arranged in folders as in the source, so the user can browse to them.

**Why this priority**: It saves redrawing a large collection. It depends on the file format that
stories 1 and 2 establish.

**Independent Test**: Run the conversion, compare the number of files and pins with the source, and
open a sample from each folder in the Symbol Editor.

**Acceptance Scenarios**:

1. **Given** the collection, **When** the conversion runs, **Then** each of the 1228 source
   files gives one symbol file or appears in a report with the reason it did not.
2. **Given** the converted `LM317-1` symbol, **When** it is opened, **Then** `IN` is on the left,
   `OUT` on the right and `ADJ` below, and the pin order is `IN`, `ADJ`, `OUT`.

---

### Edge Cases

- A symbol with no pins (60 source files): it can be opened and edited, and cannot be applied to a
  part.
- Two pins with the same name, or a pin without a name (36 in the source): allowed; the pin order
  tells them apart.
- Two pins at the same point, or a pin off the grid: saving is refused, naming the pins.
- A file that is not a symbol, is damaged, is too large or comes from a newer version: a message
  names the file and the reason, and what was open stays.
- A symbol larger than the view: **Fit View** shows all of it.
- A symbol file changed after it was applied to a part: the circuit keeps its copy until the user
  chooses the file again.
- The part of a device changes to one with another number of pins: the box returns, as with gallery
  symbols.
- A conversion run when the output folder already exists: it does not overwrite files that the
  user changed.

## Requirements *(mandatory)*

### Functional Requirements

**Views**

- **FR-001**: The window MUST offer the tabs **Schematics** and **Symbol Editor** above the canvas,
  and MUST start on **Schematics**.
- **FR-002**: Switching tabs MUST keep the state of both views. Plot pane, bottom panel and a
  running simulation MUST be unaffected.
- **FR-003**: Menu entries and shortcuts for files, undo, clipboard, rotate, mirror, delete and fit
  view MUST act on the view that is shown. Commands that only apply to circuits, such as placing a
  wire, MUST be unavailable in the Symbol Editor.

**Editing**

- **FR-004**: Users MUST be able to place lines, rectangles, ellipses, arcs, triangles, coils,
  zigzags, texts and pins. Closed shapes MUST be either outlined or filled.
- **FR-005**: Users MUST be able to select, move, resize, rotate, mirror, delete, copy and paste
  items, with undo and redo, in the same way as in the schematic.
- **FR-006**: Each pin MUST have a name and a position in the pin order, both editable. Pins MUST
  lie on the schematic grid; other items MAY use a finer spacing.
- **FR-007**: The editor MUST show the symbol's origin and the place of each pin's connection.
- **FR-008**: Users MUST be able to create, open, save and save under another name a `.rsym` symbol
  file.
  A symbol MUST have a name and MAY have a description.
- **FR-009**: Unsaved changes MUST be marked and MUST NOT be lost without asking.
- **FR-010**: A symbol MUST hold up to 64 pins, the limit of a part.

**Using symbols**

- **FR-011**: The symbol gallery MUST have a **From file…** button beside **Close**. Its file
  chooser MUST offer only `.rsym` files, and no other format is read.
- **FR-012**: A symbol from a file MUST be accepted only if its number of pins equals the part's.
- **FR-013**: Pins MUST be assigned by name when every name matches a part pin, and otherwise in
  order. The user MUST be able to change the assignment.
- **FR-014**: A circuit MUST store its own copy of an applied symbol. Changing the symbol file MUST
  NOT change saved circuits, and the netlist MUST NOT depend on the symbol.

**Migration**

- **FR-015**: Every symbol file of the collection MUST be converted to a `.rsym` file
  outside the repository, keeping its folder, name, description, shapes, pins, pin names and pin
  order.
- **FR-016**: The source files' placeholder texts (designator, model name and texts with `<…>` fields) MUST
  NOT be drawn; RigelSpice shows its own designator and value.
- **FR-017**: The conversion MUST report every file and every item that it could not carry over,
  and MUST leave the source files unchanged.
- **FR-018**: The embedded simulation models of a symbol file are not converted; they are kept in
  separate model libraries.

**Interface design**

- **FR-019**: The new views, tabs, tools and dialogs MUST follow the existing interface: both
  themes, the look of buttons, chosen items and tabs, the dialog frame with **OK** and **Cancel**,
  `Esc` and `Enter`, hints above the canvas, tooltips and names for assistive tools.
- **FR-020**: Symbols MUST be drawn in the colors that components have in the current theme.
  Colors stored in the source files are not kept.
- **FR-021**: Every new or changed element MUST respond within one frame at 60 frames per second,
  including with a symbol of 500 items and 64 pins.
- **FR-022**: The user manual MUST explain and illustrate the tabs, the Symbol Editor and
  **From file…**, and the icon and thumbnail MUST be reviewed.

### Key Entities

- **Symbol**: a name, a description, an origin, drawn items and an ordered set of pins. Holds no
  simulation model.
- **Pin**: a name, a position on the grid and its place in the pin order.
- **Drawn item**: a line, rectangle, ellipse, arc, triangle, coil, zigzag or text, with outline or
  fill.
- **Symbol file**: one symbol saved on its own with the extension `.rsym`, which can be shared
  and reopened.
- **Applied symbol**: the copy of a symbol inside a circuit, with the assignment of part pins to
  symbol pins.

## Success Criteria *(mandatory)*

### Measurable Outcomes

- **SC-001**: A user draws and saves a three-pin box symbol with named pins in under 5 minutes.
- **SC-002**: Applying a symbol file to a part takes at most 5 actions from the open gallery when
  pin names or order already match.
- **SC-003**: All 1228 source files are accounted for: converted or listed with a reason, and at
  least 98% converted.
- **SC-004**: Every converted symbol has the same number of pins, pin names and pin order as its
  source.
- **SC-005**: A symbol saved, opened and saved again gives the same file.
- **SC-006**: A circuit simulates with identical results before and after a part's symbol is
  replaced.
- **SC-007**: 95% of frames while editing, switching tabs and choosing a symbol take at most
  16.7 ms.

## Assumptions

- "Default design specs" means the project constitution and the interface the program has today.
- "Only a symbol editor" excludes a library browser or manager, searching symbols, editing
  simulation models, and attaching a model to a symbol file.
- Symbols from files apply to the **SPICE Library Device**, which has the gallery. Other components
  keep their symbols.
- The one-time conversion is done outside the project; the program and the repository read only
  `.rsym` symbol files.
- The arrow in the screenshot marks the new button's place; the button is styled like **Close**.
- Converted symbols are for the user's own use and are not shipped with RigelSpice. Shipping any
  would need a separate check of origin and license.
- Circuits that use a symbol from a file need a RigelSpice version with this feature.
