# Research: Labels That Do Not Overlap

## R1. How places are chosen

- **Decision**: each label has a fixed, ordered list of candidate places around its owner. The first
  free one wins. First every label whose default place is free takes it; then the others choose, in
  an order given by position, then kind, then text.
- **Rationale**: predictable (FR-005), keeps untouched drawings identical (FR-003), cheap, and a
  label that was fine is never pushed by one that had to move (FR-006).
- **Alternatives**: force-directed or annealing placement (moves many labels after a small edit, not
  predictable); order by item id (depends on edit history).
- **Limit**: among labels that are all displaced, one edit can still change the choice of a neighbor.
  This is accepted: they are affected by the edit.

## R2. Where the code lives

- **Decision**: a solver in `rigelspice-core` (`schematic/label_layout.rs`) that knows only boxes;
  the application supplies text sizes and symbol boxes.
- **Rationale**: Principles IV and VI; testable without a window.
- **Alternative**: all in `symbols/mod.rs`, which is already over 700 lines and needs egui to test.

## R3. Text size independent of zoom

- **Decision**: measure each string once at a fixed reference font size and convert to grid units,
  with a small margin for glyph rounding; cache by text and font.
- **Rationale**: the same places at every zoom (FR-005). The cache is emptied when the fonts change.
- **Alternative**: the drawn rectangle of the last frame (differs with zoom, lags one frame).

## R4. Obstacles

- **Decision**: wire segments, junction dots, component symbol boxes, meter value areas, node label
  dots, text blocks, hand-placed labels and labels already placed. Paintings are not obstacles.
  A meter contributes its body and its value area separately, so that its name can stand beside it.
- **Rationale**: FR-001 and the spec's assumptions. Most boxes are slightly larger than the ink. Ground
  and flat two-terminal parts use what they draw, and a label inks one box per line: whole boxes
  moved values that nothing touched, seen in the manual screenshots.

## R5. Keeping a label with its owner (FR-002)

- **Decision**: a candidate other than the default is free only if it is not nearer to another
  symbol than to its owner. A node label whose box ends up more than one grid unit from its dot gets
  a thin line to the dot.

## R6. When to recompute

- **Decision**: keep a copy of the parts of the schematic that bear on the places (all but the
  title and the paintings) and work the places out again only when the schematic differs from it.
- **Rationale**: the canvas edits the schematic in place during drags, so comparing content covers
  every edit, undo and paste (FR-004) without a change flag that could be forgotten, and a frame
  without a change costs one comparison. Rebuilding the solver input on every frame was tried and
  made the probe frame time test fail.
- **Performance**: the solver puts obstacles in a uniform bucket grid, so each candidate is tested
  against its neighbors only.

## R7. Storing a hand-chosen place

- **Decision**: an `Option<LabelOffset>` on `Component` and `NodeLabel`, in tenths of a grid unit.
  For a component it is stored before orientation, so it turns with the part.
- **Rationale**: copy, paste, delete and undo carry it without extra code.
- **Alternative**: a map in `Schematic` keyed by item id (every edit operation must maintain it).

## R8. File format version

- **Decision**: `"lb":[x,y]` in the existing annotations; version 10 only for files that hold at
  least one hand-chosen place.
- **Rationale**: earlier versions would drop the places on the next save; the format already refuses
  that for paintings and symbols. Other files stay readable by earlier versions.
- **Alternative**: ignore the key silently, which lets earlier versions open the file but lose work.

## R9. Dragging a node label

- **Decision**: dragging its dot moves the anchor, as today (it can change connections); dragging
  its text moves only the text.
- **Rationale**: FR-010 and story 2 require a move that changes no connection, while re-anchoring a
  label must stay possible. This changes the drag behavior noted in feature 035.

## R10. Undoing a move

- **Decision**: a text drag records one undo step, as item moves do; there is no separate command to
  return a label to automatic placement.
- **Rationale**: the maintainer asked only for undo and redo. Undoing the first drag of a label
  makes it automatic again.
- **Alternative**: an Edit → Reset Label Position command, rejected by the maintainer.
