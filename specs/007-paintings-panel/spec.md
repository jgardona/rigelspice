# Feature Specification: Paintings Panel with Transparency

**Feature Branch**: `feature/bring-paintings-tools`

**Created**: 2026-11-29

**Status**: Draft

**Input**: User description: "We need to bring the paintings panel from qucs-s to rigelspice and put it in our right panel. It will work as qucs-s, and we have the qucs-s source code in our Rust root folder. We will put one additional feature that is an alpha option for the colors, so, all geometric strokes or filled may have transparency."

Paintings are drawings that annotate a circuit and have no effect on its simulation. Qucs-S offers
nine: **Line**, **Arrow**, **Text**, **Ellipse**, **filled Ellipse**, **Rectangle**,
**filled Rectangle**, **Elliptic Arc** and **Image**. The reference behavior is in
`../qucs_s/qucs/paintings/` (one source file per painting, plus `filldialog.cpp`,
`arrowdialog.cpp` and `graphictextdialog.cpp`), `../qucs_s/qucs/mouseactions.cpp` (placing and
double-click editing) and `../qucs_s/qucs/schematic.cpp` (drawing order).

## User Scenarios & Testing *(mandatory)*

### User Story 1 - Annotate a circuit with shapes (Priority: P1)

A user wants to point out and group parts of a circuit. In the right panel, below the component
groups, they find a **Paintings** group. They choose a line, arrow, rectangle or ellipse (outline
or filled), click the canvas to start the shape, move the pointer to size it and click again to
finish it. The drawing is saved with the circuit.

**Why this priority**: it delivers the panel and the most used paintings, and it establishes
placing, selecting and saving that all other paintings reuse.

**Independent Test**: draw one of each of the six shapes on a circuit, save, reopen and simulate.
The shapes return unchanged and the results equal those of the circuit without them.

**Acceptance Scenarios**:

1. **Given** the application is open, **When** the user looks at the right panel, **Then** a
   **Paintings** group follows the component groups, with an icon and a tooltip for each painting.
2. **Given** the Rectangle tool is chosen, **When** the user clicks one corner, moves the pointer
   and clicks the opposite corner, **Then** a rectangle spans those points, having been previewed
   while the pointer moved.
3. **Given** a painting tool has just finished a shape, **When** the user clicks again, **Then** a
   new shape of the same kind starts, until `Esc` or another tool is chosen.
4. **Given** an arrow being drawn, **When** the user clicks the start and then the end, **Then**
   the arrow head is at the end point.
5. **Given** a circuit with paintings, **When** the user saves, closes and reopens it, **Then**
   every painting has the same position, size and appearance.
6. **Given** a circuit with paintings, **When** the user runs a simulation, **Then** the results
   are the same as without the paintings.

---

### User Story 2 - Change the appearance, including transparency (Priority: P1)

A user double-clicks a painting and sets its line color, line width and line style, and for closed
shapes whether it is filled, with which color and fill style. Every line color and fill color has
its own transparency (alpha), so the user can, for example, lay a faint colored area over a part
of the circuit and still read what is underneath. Text color and whole images can be made
transparent in the same way, for example for a watermark.

**Why this priority**: it completes the Qucs-S behavior of the shapes and delivers the one
addition requested.

**Independent Test**: place a filled rectangle over a resistor, set the fill to half transparent,
and confirm the resistor stays visible on screen and after reopening.

**Acceptance Scenarios**:

1. **Given** a rectangle, **When** the user double-clicks it, **Then** a dialog shows its line
   width, line color, line style, whether filling is enabled, fill color and fill style.
2. **Given** that dialog, **When** the user picks a color, **Then** they can also set its alpha
   from fully transparent to fully opaque and see the effect on a preview.
3. **Given** a shape with a half transparent fill and an opaque line, **When** it covers part of
   the circuit, **Then** the circuit shows through the fill and the line stays solid.
4. **Given** an arrow, **When** the user edits it, **Then** they can also set the head length, head
   width and head style (two lines or filled).
5. **Given** a changed dialog, **When** the user chooses **Cancel**, **Then** the painting is
   unchanged; **When** they choose **OK**, **Then** the change applies and one undo reverts it.
6. **Given** a text or an image over the circuit, **When** the user lowers its alpha or opacity,
   **Then** the circuit shows through it.

---

### User Story 3 - Move, resize and rearrange paintings (Priority: P2)

A user adjusts a drawing like any other item: selecting it, dragging it, dragging its handles to
resize it, rotating, mirroring, copying and deleting it, together with components when wanted.

**Why this priority**: drawings rarely fit at the first attempt, but a user can already delete and
redraw with the first two stories.

**Independent Test**: select a mix of paintings and components, move, rotate, mirror, copy, paste,
delete and undo them.

**Acceptance Scenarios**:

1. **Given** a selected line or arrow, **When** the user drags one of its end handles, **Then**
   only that end moves.
2. **Given** a selected rectangle, ellipse, arc or image, **When** the user drags a corner handle,
   **Then** that corner moves and the opposite corner stays.
