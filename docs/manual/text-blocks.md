# Text Blocks

[← Table of contents](README.md)

A text block holds netlist text that goes to ngspice exactly as written: analysis commands,
parameters, models, includes and any element that has no symbol.

## Creating and editing

Choose **Text Block** in the component panel and click the canvas. It starts with `.tran 1u 1m`,
ready to be replaced. Click elsewhere or press `Esc` to finish. Double-click a block to edit it
again; drag it to move it.

While you edit, `Tab` indents: it types a tab at the cursor, which is drawn four characters wide.
`Shift+Tab` removes one tab, or four spaces, from the start of the line. With text selected,
`Tab` replaces the selection.

![A text block being edited below a filter, holding a parameter, a transient and an AC command](images/text-block.png)

A circuit can have several blocks. They are added to the netlist from top to bottom, then left to
right. Anything after a `.end` line inside a block is left out.

## Analyses

A simulation needs at least one.

| Command | Example | What it computes |
|---------|---------|------------------|
| `.tran` | `.tran 10u 5m` | signals over 5 ms in steps of about 10 µs; add `uic` to start from the initial values |
| `.ac` | `.ac dec 50 10 100k` | frequency response from 10 Hz to 100 kHz, 50 points per decade |
| `.dc` | `.dc V1 0 5 0.1` | values while source `V1` sweeps from 0 V to 5 V in steps of 0.1 V |
| `.op` | `.op` | the operating point: one value per signal, shown as a table |

## Parameters and expressions

```spice
.param rload=1k
```

Write `rload` or `{2*rload}` as the [value](components.md#values) of a component.

## Models and libraries

```spice
.model mydiode D(IS=1n N=1.8)
.include parts.lib
```

Set a semiconductor to **External** and enter the model name. A `.subckt` part gets a symbol with
[file components](file-components.md). A relative path in `.include` or
`.lib` is looked up from the folder of the saved circuit file, so save the circuit first.

A model written for another simulator may need a
[compatibility mode](simulation.md#compatibility-modes).

## Elements and control sections

Any netlist line works, connected to the drawing through node names:

```spice
R9 out 0 10k
```

A `.control` … `.endc` section runs ngspice commands of your own:

```spice
.control
tran 10u 5m
.endc
```

RigelSpice adds, to the copy it sends to ngspice, the commands that save every result. Your file
is not changed.
