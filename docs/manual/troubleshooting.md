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
| an undefined parameter | define it with `.param`; write it in braces if an included file defines it |

**Simulation → Show Netlist** shows exactly what ngspice received.

## The plot is empty

Open **Signals** and tick what you want to see. Check that the first list of the header shows the
analysis you expect. “Run a simulation to see results.” means that no run has succeeded yet.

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

- The op-amp is linear: no supply rails, output saturation or bandwidth limit.
- Vendor parts supplied as `.subckt` cannot be assigned to a component; call them from a
  [text block](text-blocks.md).
- A resistance, capacitance or inductance named by a parameter that only an included file defines
  needs braces (`{rload}`).
- Transformers, JFETs, transmission lines and other elements are written in text blocks.
- Cursors, measurements, math signals and the plot layout last until the application closes.
- The spectrum shows amplitude only. Its highest frequency can lie above half the simulator's
  sampling rate; small components there come from resampling, not from the circuit.
