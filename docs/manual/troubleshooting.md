# Troubleshooting

[← Table of contents](README.md)

## ngspice was not found

![The dialog saying that ngspice was not found, with the location that was searched](images/simulator-missing.png)

Install ngspice, or set its location in **Simulation → Settings…**. The dialog lists the places
that were searched. If you typed a location, check that it names the program itself and not its
folder.

## The simulation fails

Read the [output log](simulation.md#the-output-log); the lines in red say what ngspice rejected.
Common causes:

| ngspice says something about | Try this |
|------------------------------|----------|
| a singular matrix, or no DC path to ground | give every node a path to ground, for example a large resistor across a capacitor in series |
| an unknown model or subcircuit | define it with `.model`, or `.include` its file; save the circuit first so that relative paths work |
| a time step that is too small | check switching parts for unrealistic values; give sources non-zero rise and fall times |
| a device has no part yet | open the file component and [choose a file and part](file-components.md) |
| an undefined parameter | define it with `.param`; write it in braces if an included file defines it |
| an operating point it cannot find, with a [library part](model-library.md) | check the supplies and the wiring; try another part of the same kind |

**Simulation → Show Netlist** shows exactly what ngspice received.

## A circuit fails or gives other values after a settings change

The [compatibility mode](simulation.md#compatibility-modes) changes how ngspice reads a circuit.
The [output log](simulation.md#the-output-log) says which mode ngspice selected. To run the circuit
as before, choose **Simulation → Settings…**, set **Compatibility mode** to **Not set** and press
**OK**.

If the log does not name the mode you chose, look at your `.spiceinit` file: an unfinished
structure in it, such as an `if` without `end`, swallows the line that sets the mode.

## A library part does not work as expected

Check that every terminal is wired: a library op-amp needs both supplies, and RigelSpice names the
unconnected ones before a run. If the popup says that the part differs from the library or is not
in it, the circuit still uses the definition it was saved with;
[choose the part again](model-library.md#circuits-that-use-parts) to take the library's.

## The plot is empty

Open **Signals** and tick what you want to see. Check that the **Results** tab of the bottom panel has the
analysis you expect marked. “Run a simulation to see results.” means that no run has succeeded yet.

## A voltage or current is missing

The signal list, **Math…** and the table of an operating point offer only the voltages of
[nodes you named](plot-pane.md#which-signals-are-listed). Wire a [voltmeter](meters.md) to the node
to plot its voltage at once, or click it with the **Node Label** tool, give it a name and run the
simulation again. If the [operating-point table](simulation.md#the-operating-point-table) says
“No signal to show”, no node has a label.

Voltages and currents inside a subcircuit are never listed, and **Math…** does not accept them.
Only a script reaches them: copy one after `run`, for example `let inside = v(x1.m)` or
`let supply = i(v.x1.v1)`. The copy is listed and can be used in **Math…**.

## A meter shows no value

A value appears only after an operating-point (`.op`) run, while that result is the one shown.
It is blank when the circuit changed since the run, or when a pin of the meter joins nothing. A
`.save` line in a text block that leaves out the meter's signal also leaves it without a reading.

## A picture is refused

The [image dialog](paintings.md#images) says why a picture cannot be used:

| Message | What to do |
|---------|------------|
| The picture is larger than 10 MB. | make the picture smaller, or save it in a compressed format such as PNG or JPEG |
| This is not a picture RigelSpice can read. | use a BMP, GIF, JPEG, PNG or SVG file; a file may be damaged, or wider or higher than 16384 pixels |
| Cannot read the file: … | check that the file exists and that you may read it |
| Choose a picture first. | choose a file with **Browse…** before **OK** |

An SVG picture cannot load other files or web addresses; only what is inside it is drawn. Its text
uses the Noto Sans font. A circuit whose stored picture cannot be shown displays a crossed box in
its place.

![The image dialog, where the picture is chosen and where its problems are shown](images/painting-image-dialog.png)

## The window stays dark on a light desktop

Check that **Theme → System** is chosen. The desktop's preference comes from the desktop portal:
install the `xdg-desktop-portal` package of your desktop, then restart RigelSpice. Or choose
**Theme → Light**. See [theme](interface.md#theme).

![The open Theme menu, where System, Dark or Light is chosen](images/theme-menu.png)

## File dialogs do not open

Linux file dialogs need an `xdg-desktop-portal` service. Install the portal package for your
desktop.

## The manual does not open

If **Help → User Manual** cannot start a browser, copy the address from the dialog. The manual is
also in the `docs/manual` folder of the source.

## Text is too small or too large

On KDE Plasma, change your font settings and restart RigelSpice. See
[text size](interface.md#text-size).

## Known limits

- The built-in op-amp is linear: no supply rails, output saturation or bandwidth limit. Use a
  [library op-amp](model-library.md#op-amps) for those.
- Parts of your own supplied as `.subckt` cannot be assigned to a component; call them from a
  [text block](text-blocks.md). The [model library](model-library.md) cannot be extended.
- A resistance, capacitance or inductance named by a parameter that only an included file defines
  needs braces (`{rload}`).
- Lossy and coupled transmission lines, magnetic cores and other elements are written in text
  blocks. The transmission line of the panel is lossless.
- Cursors, measurements, math signals and the plot layout last until the application closes.
- The spectrum shows amplitude only. Its highest frequency can lie above half the simulator's
  sampling rate; small components there come from resampling, not from the circuit.
