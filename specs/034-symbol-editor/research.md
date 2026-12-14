# Research: Symbol Editor

## R1. Source collection

The symbols to migrate were measured on 2026-12-14: 1228 files with at most 26 pins; 60 have no
pin and 36 pins have no name. Their pins all lie on grid points, other points often not even on a
tenth of the grid, and about a quarter of the arcs are parts of ellipses that are not circles.

## R2. Coordinates

**Decision**: integer symbol units, 100 per grid step, y down.
**Rationale**: conversion is exact; pins are multiples of 100; no floating point in files, so a
saved symbol is reproducible.
**Rejected**: painting units (10 per grid) would move about one point in ten; floating point gives
unstable files.

## R3. Reusing paintings

**Decision**: a separate `symbol` item type; reuse the arc math of `painting::geometry` (angles in
sixteenths of a degree, counter-clockwise).
**Rationale**: paintings carry color, alpha, line style and images that symbols must not have
(FR-020), and lack triangles, coils, zigzags, pins and text alignment.
**Rejected**: extending `painting::Shape` would push symbol-only variants into circuit files.

## R4. File format

**Decision**: JSON with a `format` and `version` header ([contract](contracts/symbol-file.md)).
**Rationale**: `serde` and `serde_json` are already used; fixed field order makes saving
deterministic (SC-005).
**Rejected**: SPICE-style annotation lines (a symbol is not a netlist); reading other symbol
formats in the program (excluded by the spec).

## R5. Symbols in circuit files

**Decision**: embed each distinct symbol once as an annotation line and refer to it from the
placement; write circuit format version 9 only for such files.
**Rationale**: the circuit opens without the `.rsym` file (FR-014), as model definitions already
do; earlier versions refuse instead of silently drawing a box.

## R6. Undo history

**Decision**: make `History` generic with `Schematic` as the default type.
**Rationale**: same behavior and 200-step limit for both views with one implementation.

## R7. Views

**Decision**: a tab strip at the top of the central area, styled as the bottom panel's tabs. In the
editor view the right panel shows symbol tools. Each view keeps its own canvas state.
**Rationale**: matches the request and the screenshot, and the existing interface (FR-019).
**Rejected**: a separate window (not what was asked).

## R8. Conversion

**Decision**: a one-time program kept outside the repository, beside its output.
**Rationale**: it is not part of RigelSpice, and the project reads only `.rsym` symbol files.

## R9. Loading a file

**Decision**: read symbol files on the interface thread, limited to 1 MiB.
**Rationale**: the largest converted symbol is a few kilobytes; a limit keeps the frame budget
without a background task.

### Outcome of the first conversion (2026-12-14)

- 1223 of 1228 files converted; 5 have two pins at one point. Every converted file has the pin
  names and order of its source.
- A centered pin name on an edge of the drawing would lie across it; it is turned inwards.
- 47 arcs fit no axis-aligned ellipse, because their ends are not at equal distances from the
  center; they became circles of the mean radius.
- A sample rendered with the program's drawing code showed coils, arcs, fills, text alignment and
  pin names as expected.
