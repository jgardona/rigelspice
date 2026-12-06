# Editing

[← Table of contents](README.md)

The canvas is a grid: components, wires and labels snap to it. Above the canvas, a hint explains
the tool you are using.

## Placing components

- Click an icon in the component panel, then click the canvas. The tool stays active, so you can
  place several. Press `Esc`, or click the icon again, to stop.
- Or drag an icon from the panel and drop it on the canvas.
- Or press the key of the part, such as `R` for a resistor or `Q` for a transistor; press it again
  for the next part of the family (see [shortcuts](shortcuts.md#placing-parts-with-one-key)).
- Before you click, `Ctrl+R` rotates the part and `Ctrl+M` mirrors it.

Each component gets the lowest free designator, such as `R1`, `R2`, `C1`.

## Wiring

- With the **Select** tool, drag from the open circle at a terminal to where the wire should end.
- Or choose **Wire** (key `W`), click the start, click each corner, and double-click or press
  `Esc` to finish.

![A wire being drawn from the source towards the resistor, with the hint of the wire tool above](images/editing-wire.png)

Wires run horizontally and vertically. These points connect:

- terminals, labels and wire ends that lie on a wire, including in its middle (a T-junction)
- two terminals at the same point
- node labels with the same name, wherever they are

A dot marks each point where three or more connections meet, such as a T-junction, four wire ends,
or two wires on one terminal. Two wires that merely cross are **not** connected and get no dot.

## Node labels

Choose **Node Label** (key `N`), click a wire or terminal, type the name and press `Enter`. A
name has no spaces, parentheses, `=` or commas. `0` and `gnd` are reserved: use a **Ground** for
them. Two different names on one node are an error, reported when you run the simulation.

To see the voltage of a node that has no label, you do not need to name it: wire a
[voltmeter](meters.md) to it.

## Selecting and changing

With the **Select** tool:

| To | Do this |
|----|---------|
| select one item | click it |
| add to the selection | `Shift` + click |
| select an area | drag over empty canvas; with `Shift`, add to the selection |
| select everything | `Ctrl+A` |
| move | drag a selected item |
| change a component | double-click it |
| edit a text block | double-click it |
| change a [painting](paintings.md) | double-click it |

![An amplifier with a rectangle selection: the selected components are drawn in another color](images/editing-selection.png)

`Ctrl+R` rotates the selected components and [paintings](paintings.md), and `Ctrl+M` mirrors
them. `Del` deletes the
selection. `Ctrl+X`, `Ctrl+C` and `Ctrl+V` cut, copy and paste inside RigelSpice; each paste lands
a little further down and right. `Ctrl+Z` undoes and `Ctrl+Y` or `Ctrl+Shift+Z` redoes.

## Moving around

| To | Do this |
|----|---------|
| zoom | scroll over the canvas |
| pan | drag with the middle button, or hold `Space` and drag |
| see the whole circuit | press `F`, or choose **Edit → Fit View** |

All text of the drawing, including values, node labels and text blocks, grows and shrinks with
the zoom. Zoom in to read the text of a large circuit.
