# Data Model: Plot Pane Signal Selector

Decisions are explained in [research.md](research.md). Nothing is saved to files.

## Core: `signal/selection.rs`

### `ColorSlot`

An index into a trace palette.

- Value: `0..ColorSlot::COUNT`, with `COUNT = 10`. No other value can be built.

### `Selection`

The displayed signals, in the order in which they were displayed.

| Field | Type | Meaning |
|-------|------|---------|
| entries | list of (name, `ColorSlot`) | one per displayed signal |

**Invariants**

1. No two entries have names that are equal ignoring ASCII case.
2. While there are at most 10 entries that were only added, no two share a slot. In general a new
   entry takes the slot with the fewest users, the lowest among equals (FR-013).
3. An entry's slot never changes while the entry exists (FR-018).

**Operations**

| Operation | Effect |
|-----------|--------|
| `contains(name)`, `slot(name)` | queries, ignoring case |
| `names()`, `len()`, `is_empty()` | queries in display order |
| `show(name)` | adds with a new slot; nothing if present |
| `show_all(names)` | `show` for each, in the given order |
| `hide(name)` | removes and frees the slot |
| `only(name)` | hides every other entry, then `show(name)`: a displayed signal keeps its slot, a hidden one gets slot 0 |
| `clear()` | removes every entry |
| `retain(predicate)` | removes the entries whose names fail it |
| `rename(old, new)` | changes the name, keeps the slot |

**State of one signal**: hidden → displayed (slot assigned) → hidden (slot freed). A new simulation
keeps displayed signals that still exist (`retain`), then shows the first voltage when none remains.

## Core: `signal/listing.rs`

### `SignalGroup`

`Voltages`, `Currents`, `Other`, `Math`, in this order. A result signal's group follows its
quantity; time, frequency and unknown quantities are `Other`.

### `SignalEntry`

| Field | Meaning |
|-------|---------|
| name | signal name |
| group | `SignalGroup` |
| available | false for a math signal whose sources are missing |

### Functions

- `natural_cmp(a, b)`: order of names (research R7).
- `matches(name, filter)`: substring test ignoring ASCII case; an empty filter matches all.
- `arrange(entries, filter)`: the matching entries, grouped; result groups sorted with
  `natural_cmp`, `Math` kept in definition order (FR-010).

## App: plot pane state (`PlotView`)

| Field | Change |
|-------|--------|
| `selected: Vec<String>` | becomes `selected: Selection` |
| `filter: String` | new; emptied each time the list opens (FR-007) |
| `signal_list_open: bool` | new; true only in frames that show the list; read by the application (research R3) |
| `list_needs_focus: bool` | new, private; set on opening until the filter has taken the focus |

`CanvasState` gains `keyboard_taken: bool`, which the application sets from `signal_list_open` so
that canvas keys are ignored while the list is open.

`signal_list_open` is cleared by the application each frame before the plot pane is drawn, so it is
false when the pane is hidden or shows an operating point.

## App: traces

`Trace::signal: usize` (the palette position) becomes `Trace::color: ColorSlot`, taken from the
selection when the trace is built. The color value is chosen from the theme when drawing, so a theme
change rebuilds nothing. The trace cache key already includes the selection.

## Counts shown on the button

- **available**: result signals of the shown plot plus all math signals.
- **displayed**: those among them that the selection contains, available or not.
