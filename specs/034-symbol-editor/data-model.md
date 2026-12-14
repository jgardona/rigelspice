# Data Model: Symbol Editor

Coordinates are integers, 100 per grid step, x right, y down, relative to the symbol origin.

## Symbol

| Field | Type | Rules |
|-------|------|-------|
| name | text | 1–100 characters, one line |
| description | text | 0–500 characters |
| items | list of Item | at most 5000 |
| pins | ordered list of Pin | at most 64; the order is the pin order |

Every coordinate is within ±100 000.

## Pin

| Field | Type | Rules |
|-------|------|-------|
| name | text | 0–64 characters; duplicates and empty allowed |
| at | point | multiples of 100; no two pins at one point |
| label | point | where the name is drawn, relative to `at` |
| align | Align | side of the label point the name is on |
| show | yes/no | whether the name is drawn |

## Item

| Variant | Fields | Rules |
|---------|--------|-------|
| Line | a, b | a ≠ b |
| Rect | a, b, filled | non-zero width and height |
| Ellipse | a, b, filled | non-zero width and height |
| Arc | a, b, start, span | box of the whole ellipse; angles in sixteenths of a degree, counter-clockwise; span ≠ 0 |
| Triangle | p, q, r, filled | not on one line |
| Coil | a, b | box with non-zero sides |
| Zigzag | a, b | box with non-zero sides |
| Text | at, text, size, align | 1–200 characters; size 25–400 percent of the pin name size |

`Align` is one of center, left, right, top, bottom.

## Applied symbol (in a circuit)

`LibraryDevice.symbol` becomes one of:

- **Box** (as today)
- **Gallery** symbol (as today)
- **File**: a shared copy of a `Symbol`

With a Gallery or File symbol, `assignment[i]` is the part pin drawn at symbol pin `i`, a
permutation of the part's pins. A File symbol requires its pin count to equal the part's; a part
with another pin count returns the device to Box. Terminal offsets are `pin.at / 100`.

**Default assignment** (FR-013): if the symbol pin names, ignoring case, are distinct and are
exactly the part's pin names, match by name; otherwise by position.

## Editor document

| Field | Meaning |
|-------|---------|
| symbol | the Symbol being edited |
| path | its `.rsym` file, if any |
| saved | the content last saved, to mark changes |
| history | up to 200 earlier symbols |
| selection | chosen items and pins |
| view | zoom and position |

States: **new** (no path, unchanged) → **changed** → **saved**. New, Open and quitting from
**changed** ask first. Saving is refused while two pins share a point or a pin is off the grid,
naming the pins.
