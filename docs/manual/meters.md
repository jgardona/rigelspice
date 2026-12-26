# Voltmeter and ammeter

[← Table of contents](README.md)

The **Voltmeter** and the **Ammeter** are instruments that you place on the drawing and wire like
any part. They are saved with the circuit. To look at a net or a part without placing anything,
[probe](probes.md) it with a click.

![A voltage divider after an operating point: an ammeter in series shows its current and a voltmeter across a resistor shows its voltage, both in bold](images/meter-values.png)

The name of a meter is written above it, or beside it when a wire is in the way; see
[where the text goes](editing.md#where-the-text-goes).

## Placing and wiring

Choose **Voltmeter** or **Ammeter** in the component panel and click the canvas, or drag the icon
onto it. Rotate and mirror them like other parts. They are named `VM1`, `VM2`, … and `AM1`, `AM2`,
….

- Wire a voltmeter **across** the two points whose difference you want.
- Wire an ammeter **in series**, in the branch whose current you want. An ammeter across a source
  or a part is a short circuit, as a real one is.

The `+` marks the positive pin. A voltmeter reads the voltage of the `+` pin minus that of the
other. An ammeter reads the current that enters the `+` pin and leaves the other.

An ammeter has no voltage drop. A voltmeter places 100 MΩ between its pins, which can matter in a
circuit of very high resistance.

## Changing the label

Double-click a meter to change its label, such as `VM1` into `Output`. A label is a letter
followed by letters, digits or `_`, and no other part has it; a voltmeter may not take the name of
a node label either. The signal follows the label, as `v(output)`. A checked signal stays checked,
and its trace appears again with the next run.

## Reading an operating point

After an `.op` run each meter shows its value under it. Nothing is written there for other
analyses, and as soon as a change makes the circuit differ from the one that was simulated.

## Reading waveforms

After a transient, AC or sweep run the signals `v(vm1)`, `i(am1)`, … are in the
[signal list](plot-pane.md#choosing-signals), unchecked.

![A transient of a filter with a selected voltmeter: its wires glow in the color of its trace in the plot above](images/meter-selected.png)

- **Click a meter** to select it. Its signal is checked, the wires on its pins glow in the color of
  the trace, and the trace is drawn stronger, in front.
- **Click it again** to deselect it and uncheck its signal.
- Click **another meter** to select that one. The first stays checked.
- Click elsewhere, or press `Esc`, to deselect and keep the check.
- Unchecking the signal of the selected meter in the list deselects it.
- Pointing at a meter's signal in the list, or at its name in the plot legend, makes its wires
  glow. A click on the legend still hides the trace.

The plot is fitted again only when a click brings a trace that was not displayed. Selecting a meter
whose trace is already there, or hiding a trace with a second click, keeps your zoom. Only when
hiding changes the unit of the left axis is the vertical range fitted again.

Dragging a meter moves it and changes nothing else. Checked signals stay checked when you run
again.

## In the netlist

An ammeter is a voltage source of 0 V. A voltmeter is a controlled source of gain 1 that follows
the voltage across its pins, with a 100 MΩ resistor between them. **Show Netlist** shows the lines.
Scripts between `.control` and `.endc` see ngspice's own names, such as `i(vam1)`.
