# Cursors and Measurements

[← Table of contents](README.md)

## Cursors

There are two vertical X cursors and two horizontal Y cursors. The **X1**, **X2**, **Y1** and
**Y2** buttons switch them on and off: press one to add its cursor, and press it again to remove
that cursor only. A button is highlighted while its cursor exists.

You can also point at the plot and press `1` or `2` (X cursors), `Shift+1` or `Shift+2`
(Y cursors). The keys place or move a cursor and never remove it. Drag a cursor to move it.
**Clear cursors** removes them all.

A cursor that you remove and add again starts at its usual position; an X cursor also starts
unattached.

Placing or dragging a cursor never changes what the plot shows: the X and Y ranges stay as they
are, so you can put a cursor on the first or last sample of a signal or on a peak without the plot
moving away. A cursor that you drag past the plot stops at its edge. Zoom, pan and **Reset view**
are the only things that change the view. Each Y cursor belongs to the plot in which it was placed,
and is read on the axes of that plot; it is removed when that plot goes away.

### How the cursors look

Each pair of cursors has two colors, so you can tell the two apart at a glance: **X1** and **Y1**
are amber (gold in the light theme), **X2** and **Y2** light grey (slate in the light theme). No
signal is drawn in a color close to these, so a cursor never looks like a waveform. Cursor lines
are one screen pixel wide, so they stay sharp at any display scaling.

- An X cursor is named by a small tab of its color on the top edge of the plot, over its line.
  When X1 and X2 are so close that their tabs would overlap, the tab of X2 drops one row. With
  stacked plots, only the top plot carries the tabs; the lines cross every plot.
- A Y cursor shows its name and its level in its own color at the left edge, for example
  `Y1 500 mV`, read in the same unit as in the readout.
- When both Y cursors are on the same plot, a dimension mark at the right edge spans them and
  gives **ΔY**, their difference.

![Two X cursors with their tabs on the top edge, two Y cursors with their levels at the left edge and the ΔY mark at the right edge, beside the readout of their values and differences](images/cursors.png)

When you zoom so that an X cursor is outside the view, a tab with an arrow shows where it went:
`‹X1` in the top left corner if it is before the view, `X2›` in the top right corner if it is
after it. Click the tab to center the view on that cursor; the zoom stays the same.

![A zoomed plot whose X2 cursor is after the view, shown by the tab X2› in the top right corner](images/cursor-off-view.png)

The readout lists:

- each X cursor and the value of every shown signal there
- **ΔX** and **1/ΔX** (the frequency whose period is ΔX)
- for each signal the difference **Δ** and the **slope** Δ/ΔX; for AC results the slope is per
  decade
- each Y cursor, and **ΔY**; with all four cursors, **ΔY/ΔX**

## Snapping to a signal

Open **Snap cursors** in the readout. Choose a signal under **Attach X1** or **Attach X2**; then:

- **Snap to samples** keeps the cursor on simulated points
- **Feature** chooses **Peak**, **Valley** or **Zero** (a zero crossing)
- **Previous** and **Next** jump to that feature

## Automatic measurements

Open **Measure** and tick **Measure** followed by the signal name. Use **Choose measurements** to
add or remove kinds. **Copy** puts a block of results on the clipboard.

![The measurements of a rectifier input: minimum, maximum, peak-to-peak, mean, RMS and frequency](images/measure-panel.png)

Measurements apply **between the X cursors** when both are placed, and otherwise to the
**visible range**; the heading says which. The signal is taken as straight lines between samples.

### Amplitude (all results)

| Name | Meaning |
|------|---------|
| **Minimum**, **Maximum**, **Peak-to-peak** | smallest and largest value, and their difference |
| **Mean**, **RMS** | average and root mean square over the range (not for AC) |

### Timing and step response (transient)

| Name | Meaning |
|------|---------|
| **Period**, **Frequency** | from the rising crossings of the middle level; needs two |
| **Duty cycle** | share of the time above the middle level over whole periods |
| **Rise time**, **Fall time** | time between 10 % and 90 % of the peak-to-peak, for the first complete edge |
| **Overshoot** | how far the signal goes past its final value, in percent of the step |
| **Settling time** | time from the start of the range until the signal stays within 2 % of the step around the final value |

For the step measurements, the step goes from the value at the start of the range to the value at
its end. Place the X cursors around the step.

### Two signals (transient)

Under **Measure → Compare**, pick signal **A** and signal **B**. **Delay** is the time between
their rising crossings; **Phase** is that delay as an angle of A's period, and needs equal
periods.

### Frequency response (AC, dB signals)

These need a trace in decibels, so choose the **dB** or **dB + Phase** view
([AC results](plot-pane.md#ac-results)). Linear magnitudes (traces named `… mag`) and phases offer
**Minimum**, **Maximum** and **Peak-to-peak**, in their own units.

| Name | Meaning |
|------|---------|
| **Peak gain**, **Peak frequency** | the highest gain in the range, and where it is |
| **Lower cutoff**, **Upper cutoff** | the first frequency below or above the peak where the gain is 3.01 dB lower |
| **Bandwidth** | upper minus lower cutoff, when both exist |

A low-pass filter has an upper cutoff only; see [your first circuit](first-circuit.md).

## When a value is not available

A line such as “not available: no full period” says why. Widen the range, or choose a measurement
that fits the signal.
