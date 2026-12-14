# Symbol Editor

[← Table of contents](README.md)

A symbol is the drawing that a part is shown with. In the **Symbol Editor** you draw a symbol,
name its pins and save it in a `.rsym` file, which you can then give to a
[SPICE library device](file-components.md#a-symbol-from-a-file). A symbol holds no simulation
model: it changes how a part looks, never the netlist.

![The Symbol Editor with a regulator symbol: the tabs above the canvas, pins named in, gnd and out, and the Symbol tools panel on the right](images/symbol-editor.png)

## The two tabs

**Schematics** and **Symbol Editor** stand above the canvas; `Ctrl+1` and `Ctrl+2` switch between
them. RigelSpice starts on **Schematics**. Each tab keeps its drawing, zoom, selection and undo
history, and a running simulation continues whichever tab is shown.

In the **Symbol Editor**, the **File** and **Edit** menus and their shortcuts act on the symbol.
The **Simulation** menu still runs your circuit. The window title shows the name of the symbol
file, with `*` while there are unsaved changes.

## Drawing

The **Symbol tools** panel takes the place of the component panel. Choose a tool and click on the
canvas; a hint above the canvas says what to click next. The tool stays until you press `Esc`.

| Tool | Clicks |
|------|--------|
| **Pin** | where it connects, then fill in the **Pin** dialog |
| **Line** | the start, then the end |
| **Rectangle**, **Filled Rectangle** | one corner, then the opposite one |
| **Ellipse**, **Filled Ellipse** | one corner of the box around it, then the opposite one |
| **Arc** | two corners of the ellipse, then where the arc starts and ends |
| **Triangle**, **Filled Triangle** | the three corners |
| **Coil**, **Zigzag** | two corners of its box; it runs along the longer side |
| **Text** | where it goes, then fill in the **Text** dialog |

The mark with a circle and a cross is the **origin** of the symbol: it lands on the point where
the part stands in a circuit. Pins snap to the grid, so that wires can reach them; everything else
snaps to a tenth of a grid step.

## Pins

Each pin has a dot where it connects. Double-click a pin with the **Select** tool to change it.

![The Pin dialog with the name, the number, the Show name box and the side of the name](images/symbol-pin-dialog.png)

| Field | Meaning |
|-------|---------|
| **Name** | shown beside the pin; a part pin of the same name is assigned to it |
| **Number** | the place of the pin in the pin order |
| **Show name** | whether the name is drawn |
| **Name side** | on which side of the pin the name stands |

A symbol may hold up to 64 pins. It cannot be saved while two pins are at one point; the message
names them.

## Changing a drawing

With the **Select** tool:

- click an item, or drag an area around several; `Shift` adds to the selection
- drag the selection, or move it with the arrow keys
- drag a square handle to reshape a single selected item
- double-click a text to change its words, size or alignment
- rotate with `R` or `Ctrl+R`, mirror with `Ctrl+M`, delete with `Del`
- cut, copy, paste, undo and redo as in the schematic

Scroll to zoom, drag with the middle button or `Space` to pan, and press `F` to see the whole
symbol.

## Files

**Symbol properties…**, under the tools, holds the **Name** and **Description** of the symbol. A
new symbol that you did not name takes the name of its file.

**File → New**, **Open…**, **Save** and **Save As…** work with `.rsym` files. RigelSpice asks
before unsaved changes would be lost, also when you leave the program.
