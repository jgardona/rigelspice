# RigelSpice User Manual

Describes RigelSpice 0.6.14. The **Help** menu shows the version you have installed.

**New in 0.6.14:** [chassis and digital ground symbols](components.md); press `G` again to choose
one.

**New in 0.6.10:** the [Symbol Editor](symbol-editor.md), in a tab beside the schematic, and
symbols from `.rsym` files for [library devices](file-components.md#a-symbol-from-a-file).

**Changed in 0.6.3:** the cursors have new colors and tabs that name them on the plot, and some
signal colors changed so that none looks like a cursor. See
[cursors and measurements](measurements.md#how-the-cursors-look).

**Changed in 0.6.0:** the keys `R`, `L` and `M` now place a resistor, an inductor and a MOS
transistor. Rotating is `Ctrl+R`, mirroring `Ctrl+M` and the **Node Label** tool `N`. See
[shortcuts](shortcuts.md).

RigelSpice is a desktop program for drawing electronic circuits and simulating them with
[ngspice](https://ngspice.sourceforge.io/). You draw the circuit, set component values, write the
simulation commands in a text block and run it. The results appear as waveforms that you can
measure.

![The RigelSpice window: a plot of the input and output of a filter above its schematic, with the component panel on the right](images/main-window.png)

## Start here

1. [Getting started](getting-started.md): install RigelSpice and ngspice
2. [Your first circuit](first-circuit.md): from an empty canvas to a measured cutoff frequency
3. [Example circuits](example-circuits.md): open ready-made circuits and run them

## Drawing the circuit

- [The window](interface.md): menus, theme, status bar, help and text sizes
- [Editing](editing.md): placing, wiring, selecting, moving and zooming
- [Components](components.md): every component and its parameters, including transformers, JFETs and transmission lines
- [Model library](model-library.md): real parts for diodes, transistors and op-amps
- [File components](file-components.md): manufacturers' models, netlist files and generic devices
- [Bundled models](bundled-models.md): thousands of checked part models in the `models` folder, and a
  555 timer example
- [Paintings](paintings.md): lines, shapes, text and images that annotate a circuit, with
  transparency
- [Text blocks](text-blocks.md): simulation commands, parameters and models
- [Files](files.md): saving, opening and importing netlists
- [Symbol Editor](symbol-editor.md): draw symbols for parts

## Simulating and reading results

- [Simulation](simulation.md): running, checks, netlist, the bottom panel and the output log
- [The plot pane](plot-pane.md): choosing signals, zooming and arranging plots
- [Voltmeter and ammeter](meters.md): measure a voltage or a current on the drawing
- [Probing a net or a part](probes.md): click a wire or a part to see its signal, and an operating point on the drawing
- [Cursors and measurements](measurements.md)
- [Math signals and spectrum](math-and-spectrum.md)
- [Export](export.md): data and images

## Reference

- [Shortcuts](shortcuts.md): keyboard and mouse
- [Troubleshooting](troubleshooting.md): common problems and known limits
