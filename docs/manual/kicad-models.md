# KiCad models

[← Table of contents](README.md)

RigelSpice comes with tens of thousands of models of real parts, taken from the community
[KiCad SPICE Library](https://github.com/kicad-spice-library/KiCad-Spice-Library): diodes,
transistors, op-amps, comparators, timers, voltage regulators, optocouplers and more. They are
files in the folder `models` of the RigelSpice folder you cloned, and you use them with
[file components](file-components.md) or with an `.include` line in a [text block](text-blocks.md).

These models are not the same as the [model library](model-library.md), which is built into the
component popups of diodes, transistors and op-amps.

## What is in the folder

Each part was checked on its own in ngspice 47 before it was put in the folder; parts that failed
were left out. The parts are sorted by kind:

| Folder | Holds |
|--------|-------|
| `Diodes` | diodes, Zener diodes, LEDs, rectifiers |
| `Bipolar Transistors` | NPN and PNP transistors, Darlingtons |
| `MOSFETs` | N- and P-channel MOSFETs, power MOSFETs |
| `JFETs` | N- and P-channel JFETs |
| `Op-Amps` | operational amplifiers |
| `Comparators` | voltage comparators |
| `Timers` | 555 timers and similar |
| `Voltage Regulators` | linear regulators and references |
| `Optocouplers` | optocouplers |
| `Digital Logic` | logic gates and families |
| `Thyristors and Switches` | thyristors, triacs, switch models |
| `Other` | parts that fit none of the above |

Within a folder, each file holds the parts of one file of the KiCad SPICE Library and has its name.
The top of every file names the file it came from, how it was checked and what was corrected, and
keeps the copyright notice of the original. `models/README.md` counts the parts of each folder.

### Files that need a compatibility mode

Some models were written for PSpice or LTspice. When a part runs only in one of ngspice's
compatibility modes, it is in a file whose name ends in that mode, for example
`OpAmp_TI (ltps).lib`. Before you simulate a circuit that uses such a part, choose that mode in
**Simulation → Settings…** (see [compatibility modes](simulation.md#compatibility-modes)). Files
without a mode in their name need none.

### What was changed

Nothing in a model was changed, except two corrections that ngspice needs and that do not change how
the part behaves: labels that only describe a part, such as `mfg=OnSemi` or `type=silicon`, were
removed, and the LTspice device type `LPNP` was written as `PNP`. The top of each file lists every
correction made in it.

## Using a part

### Parts with pins: the SPICE Library Device

Most op-amps, timers, regulators and many transistors are `.subckt` parts.

1. Place a **SPICE Library Device** and double-click it.
2. Press **Browse…**. The file chooser opens in the `models` folder.
3. Open a category folder, choose a file, then the part.
4. Press **OK**, wire the pins and run.

![The popup of a SPICE library device: the model file models/Timers/timers.lib, LM555 typed in the search field and chosen, and its pins 1 to 8](images/kicad-device-lm555.png)

The circuit keeps its own copy of the part, as with any
[manufacturer's model](file-components.md#using-a-manufacturers-model).

### Diodes and transistors: `.include`

Most diodes and transistors are single `.model` lines, which the SPICE Library Device does not
offer. Use them as the external model of a diode, transistor or MOSFET:

1. Add a text block with an `.include` line naming the file, with the whole path of your RigelSpice
   folder, for example:

   ```text
   .include "/home/me/rigelspice/models/Diodes/DIODE2.lib"
   ```

2. Double-click the component, choose **External** and type the model name, for example
   `1N4148`.

A 1N4148 fed from 5 V through 1 kΩ then drops between 0.6 V and 0.7 V.

## How the parts were checked, and the report

Every part was placed alone in a small circuit, with its pins on loads or on a supply, and its
operating point was computed by ngspice 47. A part passed when ngspice reported no error. This shows
that the model loads and can be solved; it does not show that it matches its datasheet in every
circuit. The parts used on this page and in the tests were also checked in working circuits.

`models/REPORT.csv` lists every part of the KiCad SPICE Library, one per line: its file, its
category and mode when it was included, or why it was left out. The reasons are:

| Reason | Meaning |
|--------|---------|
| `fails in ngspice` | the part uses syntax of another simulator that no mode translates, or its circuit cannot be solved |
| `needs a definition from another file` | the part calls a sub-circuit that its file does not hold |
| `unknown model type` | a `.model` of a kind that has no test circuit, such as PSpice `ako:` copies |
| `time limit` | ngspice did not finish within 20 seconds |
| `refused content` | the part may not be copied, as [file components](file-components.md#what-is-left-out-and-what-is-refused) explain |
| `duplicate within file` | a second part of the same name in one file |
| `cannot be read`, `no part` | a whole file that could not be used |

You can still try a left-out part with a file component; it may work in your circuit with some
editing.

## Example: a 555 astable oscillator

This example builds the classic 555 oscillator with the `LM555` of `models/Timers/timers.lib`. The
NE555 and the LM555 are the same chip with the same pins. The three `NE555` models of the KiCad
SPICE Library use devices that only LTspice knows, so they are not in the folder; the `LM555` is a
transistor-level model that ngspice runs without a compatibility mode.

![Schematic of the astable circuit: a 9 V supply on pins 8 and 4 of the LM555; RA of 1 kΩ from the supply to pin 7, RB of 10 kΩ from pin 7 to pins 6 and 2, which are joined; 100 nF from that node to ground; 10 nF from pin 5 to ground; pin 1 to ground; pin 3 driving a 1 kΩ load](images/kicad-555-astable.svg)

The pins of the `LM555` are, in order: 1 GND, 2 TRIG, 3 OUT, 4 RESET, 5 CTRL, 6 THR, 7 DIS,
8 VCC.

1. Place a **SPICE Library Device**, choose `models/Timers/timers.lib` and the part `LM555`, and
   press **OK**.
2. Place a DC voltage source of 9 V, resistors RA = 1 kΩ, RB = 10 kΩ and RL = 1 kΩ, capacitors
   C = 100 nF and 10 nF, and grounds.
3. Wire them as in the schematic. Pins 6 and 2 are joined; name that wire `thr` and the output
   wire `out` so that they are easy to find in the plot.
4. Add a text block with `.tran 1u 12m`, and run.
5. In the plot pane, show `v(out)` and `v(thr)`. After a few milliseconds the oscillation is
   steady.

![Two periods of v(out) and v(thr): the output switches between about 0 V and 7.4 V, while thr rises and falls between 3 V and 6 V; one period is 1.35 ms](images/kicad-555-waveform.svg)

The capacitor charges through RA and RB until `thr` reaches two thirds of the supply, 6 V, then
discharges through RB into pin 7 until it falls to one third, 3 V. The textbook formulas give:

| Quantity | Formula | Textbook | Simulated |
|----------|---------|---------:|----------:|
| Frequency | 1.44 / ((RA + 2·RB)·C) | 686 Hz | 739 Hz |
| Duty cycle | (RA + RB) / (RA + 2·RB) | 52.4 % | 54.0 % |
| Output high | | below VCC | 7.4 V |

Measure them with the X cursors or **Measure** (frequency and duty cycle of `v(out)`). Expect the
simulated values within about 15 % of the textbook ones: the formulas ignore the internal delays and
thresholds of the chip, and real 555s differ by as much.

Change RB or C to tune the frequency: doubling C halves it.