3. **Given** an outline shape, **When** the user clicks inside it away from the line, **Then** the
   shape is not selected and items inside it can be selected; **When** the shape is filled,
   **Then** a click inside selects it.
4. **Given** paintings and components selected together, **When** the user moves, rotates,
   mirrors, copies, pastes or deletes the selection, **Then** all selected items are treated
   together.

---

### User Story 4 - Add text and elliptic arcs (Priority: P2)

A user writes a title or note with a chosen color, size and rotation, and draws an elliptic arc to
indicate a direction or a loop.

**Why this priority**: both complete the Qucs-S set and are common in annotated schematics, but
need their own interaction beyond the basic shapes.

**Independent Test**: place a rotated text with a Greek letter and a subscript, and an arc; save
and reopen.

**Acceptance Scenarios**:

1. **Given** the Text tool, **When** the user clicks the canvas, **Then** a dialog asks for the
   text, its color with alpha, size and rotation angle, and **OK** places it at that point.
2. **Given** that dialog, **When** the text is empty and the user chooses **OK**, **Then** an error
   is shown and nothing is placed.
3. **Given** text containing `\tau`, `_{out}` or `^{2}`, **When** it is shown, **Then** it appears
   as the Greek letter, a subscript or a superscript.
4. **Given** the Elliptic Arc tool, **When** the user clicks two opposite corners of the bounds,
   then the start of the arc, then its end, **Then** the arc is placed, with a preview at each
   step.

---

### User Story 5 - Place images (Priority: P3)

A user adds a picture, such as a logo, photo or block diagram, to the circuit, sizes it and keeps
it with the circuit file.

**Why this priority**: useful for documentation but needed least often, and independent of the
other paintings.

**Independent Test**: insert a picture, save, move the original picture file away and reopen the
circuit.

**Acceptance Scenarios**:

1. **Given** the Image tool, **When** the user clicks the canvas and chooses a picture file,
   **Then** the picture appears at that point.
2. **Given** an image dialog, **When** the user changes the width with **Keep aspect ratio** on,
   **Then** the height follows; **When** they choose **Reset to original dimensions**, **Then** the
   picture returns to its own size.
3. **Given** a saved circuit with an image, **When** the picture file is no longer available,
   **Then** the circuit still shows the image.
4. **Given** a file that is not a readable picture, **When** the user chooses it, **Then** the
   reason is shown and the circuit is unchanged.

---

### Edge Cases

- A shape whose two clicks are at the same point, or an arc whose bounds have no width or height,
  is not created; the tool stays ready.
- `Esc` or choosing another tool during a shape discards the unfinished shape and records no undo
  step.
- Resizing a corner past the opposite corner leaves a valid, editable shape spanned by both
  corners.
- A shape with a fully transparent line and fill remains selectable and editable, and its selection
  is visible.
- Line widths, head sizes, text sizes and angles outside their allowed range, or not numbers, are
  not accepted.
- A circuit containing only paintings can be saved, reopened and fitted to the view;
  simulating it reports the same problem as an empty circuit.
- A damaged painting entry in a file produces a load warning with its line number and the rest of
  the circuit opens.
- Overlapping paintings: later ones are drawn on top, and a click selects the topmost.
- Very large pictures: a picture above the size limit is refused with the reason.
- Paintings must remain visible in both the light and the dark theme when their colors are left at
  the default.

## Requirements *(mandatory)*

### Functional Requirements

**Panel and placing**

- **FR-001**: The right panel MUST show a **Paintings** group after the component groups, with
  nine entries named as in Qucs-S: Line, Arrow, Text, Ellipse, filled Ellipse, Rectangle, filled
  Rectangle, Elliptic Arc and Image. Each MUST have its own recognizable icon, a tooltip with its
  name and a visible active state, consistent with the other panel entries.
- **FR-002**: Line, Arrow, Rectangle and Ellipse (outline and filled) MUST be placed with two
  clicks (start or corner, then end or opposite corner) with a live preview between them.
- **FR-003**: Elliptic Arc MUST be placed with four clicks: two opposite corners of the bounds,
  the start angle and the end angle, with a preview at each step.
- **FR-004**: Text and Image MUST open their dialog on the placing click and appear at that point
  when confirmed.
- **FR-005**: Painting points MUST snap to the canvas grid.
- **FR-006**: A painting tool MUST stay active after placing until `Esc` or another tool is chosen.

**Appearance**

- **FR-007**: Double-clicking a painting MUST open a properties dialog; changes apply only on
  **OK**.
- **FR-008**: Every shape MUST offer a line color, a line width from 0 (thinnest) to 100 and the
  line styles solid, dash, dot, dash dot and dash dot dot.
- **FR-009**: Rectangle and Ellipse MUST offer **enable filling**, a fill color and the fill styles
  of Qucs-S: no filling, solid, dense 1 to dense 7, horizontal lines, vertical lines, crossed
  lines, hatched backwards, hatched forwards and diagonal crossed. The outline and filled panel
  entries differ only in the initial setting of **enable filling**.
- **FR-010**: Arrow MUST offer head length and head width from 0 to 100 and the head styles two
  lines and filled.
