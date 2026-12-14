# Contract: Symbol Editor User Interface

## Tabs

**Schematics** | **Symbol Editor** at the top left of the central area, under the plot pane when it
is docked on top. The chosen tab is filled as other chosen items. `Ctrl+1` and `Ctrl+2` switch.
The program starts on **Schematics**. The window title shows the shown document, with `*` when it
has unsaved changes.

## Menus and shortcuts in the Symbol Editor

| Entry | Acts on |
|-------|---------|
| File → New, Open…, Save, Save As… | the symbol (`*.rsym`) |
| Edit → Undo, Redo, Cut, Copy, Paste, Delete, Select All, Rotate, Mirror; Fit View | the symbol |
| Simulation, Theme, Help, Exit | unchanged |

`W` (wire), `L` (label) and other circuit-only keys do nothing. Exit asks for each unsaved
document.

## Component panel

Replaced by **Symbol tools**, four 40-point buttons per row, each with icon, tooltip and
accessible name: Select, Pin, Line, Rectangle, Filled Rectangle, Ellipse, Filled Ellipse, Arc,
Triangle, Filled Triangle, Coil, Zigzag, Text. Below: **Symbol properties…** (name, description).

## Canvas

- Grid as the schematic's, with a mark at the origin and a dot at every pin's connection point.
- Pins snap to the grid; other points to a tenth of it.
- Hint above the canvas: `<tool> — <what to click>, Esc to stop`, as for paintings.
- Line, Rectangle, Ellipse, Coil, Zigzag: two clicks. Triangle: three. Arc: two corners, start,
  end. Text and Pin: one click opens its dialog.
- Selection, area selection, drag, handles, `R`, `Ctrl+M`, `Delete`, wheel zoom and panning behave
  as on the schematic. Arrow keys move the selection by one snap step.

## Dialogs

Shared dialog frame, **OK** and **Cancel**, `Enter` and `Esc`.

| Title | Controls |
|-------|----------|
| Pin | Name, Number (place in the pin order), Show name, Name side |
| Text | Text, Size, Alignment |
| Symbol Properties | Name, Description |
| Unsaved changes | Save, Discard, Cancel (as for circuits) |

Problems (pins at one point, unreadable file) are shown in a message that names them.

## Gallery and library device

- **From file…** beside **Close**; file filter `RigelSpice symbol (*.rsym)` only.
- A file with the right pin count closes the gallery; the device dialog shows the symbol's name in
  **Symbol** and the pin assignment table, preassigned by name or order.
- Another pin count: `<name> has <n> pins and the part has <m>.` in the gallery, which stays open.
- A device that already uses a file symbol keeps it when its dialog is confirmed unchanged.

## Both themes

Symbols are drawn with the component, selection and pin colors of the theme.
