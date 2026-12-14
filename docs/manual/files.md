# Files

[← Table of contents](README.md)

| Menu | Shortcut | Action |
|------|----------|--------|
| **File → New** | `Ctrl+N` | start an empty circuit |
| **File → Open…** | `Ctrl+O` | open a circuit or netlist (`.cir`, `.net`, `.sp`, `.spice`) |
| **File → Save** | `Ctrl+S` | save; asks for a name the first time |
| **File → Save As…** | `Ctrl+Shift+S` | save under a new name |
| **File → Exit** | `Ctrl+Q` | leave RigelSpice |

If the circuit has unsaved changes, **New**, **Open…** and **Exit** ask whether to **Save**,
**Discard** or **Cancel**. A name without an extension gets `.cir`.

[File components](file-components.md) copy the definitions they use into the circuit file.

## What a saved file is

A saved file is an ordinary ngspice netlist. The drawing is kept in comment lines that start with
`*@rigel`, which ngspice ignores, so every file also runs directly:

```sh
ngspice -b circuit.cir
```

[Paintings](paintings.md), with their pictures, are stored in such lines too.

You may edit values in the element lines with a text editor: RigelSpice reads them from there.
Connections come from the drawing, so node names in element lines are written again on the next
save.

A part chosen from the [model library](model-library.md) is stored in the file with its definition,
so the file needs no library to open or to run.

Files saved by RigelSpice 0.1 still open. Files saved now need version 0.2 or later, a circuit with
paintings needs version 0.3 or later, a circuit with library parts needs version 0.4 or later, and
a circuit with meters needs version 0.5 or later, and a circuit with a transformer, mutual
inductors, a JFET or a transmission line needs version 0.6 or later, and a circuit with a polarized
capacitor needs version 0.6.1 or later. A circuit with a part drawn by a
[symbol from a file](file-components.md#a-symbol-from-a-file) holds a copy of the symbol and needs
version 0.6.10 or later.
Earlier versions refuse such a file instead of opening it incompletely.

## Symbol files

In the [Symbol Editor](symbol-editor.md) the same menu entries work with symbol files, which have
the extension `.rsym`.

## Importing a netlist

Open a netlist written by hand or by another program. RigelSpice places the elements it knows as
symbols, joined by node labels, and keeps every other line in a text block. A dialog says how many
lines went each way, and why some stayed text.

![The dialog after importing a netlist, saying how many elements became symbols and how many lines stayed text](images/import-report.png)

The imported circuit simulates like the original. Saving it writes a RigelSpice file, so keep a
copy of the original if you need it unchanged.

## When something is wrong

A file that cannot be read leaves your current circuit untouched and shows the reason. A file that
opens with problems, such as a damaged `*@rigel` line, lists them as warnings with their line
numbers.
