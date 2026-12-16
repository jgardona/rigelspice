# Probing a net or a part

[← Table of contents](README.md)

After a simulation you can look at any net or part of the drawing with a click, without placing a
[meter](meters.md). The circuit is not changed and nothing is saved.

![A transient of a divider after a click on the wire of the net in: its trace is in the plot above, and the wires of the net glow in the color of the trace](images/probe-net.png)

![The same transient after a click on the node label in: the label is drawn in the color of the trace, with a fill of that color, and the net glows](images/probe-label.png)

## Probing

Run the simulation, then click with the Select tool:

- **a wire** to see the voltage of its net. The trace appears in the [plot pane](plot-pane.md), and
  the wires of the net glow in its color;
- **a node label** to probe the net it sits on, exactly as a click on its wire does. The label
  itself takes the color of the glow, with a translucent fill of the same color;
- **a part** to see its current, when ngspice gives it, as it does for voltage sources and
  inductors. The part takes the color of the trace.

Click the same net or part again, click on empty canvas, or press `Esc` to end the probe. The trace
that the probe showed goes with it. A trace that you had already checked in the
[signal list](plot-pane.md#choosing-signals), or that you checked while probing, stays.

Clicking another wire or part moves the probe. Clicking a [meter](meters.md) selects it, as always;
a drag, a double click, or a click with `Shift` or `Space` held do not start a probe.

Unchecking the signal in the list ends the probe. A new simulation, or another circuit, ends it
too.

## Nets without a label

A net that has no [node label](editing.md#node-labels) can be probed as well, although its voltage
is not in the signal list. It is shown only while the probe lasts, and then it goes again: the
list, the operating-point table and the [math signals](math-and-spectrum.md) are as they were.

## From the operating-point table

A click on a row of the [operating-point table](simulation.md#the-operating-point-table) makes the
net or the part of its signal stand out on the drawing, as the probe does, without adding a trace:
an operating point has none.

## From the plot to the drawing

The way back works without a click. Point at a signal in the [signal list](plot-pane.md#choosing-signals),
at its entry in the plot's legend, or at its trace in the plot, and its place on the drawing stands
out, in the color of the trace:

- for a voltage, the wires of its net glow;
- for a current, the part is drawn in the color of the trace.

The glow goes when the pointer leaves. The pointer counts as on a trace when it is within eight
points of it. A signal that has no place on the drawing, such as a [math signal](math-and-spectrum.md)
or the time, makes nothing stand out; a [meter](meters.md) stands out as it always did. If you
changed the circuit after the run, the place is still shown, but in grey, since the results do not
belong to the drawing any more.

## When nothing happens

The status bar says why:

- **Run the simulation to probe a net or a part.** There are no results yet.
- **The results are not of this drawing.** You changed the circuit since the run. Run again.
- **Ground is 0 V.** Ground has nothing to show.
- **ngspice does not give the current of R1.** It saves the current of voltage sources and
  inductors, not that of a resistor. Place an [ammeter](meters.md) in series to read it.
- **The voltage of … is not in the results.** For example, a node inside a subcircuit.
