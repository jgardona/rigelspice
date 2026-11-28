# Contract: User Interface

## Main window layout

```text
┌──────────────────────────────────────────────────────────────┐
│ File  Edit  Simulation                          (menu bar)   │
├──────────────────────────────────────────────┬───────────────┤
│ Plot pane (dockable: Top* / Bottom / Left / Right)│           │
├──────────────────────────────────────────────┤  Component    │
│                                              │  bar          │
│ Schematic canvas (central)                   │  (right)      │
│                                              │               │
├──────────────────────────────────────────────┴───────────────┤
│ Status bar: run state · cursor grid position · warnings      │
└──────────────────────────────────────────────────────────────┘
```

`*` marks the default dock side. The component bar always stays on the right, and the plot docks
relative to the canvas.

## Menus and shortcuts (FR-003 to FR-005)

| Menu | Item | Shortcut |
|------|------|----------|
| File | New | Ctrl+N |
| File | Open… | Ctrl+O |
| File | Save | Ctrl+S |
| File | Save As… | Ctrl+Shift+S |
| File | Exit | Ctrl+Q |
| Edit | Undo / Redo | Ctrl+Z / Ctrl+Y (also Ctrl+Shift+Z) |
| Edit | Cut / Copy / Paste | Ctrl+X / Ctrl+C / Ctrl+V |
| Edit | Delete | Delete |
| Edit | Select All | Ctrl+A |
| Edit | Rotate / Mirror | R / M (Ctrl+R / Ctrl+M while placing) |
| Simulation | Run / Stop | F5 / Shift+F5 |
| Simulation | Show Netlist | Ctrl+L |
| Simulation | Show Output Log | — |
| Simulation | Plot Pane ▸ Show/Hide, Dock Top/Bottom/Left/Right | — |
| Simulation | Settings… | — |

Edit shortcuts that conflict with text editing (Ctrl+C/V/X/A/Z) apply to the text block while it has
keyboard focus, and to the schematic otherwise.

## Canvas interactions

- **Place**: drag an item from the component bar, or click it and then click on the canvas.
  Esc cancels. While a component is held, R rotates it and M mirrors it.
- **Wire mode**: W, or start dragging from a terminal. Each click adds a corner and the path is
  orthogonal. Double-click or Esc ends the wire. Clicking on an existing wire's interior creates a
  T-junction.
- **Label**: L places a node label (a name prompt opens).
- **Select**: click selects one item, a rubber-band drag selects several, and Shift adds to the
  selection. Dragging moves the selection, and wires stay attached by stretching their end
  segments.
- **Pan and zoom**: middle-drag or Space+drag pans; the scroll wheel zooms around the pointer. The
  `F` key fits the view.
- **Open parameters**: double-click a component (FR-012). Double-clicking a text block focuses it
  for editing.

## Parameter popup (FR-012 to FR-015)

A modal window titled `<Designator> — <Kind>`. It contains:
- the designator field
- a grid of parameter rows, each with a label, a value field and a description tooltip
- for switches, an initial-state combo box
- for the current switch, a control-source combo box listing V designators plus free text
- **OK**, which validates and applies, and **Cancel**, which discards

Invalid fields are outlined in red with the message shown underneath, and OK stays disabled until
they are fixed.

## Dialogs

- **Unsaved changes**: Save / Discard / Cancel. It is shown by New, Open, Exit and window close
  (FR-032).
- **Error**: shows the file path and the reason (FR-033).
- **Import report**: shows the counts and notes (FR-031a).
- **Pre-run warnings**: a list of `CheckWarning`s with *Run anyway* / *Cancel* (FR-030).
- **Netlist generation error**: for example, two different node labels on one net. The error
  names the labels and the grid position, offers only *OK*, and the run does not start.
- **Output log**: a scrollable, read-only list of ngspice stdout and stderr lines. stderr and
  `Error` lines are highlighted. It opens automatically on failure (FR-029).
- **Netlist view**: read-only and monospaced, with a copy button.
- **Simulation settings** (Simulation → Settings…): an ngspice path field with *Browse…* (an
  executable picker with no `.cir` filter) and *Use PATH* (clears the field). It shows the resolved
  path, or "not found", next to the field. OK saves to `Settings`, and the change applies to the
  next run (FR-041).

## Plot pane (FR-034 to FR-040)

- **Header**: a plot selector (when the raw file has several plots), a signal checklist with color
  swatches, an AC mode selector (dB / Phase / Both), and buttons to *Reset view* and
  *Clear cursors*.
- **Body**: lines with a legend in the signal color (LTspice style), labeled axes with units, and a
  log frequency axis for AC.
- **Cursors**: keys 1 and 2 (or toolbar buttons) place X cursors at the pointer; Shift+1 and
  Shift+2 place Y cursors. Cursors are dragged with the mouse.
- **Readout box**: X1, X2, ΔX and 1/ΔX; each signal's value at X1 and X2; Y1, Y2 and ΔY. Values use
  engineering notation and units, and show `no data` outside the data range.
- **Operating point**: an `.op` result is shown as a table of names and values with units, with
  cursors disabled (FR-036).
- **Empty state**: "Run a simulation to see results."

The window title is `RigelSpice — <name>[*]`, where `*` means there are unsaved changes (FR-006).
