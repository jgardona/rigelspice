# The Plot Pane

[← Table of contents](README.md)

The plot pane works like an oscilloscope screen.

![The plot pane showing the input and the two outputs of an amplifier, with its header buttons and legend](images/plot-pane.png)

## Showing and docking

`F6`, or **Simulation → Plot Pane → Show** or **Hide**, shows and hides the pane. The same menu
docks it with **Dock Top** (the default), **Dock Bottom**, **Dock Left** or **Dock Right**. Drag
its inner edge to resize it. RigelSpice remembers these choices.

If the run had several analyses, the first list of the header chooses which result to show. An
operating point (`.op`) is shown as a table of values.

## Choosing signals

The **Signals** button says how many signals are shown out of those available. It opens a list:

![The open signal list with a filter field, the buttons Show listed and Hide all, and signals grouped into voltages and currents](images/signal-list.png)

- Tick a signal to show it, untick it to hide it.
- **Filter** keeps only the names that contain what you type.
- **Show listed** shows every signal in the filtered list; **Hide all** hides everything.
- **Only** shows that signal alone.

Signals are grouped as **Voltages**, **Currents**, **Other** and **Math**. Up to ten shown signals
always have different colors, and a signal keeps its color while it is shown. Press `Esc` or click
outside to close the list.

### Which signals are listed

The list holds what you named or calculated:

- the voltages of nodes with a [node label](editing.md#node-labels), and of nodes whose names you
  typed in a [text block](text-blocks.md), an included file or an opened netlist
- the currents of the elements of your circuit, such as `i(v1)`
- every signal that a script between `.control` and `.endc` creates, such as
  `let drop = v(in) - v(out)`
- your [math signals](math-and-spectrum.md#math-signals)

Voltages of nodes without a label, which have generated names such as `n001`, are not listed.
Neither are the voltages and currents inside subcircuits and devices, such as those inside an
op-amp. To see the voltage of a node, give it a label and run the simulation again.

This holds for every analysis. The table of an operating point leaves out the same signals.

## Moving around

| To | Do this |
|----|---------|
| zoom both axes | hold `Ctrl` and scroll over the plot |
| pan | drag the plot, or scroll over it |
| zoom into a box | drag with the secondary button |
| zoom one axis alone | scroll over that axis, or drag a Y axis up or down |
| fit everything again | double-click the plot, or press **Reset view** |

## What is drawn

Waveforms are drawn from the simulated samples: nothing is smoothed, so spikes and noise stay
visible at every zoom level. When you zoom in far enough, the samples are marked; **View → Sample
markers** switches this. Move the pointer over a plot to read the X and Y values under it.

## Voltages and currents together

Signals with different units share one plot with a left and a right axis; the legend marks those
on the right. **View → Stacked plots** gives each unit a plot of its own, one above the other,
with a common X axis.

![Stacked plots of a rectifier: voltages above and the source current below](images/stacked-plots.png)

## AC results

An AC analysis is drawn against a logarithmic frequency axis. Choose **dB** for the magnitude in
decibels, **Phase** for the phase in degrees, or **Both**.

![The magnitude and phase of a low-pass filter against frequency](images/ac-plot.png)

Read values with [cursors and measurements](measurements.md).