- **FR-011**: Text MUST offer multi-line content, color with alpha, size from 1 to 50 and a rotation angle
  from 0 to 359 degrees, and MUST render the Qucs-S notation for special characters
  (LaTeX-style names such as `\tau`), subscripts `_{..}` and superscripts `^{..}`.
- **FR-012**: Image MUST offer the picture file, width, height, opacity, **Keep aspect ratio** and
  **Reset to original dimensions**, and MUST accept BMP, GIF, JPEG, PNG and SVG pictures.
- **FR-013**: The picture MUST be chosen from a file on the user's computer. The Qucs-S
  **Gallery...** browser is not part of this feature.
- **FR-014**: New paintings MUST start with the Qucs-S defaults: thinnest solid line, light gray
  solid fill, arrow head with two lines, length 20 and width 8, and unrotated text. Default line
  and text color MUST contrast with the canvas in the current theme.

**Transparency**

- **FR-015**: Every line color and every fill color of the geometric paintings (line, arrow,
  ellipse, rectangle, elliptic arc) MUST have an alpha setting from fully transparent (0%) to fully
  opaque (100%), set independently for line and fill, defaulting to fully opaque.
- **FR-016**: Text color MUST have the same alpha setting, and an image MUST have an opacity
  setting for the whole picture, both from 0% to 100% and fully opaque by default. A picture's own
  transparent areas MUST stay transparent.
- **FR-017**: Transparency MUST look the same on the canvas before saving and after reopening. A
  line or filled area MUST have uniform transparency, without darker spots where its own parts
  meet.

**Editing**

- **FR-018**: Paintings MUST support the same selection as other items: click, `Shift`+click, area
  selection and select all, mixed with components, wires, labels and text blocks.
- **FR-019**: Selection MUST follow Qucs-S: an outline shape is selected near its line, a filled
  shape also from inside, text and images anywhere within their bounds.
- **FR-020**: A selected painting MUST show it is selected and show resize handles: at both ends of
  a line or arrow, and at the four corners of a rectangle, ellipse, arc or image. Dragging an image
  corner MUST respect **Keep aspect ratio**.
- **FR-021**: Paintings MUST support move, rotate, mirror, delete, cut, copy, paste, undo and redo
  with the existing commands, each completed action being one undo step.

**Persistence and effects**

- **FR-022**: Paintings MUST be saved in the circuit file with all properties, including picture
  content, and the file MUST remain directly runnable by ngspice.
- **FR-023**: Files saved by earlier RigelSpice versions MUST still open unchanged.
- **FR-024**: Paintings MUST NOT affect connectivity, circuit checks, the netlist sent to the
  simulator or results, and MUST NOT connect to terminals or wires.
- **FR-025**: Paintings MUST be drawn above circuit items, in the order they were placed, and
  **Fit View** MUST include them.
- **FR-026**: The user manual MUST describe every painting, its dialog and transparency, with
  illustrations, and the icon and thumbnail MUST be reviewed.

### Key Entities

- **Painting**: a drawing item of the circuit with a kind, position, drawing order and appearance;
  it has no terminals.
- **Line style**: color with alpha, width and dash pattern.
- **Fill style**: whether filling is enabled, color with alpha and pattern.
- **Shape paintings**: line and arrow (two end points; the arrow adds head length, width and
  style); rectangle and ellipse (bounds and fill); elliptic arc (bounds, start angle, span).
- **Text painting**: anchor point, content, color with alpha, size and rotation.
- **Image painting**: bounds, embedded picture content, opacity and aspect ratio choice.

## Success Criteria *(mandatory)*

### Measurable Outcomes

- **SC-001**: All nine Qucs-S paintings can be placed from the right panel.
- **SC-002**: A user can highlight a part of a circuit with a transparent colored area in under 30
  seconds, without hiding what is underneath.
- **SC-003**: 100% of painting properties, including transparency and pictures, are identical after
  saving and reopening.
- **SC-004**: Adding any number of paintings changes no simulation result.
- **SC-005**: With 200 paintings on the canvas, moving, panning and zooming still feel immediate,
  with no visible delay.
- **SC-006**: A user who knows Qucs-S can place and edit each painting without consulting the
  manual.

## Assumptions

- The group is placed in the existing right panel below **Controlled**, as marked in the supplied
  screenshot, rather than in a category drop-down as in Qucs-S.
- "Work as Qucs-S" covers placing, selecting, resizing, editing dialogs and defaults. Existing
  RigelSpice conventions apply to shortcuts, undo, grid, themes and file handling; in particular
  rotation and mirroring use the existing commands.
- The Qucs-S port symbol and identifier text paintings belong to its symbol editor, which
  RigelSpice does not have, and are out of scope.
- Reading or writing Qucs-S `.sch` files is out of scope.
- The image gallery with bundled pictures and a user library folder may be specified later.
- Pictures are always embedded in the circuit file, so it stays self-contained. A picture larger
  than 10 MB is refused.
- Paintings are decorative: dragging or pasting them never changes the electrical circuit.
- The existing **Text Block** (netlist text for ngspice) is unchanged and distinct from the new
  **Text** painting.
- Qucs-S pictures and icons are reused only when their license allows it; otherwise original ones
  are made.
