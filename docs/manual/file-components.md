# File components

[← Table of contents](README.md)

The group **File components** of the panel holds four components whose behavior comes from a file
or from what you type.

| Component | Designator | Use it for |
|-----------|------------|------------|
| **SPICE Library Device** | X | a part of a model file, such as a manufacturer's model |
| **SPICE Netlist File** | X | a whole netlist file as one block |
| **SPICE Generic Device** | GD | an element that has no symbol of its own |
| **XSPICE Generic Device** | A | an XSPICE code model |

![A library device with the pins in, gnd and out, a generic device and an XSPICE device on the canvas](images/file-symbols.png)

## Using a manufacturer's model

Semiconductor makers usually publish a part as a text file that holds a `.subckt` block.

1. Save the file, preferably in the folder of your circuit or below it.
2. Place a **SPICE Library Device** and double-click it.
3. Press **Browse…** and choose the file. A file with `.lib` sections, such as process corners,
   also asks for a **Section**.
4. Choose the part. **Search parts** narrows a long list. Its pins appear in the order of the file.
5. Fill in parameters if you want other values than the file's defaults, shown in gray.
6. Press **OK**, wire the pins and run.

![The popup of a library device: the model file, the part list with demo_regulator chosen, its pins and its parameter](images/library-device.png)

The example uses [a demonstration file](examples/regulator-models.lib).

**Show model** shows exactly the lines that are copied. A file that holds only `.model` lines needs
no library device: include it in a [text block](text-blocks.md) and set a diode or transistor to
**External**.

**Browse…** opens in the `models` folder of RigelSpice, which holds thousands of checked parts of the
KiCad SPICE Library; see [KiCad models](kicad-models.md). Once a file is chosen, it opens in that
file's folder.

### The circuit keeps its own copy

A saved circuit holds the definitions it uses, including those the file takes from further files.
It opens and simulates without the model file, also with `ngspice -b` alone. When you open the
popup, it says whether the file still gives the same definition, differs, or is missing. Choose
the part again to take the new definition.

Because the copy is part of the circuit file, **sharing the circuit also shares the maker's model
text**. Check the maker's terms first.

### Choosing a symbol

A part is drawn as a box with named pins. **Gallery…** offers symbols that have as many terminals
as the part has pins: diodes, transistors, thyristors, tubes, optocouplers, op-amps and logic
gates, ported from Qucs-S. After choosing one, say which pin belongs to each **Terminal**; the
numbers on the small drawing show which terminal is which. Each pin must be used exactly once. The
symbol changes the drawing only, never the netlist.

![The symbol gallery for a part with three pins, with the buttons Close and From file](images/symbol-gallery.png)

### A symbol from a file

**From file…**, beside **Close**, takes a `.rsym` file drawn in the
[Symbol Editor](symbol-editor.md). The file must have as many pins as the part; otherwise the
gallery says both numbers and stays open. Pins are assigned by name when every pin of the symbol
has the name of a part pin, and otherwise in order. Change the assignment if it is not right, then
press **OK**.

![The library device popup with a symbol from a file, its preview and the assignment of the part pins to its terminals](images/symbol-from-file.png)

![The library device drawn on the canvas with the symbol from the file](images/symbol-applied.png)

The circuit keeps its own copy of the symbol, so it looks the same without the file. After you
change the file, choose it again to take the new drawing.

## Netlist files

A **SPICE Netlist File** wraps a netlist without a `.subckt` line into one block. Choose the file,
then tick the nodes that become terminals, in the order you want them numbered. Node `0` of the
file is the ground of your circuit.

## Generic devices

A **SPICE Generic Device** writes one netlist line: the **Element letter**, the designator, the
nodes of its 1 to 64 pins, then **Model** and **Parameters** as you typed them. Define any model it
names in a text block.

An **XSPICE Generic Device** takes a **Port list**, such as `v,vd,[d,d]`, and a **Model name**.
The port types are `v`, `i`, `g`, `h` and `d`; `vd`, `id`, `gd` and `hd` are differential and have
two terminals; square brackets group an array port. Define the `.model` in a text block.

## What is left out, and what is refused

Model files come from others, and ngspice runs the commands a file holds. RigelSpice therefore
copies definitions only:

- `.control` sections, analyses, `.options`, `.global` and other lines are left out; the popup
  lists them.
- A part that needs to run a program, load code or read further data files (the XSPICE models
  `d_process`, `d_cosim`, `d_source`, `d_state`, `filesource`, `table2d` and `table3d`) is refused.

This protects against model files, not against text blocks: a `.control` section in a text block
runs as before, also in a circuit you got from someone else.

## Limits

- Encrypted models cannot be used.
- A model written for another simulator may need a
  [compatibility mode](simulation.md#compatibility-modes). A compatibility mode is not saved in the
  circuit, so with `ngspice -b` alone such a model may need one of the **netlist** modes set in
  your `.spiceinit`.
- A model file and what it includes may be 16 MiB together, ten includes deep.
- Circuits with file components need RigelSpice 0.5.5 or later, and circuits with a symbol from a
  file need 0.6.10 or later.
