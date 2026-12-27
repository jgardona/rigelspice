# Shortcuts

[← Table of contents](README.md)

The menus show their shortcuts beside each entry.

![The open File menu with the shortcut of each entry](images/file-menu.png)

## Everywhere

These also work while you are typing, except while a dialog is open.

| Keys | Action |
|------|--------|
| `Ctrl+N` | new circuit |
| `Ctrl+O` | open |
| `Ctrl+S` | save |
| `Ctrl+Shift+S` | save as |
| `Ctrl+Q` | exit |
| `F5` | run the simulation |
| `Shift+F5` | stop the simulation |
| `Ctrl+L` | show the netlist |
| `F6` | show or hide the plot pane |
| `F1` | open this manual |
| `Ctrl+1` | show the **Schematics** tab |
| `Ctrl+2` | show the **Symbol Editor** tab |

## Schematic

These are ignored while you type in a field or text block, and while the signal list is open.

| Keys | Action |
|------|--------|
| `Esc` | **Select** tool; finishes a wire |
| `W` | **Wire** tool |
| `N` | **Node Label** tool |
| `Ctrl+R` | rotate |
| `Ctrl+M` | mirror |
| `F` | fit the view to the circuit |
| `Del` | delete the selection |
| `Ctrl+A` | select all |
| `Ctrl+C` | copy |
| `Ctrl+X` | cut |
| `Ctrl+V` | paste |
| `Ctrl+Z` | undo |
| `Ctrl+Y` or `Ctrl+Shift+Z` | redo |

## Symbol Editor

In the [Symbol Editor](symbol-editor.md) the schematic shortcuts for undo, clipboard, rotate,
mirror, delete, select all and fit view act on the symbol, and the keys that place parts and draw
wires do nothing.

| Keys | Action |
|------|--------|
| `Esc` | **Select** tool; again, clears the selection |
| `R` or `Ctrl+R` | rotate |
| arrow keys | move the selection by one step |

## Placing parts with one key

These keys attach a part to the pointer, as clicking its icon does: click to place it, as many
times as you like, and press `Esc` to stop. Press the same key again to attach the next part of
its family; after the last, the first returns. The keys are ignored while you type, while a dialog
is open, and with `Ctrl`, `Alt` or `Shift` held.

| Key | Part, and the parts that further presses attach |
|-----|-------------------------------------------------|
| `R` | resistor |
| `C` | capacitor, then polarized capacitor |
| `L` | inductor |
| `G` | ground, then chassis ground, digital ground |
| `D` | diode, then Zener, Schottky, LED |
| `Q` | NPN transistor, then PNP |
| `M` | N-channel MOSFET, then P-channel |
| `J` | N-channel JFET, then P-channel |
| `T` | ideal transformer, then symmetric transformer, mutual inductors, three mutual inductors |
| `B` | behavioral voltage source, then behavioral current source |
| `E` | voltage-controlled voltage source, then voltage-controlled current source, current-controlled current source, current-controlled voltage source |
| `S` | voltage-controlled switch, then current-controlled switch |
| `O` | op-amp |
| `P` | voltmeter, then ammeter |
| `X` | SPICE library device, then SPICE netlist file, SPICE generic device, XSPICE generic device |
| `V` | DC voltage source, then AC, pulse, PWL |
| `I` | DC current source, then AC, pulse, PWL |

`R`, `L` and `M` used to rotate, label and mirror in versions before 0.6: those actions now have
`Ctrl+R`, `N` and `Ctrl+M`.

## Schematic, with the mouse

| Action | Effect |
|--------|--------|
| click | select, or place with an active tool |
| `Shift` + click | add to the selection |
| drag from a terminal | draw a wire |
| drag an item | move it |
| drag a handle of a selected painting | resize it |
| drag empty canvas | select an area |
| double-click a component, text block or painting | edit it |
| double-click with the wire tool | finish the wire |
| scroll | zoom |
| middle-button drag, or `Space` + drag | pan |

## Plot pane

| Action | Effect |
|--------|--------|
| `1`, `2` over a plot | place X cursor 1 or 2 |
| `Shift+1`, `Shift+2` over a plot | place Y cursor 1 or 2 |
| drag a cursor | move it |
| drag the plot, or scroll over it | pan |
| `Ctrl` + scroll over the plot | zoom |
| drag with the secondary button | zoom into a box |
| scroll over an axis | zoom that axis |
| drag a Y axis | zoom that axis |
| double-click | fit the data again |
