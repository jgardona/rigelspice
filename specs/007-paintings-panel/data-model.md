# Data Model: Paintings

All types are in `rigelspice-core`. Lengths and coordinates are in drawing units, 10 per grid step
([research R2](research.md#r2-coordinates)).

## Basic values

| Type | Content | Rule |
|------|---------|------|
| `PaintingId` | session-stable identifier | from `Schematic::allocate_id` |
| `PaintPoint` | `x`, `y` (`i32`) | within ±10 000 000 |
| `Alpha` | percent | 0–100; default 100 |
| `InkColor` | `Theme` or `Rgb(u8, u8, u8)` | |
| `Ink` | `color`, `alpha` | |
| `LineWidth` | units | 0–100; 0 is the thinnest; default 0 |
| `LineStyle` | solid, dash, dot, dash dot, dash dot dot | default solid |
| `Stroke` | `ink`, `width`, `style` | default theme color, 100% |
| `FillPattern` | none, solid, dense 1–7, horizontal, vertical, crossed, backward, forward, diagonal crossed | default solid |
| `Fill` | `enabled`, `ink`, `pattern` | default light gray, 100%, solid |
| `HeadStyle` | two lines, filled | default two lines |
| `HeadSize` | units | 0–100; defaults: length 20, width 8 |
| `TextSize` | points | 1–50; default 12 |
| `Angle` | degrees counterclockwise | 0–359; default 0 |
| `ArcAngle` | sixteenths of a degree, counterclockwise from the positive x axis | start: 0 to < 5760; span: signed, ±5760 at most, never 0 |

Bounded types are newtypes whose constructors return an error outside the range. `Head width` is
the distance from the shaft to each wing tip, as in Qucs-S; `head length` is measured along the
shaft.

## Painting

```text
Painting { id: PaintingId, shape: Shape }
```

`Schematic::paintings: Vec<Painting>`, drawn from first to last, above all circuit items.

| `Shape` variant | Fields | Handles |
|-----------------|--------|---------|
| `Line` | `a`, `b`, `stroke` | the two ends |
| `Arrow` | `a` (tail), `b` (tip), `stroke`, `head_length`, `head_width`, `head_style` | the two ends |
| `Rectangle` | `area`, `stroke`, `fill` | four corners |
| `Ellipse` | `area`, `stroke`, `fill` | four corners |
| `Arc` | `area`, `stroke`, `start`, `span` | four corners |
| `Text` | `at` (top-left before rotation), `text`, `ink`, `size`, `angle` | none |
| `Image` | `area`, `picture`, `opacity`, `keep_aspect`, `orientation` | four corners |

| Type | Fields | Rule |
|------|--------|------|
| `Area` | `min`, `max` | built from any two opposite corners; always normalized |
| `Picture` | `data: Arc<[u8]>` | 1 byte to 10 MiB; the format is recognized from the content |

## Validation

- Line and arrow: `a != b`.
- Rectangle and ellipse: `min != max`. Arc and image: width and height above 0.
- Image width and height: 1–10 000.
- Text: not empty.

## Operations

| Operation | Line, arrow | Rectangle, ellipse | Arc | Text | Image |
|-----------|-------------|--------------------|-----|------|-------|
| translate | both ends | area | area | anchor | area |
| rotate (clockwise) | ends, in the turned box | area | area; start − 90° | angle + 270° | area, orientation |
| mirror (horizontal) | swap x of the ends | unchanged | start′ = 180° − start − span | unchanged | orientation |
| resize | moves one end | moves one corner | moves one corner | none | moves one corner, keeping the ratio when set |
| bounds | ends and wing tips | area | area | measured, rotated | area |

A resize that would break a validation rule leaves the shape as it was. Dragging a corner past the
opposite one yields the area spanned by both.

## Placement draft

```text
Draft { tool: PaintingTool, stage }
```

`PaintingTool`: line, arrow, text, ellipse, filled ellipse, rectangle, filled rectangle, elliptic
arc, image (the panel order).

| Tool | Clicks and states | Result |
|------|-------------------|--------|
| line, arrow, rectangle, ellipse | idle → first point → finished | the shape |
| arc | idle → corner → area → start angle → finished | the arc |
| text, image | idle → finished | a request to open the dialog at the point |

A click that would make an invalid shape is ignored and the stage stays. After finishing, the draft
returns to idle (FR-006). Leaving the tool drops the draft.

## Schematic changes

| Item | Change |
|------|--------|
| `Selection` | `paintings: BTreeSet<PaintingId>` |
| `ClipboardContent` | `paintings: Vec<Painting>`; pasting keeps their order and puts them on top |
| `content_eq` | compares shapes in order, ignoring identifiers |
| `select_all`, `delete_items`, `move_items`, `rotate_items`, `mirror_items`, `copy_items`, `paste` | include paintings |
