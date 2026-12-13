# The Plot Pane

[← Table of contents](README.md)

The plot pane works like an oscilloscope screen.

![The plot pane showing the input and the two outputs of an amplifier, with its header buttons and legend](images/plot-pane.png)

## Showing and docking

`F6`, or **Simulation → Plot Pane → Show** or **Hide**, shows and hides the pane. The same menu
docks it with **Dock Top** (the default), **Dock Bottom**, **Dock Left** or **Dock Right**. Drag
its inner edge to resize it. RigelSpice remembers these choices.

If the run had several analyses, the
[list in the Results tab](simulation.md#choosing-the-result-to-show) of the bottom
panel chooses which one to show; the pane has only what belongs to the plot. An operating point
(`.op`) has no plot: its values are in the table at the right of the **Results** tab of the
[bottom panel](simulation.md#the-operating-point-table), and while it is the result chosen the
pane is not shown. Choose a plot again and the pane returns to the size you gave it.

### Finding a signal on the drawing

Pointing at a signal, in the list, the legend or the plot, shows where it is on the drawing, and a
click on a wire or a part of the drawing shows its signal here: see [Probing](probes.md).

## Choosing signals

The **Signals** button says how many signals are shown out of those available. It opens a list:

![The open signal list with a filter field, the buttons Show listed and Hide all, and signals grouped into voltages and currents](images/signal-list.png)

- Tick a signal to show it, untick it to hide it.
- **Filter** keeps only the names that contain what you type.
- **Show listed** shows every signal in the filtered list; **Hide all** hides everything.
- **Only** shows that signal alone.

Signals are grouped as **Voltages**, **Currents**, **Other** and **Math**. Up to ten shown signals
always have different colors, and a signal keeps its color while it is shown. None of these colors
is close to those of the [cursors](measurements.md#how-the-cursors-look). Press `Esc` or click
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
op-amp. To see the voltage of a node without a label, wire a [voltmeter](meters.md) to it, or give the
node a label, and run the simulation again.

The readings of the [meters](meters.md), such as `v(vm1)` and `i(am1)`, are listed but not shown
until you ask for them.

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
markers** switches this. Move the pointer over a plot to read the values under it: a box beside the pointer gives X, Y on
each axis, and the value of every signal of that plot at that X, each name in its signal's color.
The box moves to the other side of the pointer near the edges of the plot. The spectrum has the
same box, with frequencies and levels.

On a logarithmic frequency axis, as in AC results and log-frequency spectra, the grid follows
the decades, as in Qucs-S: a strong line at every power of ten (1 Hz, 10 Hz, 100 Hz, and so on)
and lighter lines at 2 to 9 times each power, which close up toward the next one. When you zoom
out over many decades the light lines that would crowd together drop out first; when you zoom in
to less than a decade, the labels move to the light lines.

## Voltages and currents together

Signals with different units share one plot with a left and a right axis; the legend marks those
on the right. **View → Stacked plots** gives each unit a plot of its own, one above the other,
with a common X axis.

![Stacked plots of a rectifier: voltages above and the source current below](images/stacked-plots.png)

### Choosing the axis and the plot of a signal

Open **Signals**. Each displayed signal has two controls before its **Only** button:

- a **plot** menu, which names the plot the signal is in: **Main**, **Plot 2**, and so on
- an **L | R** switch for the axis of that plot: **L** for the left axis, **R** for the right one

Choose **R** to put a signal on the right axis, for example a second voltage that is much larger
or smaller than the first. Each axis then fits the signals on it, and a right axis appears only
while a signal is on it. **L** puts the signal back.

An axis shows one unit only. When the other axis holds signals of another unit, its button is
dimmed, and its tip names the unit and tells you to stack the signal in another plot. To do that,
click **New plot**, next to **Show listed** and **Hide all** at the top of the list: an empty plot
is added below the others, with the same X axis, zoom and X cursors, and with its own left and
right axes. Then open the plot menu of the signal and choose the new plot; other signals can join
it the same way. Only one empty plot can wait at a time, so the button is dimmed until a signal
is in it. Choose **Main** to send a signal back; a plot that has no signal to
show goes away, and it returns when you show one of its signals again.

![The amplifier with its input in the main plot, and its output and load in a stacked plot, the load on the right axis](images/stacked-axes.png)

Your choices are kept while a signal is hidden and shown again and when you run the simulation
again. Signals you have not placed stay where their units put them. In the **Stacked plots**
layout the signals that you have not placed are split by unit, and their axes cannot be chosen.

## AC results

An AC analysis is drawn against a logarithmic frequency axis. The list in the header (its hint
reads **AC view**) chooses what is drawn of each signal; closed, it names the view on show:

| View | Draws |
|------|-------|
| **dB** | the magnitude in decibels; the view when RigelSpice starts |
| **Linear** | the magnitude as it is, in volts or amperes |
| **Phase** | the phase in degrees |
| **dB + Phase** | the magnitude in decibels, and the phase |
| **Linear + Phase** | the magnitude as it is, and the phase |

![The open AC view list with its five views, over a plot of linear magnitudes and phases](images/ac-view-list.png)

The legend names each trace after what it shows, such as `v(out) dB`, `v(out) mag` (the linear
magnitude) and `v(out) phase`. A linear magnitude keeps the unit of its signal. A
[math signal](math-and-spectrum.md#math-signals) that is a ratio, such as `v(out)/v(in)`, has no
unit and reads as a gain.

A magnitude has no sign. In an AC result this also holds for the values that a script between
`.control` and `.endc` calculates: one that is −20, such as a gain in decibels from `db()`, reads
20 in **Linear**, and its phase of 180° shows that it is negative.

Changing the view keeps the frequency range and the X cursors, and fits the Y axes to the new
values. A Y cursor is removed when its unit is no longer shown. The chosen view stays for later
runs until you close RigelSpice.

With voltages, currents and phases in one plot, the currents and the phases share the right axis,
where small currents look flat. **View → Stacked plots** gives each unit a plot of its own.

![The magnitude and phase of a low-pass filter against frequency](images/ac-plot.png)

Read values with [cursors and measurements](measurements.md).
