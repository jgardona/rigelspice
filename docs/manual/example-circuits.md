# Example Circuits

[← Table of contents](README.md)

RigelSpice comes with ready-to-run circuits: filters, amplifiers, oscillators, mixers,
rectifiers, device curves, parameter sweeps and more, ported from the ngspice examples of
[Qucs-S](https://github.com/ra3xdh/qucs_s). They are in the `examples` folder of the RigelSpice
repository. The [index of the examples](../../examples/README.md) lists each one with its
category, what it shows and how it differs from the Qucs-S original.

![A Schmitt trigger example open in RigelSpice: its title and description above the circuit, and the input ramp and switching output in the plot](images/example-circuit.png)

## Open and run an example

1. Choose **File → Open** and pick a file in the `examples` folder, for example
   `general-electronics/schmitt-trigger.cir`.
2. Read the text above the circuit: it says what the circuit shows and which signals to look at.
3. Choose **Simulation → Run** or press `F5`.
4. Click **Signals** in the plot pane and choose the signals named in the description. See
   [the plot pane](plot-pane.md).

The simulation commands are in a [text block](text-blocks.md) below the circuit, between
`.control` and `.endc`. Change a value or a command and run again to see its effect. Each file is
also a plain netlist that runs with `ngspice -b <file>`.

Where an example measures a current, an [ammeter](meters.md) stands in that branch. Its signal,
such as `i(am1)`, is not shown on its own: click the ammeter or tick the signal in **Signals**.

## Models of the transistors and diodes

Where the [model library](model-library.md) has the same model as the original circuit, the
component uses that library part: its name stands under the symbol, and **Show model** in its
dialog displays the model. Other models are written in a [text block](text-blocks.md) on the
drawing, and the component refers to them by name.

## Where to find the results

- **Several analyses**: an example that runs more than one has several plots. Choose one in the
  list at the left of the plot header.
- **Parameter sweeps**: the steps of a sweep are signals of one plot, named after the swept value.
  In the transistor current-voltage curves, `i(ic_20u)` is the collector current at a base current
  of 20 µA. A `p` stands for the decimal point: `v(vr_16p25)` belongs to 16.25 Ω.
- **A sweep of currents**: right after the run the plot may show a node voltage, because RigelSpice
  first shows a voltage. Open **Signals**, choose **Hide all** and tick the signals of the sweep.
- **Fourier analysis**: the harmonics and the total harmonic distortion are printed in the
  [output log](simulation.md).

## Keep the originals

Saving writes over the file you opened. Use **File → Save As…** for your own version. In a copy of
the repository, `git restore examples/` brings the delivered files back.
