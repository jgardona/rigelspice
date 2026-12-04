# Math Signals and Spectrum

[← Table of contents](README.md)

## Math signals

Press **Math…** to make a new signal from the simulated ones.

![The math signals dialog with an expression, a name, buttons that insert signals and examples](images/math-dialog.png)

Type an **Expression**, optionally a **Name**, and press **Add**. The **+** buttons insert the
name of a result signal. The new signal appears in the signal list under **Math**, and works with
cursors, measurements and export. **Edit** and **Remove** change the list.

You can use:

- signals that the [signal list](plot-pane.md#which-signals-are-listed) offers, such as `v(out)` or
  `i(v1)`; put unusual names in double quotes
- numbers with SPICE suffixes, such as `1k` or `4.7u`
- `+`, `-`, `*`, `/`, parentheses and `abs( )`

| Expression | Meaning |
|------------|---------|
| `v(in) - v(out)` | voltage across the resistor of a filter |
| `v(out) * i(r1)` | power |
| `abs(v(out))` | the size, without the sign |

Volts times amperes give watts, volts divided by amperes give ohms. For AC results the arithmetic
is complex. Division by zero leaves a gap. A mistake in the expression is explained in the dialog,
with its position. A math signal whose sources are missing from a new result is listed as
unavailable.

What the signal list does not offer cannot be used, and the dialog says what to do. For a node
without a label: “cannot use 'v(n001)' at position 1: the node needs a label”. For a voltage or
current inside a subcircuit or device: “cannot use 'i(e.x1.e1)' at position 1: it is inside a
subcircuit or device; copy it in a script to use it”. If you remove a label that a math signal
uses, the signal is unavailable after the next run, until the node has its label again.

## Spectrum

For a transient result, press **Spectrum** to see which frequencies the shown signals contain: the
amplitude spectrum, in decibels.

![The amplitude spectrum of a rectified voltage, with the window choice and the resolution readout](images/spectrum.png)

- The range analyzed is that between the X cursors of the waveform view, or its visible range.
- **Window** is **Hann** (default), which separates neighbouring frequencies better, or **None**.
- **Log frequency** uses a logarithmic frequency axis.
- The spectrum view has its own cursors, with
  [buttons that add and remove each one](measurements.md#cursors) as in the waveform view.

**Resolution** is the closest spacing of frequencies it can tell apart: one divided by the length
of the range. For a finer resolution, simulate for longer.

The signal is resampled evenly before the transform, so **Maximum frequency** can lie above half
the simulator's sampling rate. Small components up there come from the resampling, not from your
circuit. A smaller step in `.tran` gives more reliable high frequencies. Only amplitude is shown,
not phase.

Press **Spectrum** again to return to the waveforms.
