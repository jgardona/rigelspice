# Data Model

## Stored

| Type | Field | Meaning |
|------|-------|---------|
| `LabelOffset` | `x: i32, y: i32` | Center of the text block from the owner, in tenths of a grid unit |
| `Component` | `label_offset: Option<LabelOffset>` | `None`: automatic. Before orientation, so it turns with the part. Always `None` for ground |
| `NodeLabel` | `text_offset: Option<LabelOffset>` | `None`: automatic. From the anchor |

- Each value is limited to ±200 grid units; a file value outside is ignored with a load warning.
- `Schematic::content_eq` compares the offsets.
- Editing text, moving or turning the owner, copy and paste keep the offset.

States: automatic → (drag) hand-placed; undo and redo move between them.

## Computed, never stored (`schematic::label_layout`)

| Type | Fields | Meaning |
|------|--------|---------|
| `Area` | `min`, `max` | Upright box in grid units |
| `LabelOwner` | `Component(ComponentId)` or `Node(LabelId)` | Whose text it is |
| `LabelRequest` | `owner`, `candidates: Vec<Area>`, `parts: Vec<Area>`, `fixed: bool`, `symbol: Option<Area>`, `order_key` | Places in order of preference; `fixed` for hand-placed, with one candidate; `parts` is what each line inks; `symbol` is absent for a node label |
| `Obstacles` | wire segments, dots, symbol boxes, other boxes | What labels may not cover |
| `Placement` | `owner`, `area` | Result, one per request; none is dropped (FR-007) |

An item without text (ground) makes no request.
