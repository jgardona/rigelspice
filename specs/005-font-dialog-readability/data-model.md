# Data Model: Readable Fonts and Dialogs

The feature stores no new data. Saved settings and circuit files are unchanged. The types below
describe fixed presentation rules.

## Font asset

| Field | Value |
|-------|-------|
| Name | `NotoSans-Regular` |
| Bytes | embedded from `assets/fonts/noto-sans/NotoSans-Regular.ttf` |
| Family position | first in the proportional family; all default fonts follow, then Hack |
| License text | `assets/fonts/noto-sans/OFL.txt` |

Rules: the monospace family is not changed (FR-005). The file is not modified (license condition).

## Text scale

| Text style | Before | Not KDE | KDE | Used for |
|------------|--------|---------|-----|----------|
| Small | 9 | 13 | smallest readable font | secondary notes |
| Body | 13 | 15 | general font | labels, tooltips, plot axes and legend |
| Button | 13 | 15 | general font | buttons and menus |
| Monospace | 13 | 15 | fixed-width font | netlist, output, expressions, readouts |
| Heading | 18 | 20 | 4/3 of body | dialog and panel titles |

Rules: a `TextScale` holds the small, body and fixed-width sizes; "every size is limited to between
8 and 32 interface points" (FR-019), and the title size is derived. Both color themes share the
scale. Schematic text is sized from the canvas zoom and is not part of the scale (FR-009).

## Desktop font sizes

| Field | KDE key in `[General]` of `kdeglobals` | KDE default |
|-------|----------------------------------------|-------------|
| general | `font` | 10 pt |
| fixed | `fixed` | 10 pt |
| smallest | `smallestReadableFont` | 8 pt |

Held in interface points. Read once at start; never written.

## Dialog size

A closed set, matched exhaustively:

| Variant | Meaning | Dialogs |
|---------|---------|---------|
| `Short { width }` | fits the content, up to this content width; height follows content | error, import report, load warnings, pre-simulation warnings, unsaved changes, simulation settings, component parameters, math signals |
| `Reading` | 70% of the window in both directions, width never below 420 | netlist view, simulator output |

The node label prompt is not blocking and is not a variant: it has a least width of 280 and shares
the frame style and buttons.

Rules:

- The window limits every size: the dialog never extends past it (FR-016).
- Sizes are recomputed every frame, so resizing the window applies at once.

## Dialog parts

```text
Dialog
├── title      always visible
├── body       scrolls when it does not fit
└── actions    always visible
```

Each dialog keeps its present state types (`Dialog`, `ParamDialog`, `MathDialog`, label prompt)
and outcomes; only their drawing changes (FR-018).
