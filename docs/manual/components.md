# Components

[← Table of contents](README.md)

The panel on the right holds every component and tool, in five groups, followed by the
[file components](file-components.md) and the group of [paintings](paintings.md). Hover over an icon to see its name; click it, or drag a component onto
the canvas.

![The component panel with the groups Tools, Passives, Sources, Semiconductors, Controlled, File components and Paintings](images/component-panel.png)

**Tools**: **Select** (`Esc`) selects, moves and opens items. **Wire** (`W`) and **Node Label**
(`N`) are described in [editing](editing.md) and **Text Block** in [text blocks](text-blocks.md).
**Voltmeter** and **Ammeter** place measuring instruments, described in
[voltmeter and ammeter](meters.md).

## Changing parameters

Double-click a component. The popup shows its designator and parameters; hover over a field for
its meaning. Fields marked *optional* may stay empty. A problem is written in red under the field,
and **OK** is available once every problem is solved. A designator must start with the letter of
its kind and be unused.

![The parameter popup of an N-channel MOSFET with its model choice, geometry and model parameters](images/param-dialog.png)

## Values

A value is passed to ngspice as you type it. You can write:

- a number, with an optional scale suffix: `f` 10⁻¹⁵, `p` 10⁻¹², `n` 10⁻⁹, `u` 10⁻⁶, `m` 10⁻³,
  `k` 10³, `meg` 10⁶, `g` 10⁹, `t` 10¹². Letters after the suffix are ignored, so `1kOhm` is 1000.
  Note that `M` also means milli: write `meg` for a million.
- a parameter name defined with `.param`, such as `rload`
- an expression in braces, such as `{2*rload}`

If a resistance, capacitance or inductance uses a parameter that only an included file defines,
write it in braces: `{rload}`.

## Passives

| Component | Letter | Parameters |
|-----------|--------|------------|
| **Resistor** | R | **Resistance**; optional temperature coefficients **TC1**, **TC2** |
| **Capacitor** | C | **Capacitance**; optional initial voltage **IC** |
| **Polarized Capacitor** | C | the same as the capacitor |
| **Inductor** | L | **Inductance**; optional initial current **IC** |
| **Ground** | — | none; it marks node `0` |
| **Chassis Ground** | — | none; it marks node `0` |
| **Digital Ground** | — | none; it marks node `0` |

Initial values are used by a transient analysis written with `uic`.

![The three ground symbols on the canvas: the ground with three bars, the chassis ground with slanted strokes and the digital ground with a triangle](images/grounds.png)

The three grounds are the same node to the simulator: **Chassis Ground** and **Digital Ground**
only show what a connection is for, so a circuit simulates the same whichever you draw. They do
not separate the grounds; to model the path between them, give one side a node label and wire a
part from it to ground. Press `G` once, twice or three times to attach the ground, the chassis
ground or the digital ground. To change one kind into another, delete the symbol and place the
other. Versions of RigelSpice before 0.6.14 do not open a circuit that holds a chassis or digital
ground.

The **Polarized Capacitor** is drawn as electrolytic and tantalum capacitors are in schematics: a
straight plate, a curved plate, and a `+` beside the straight plate, which is the positive pin
(pin 1). Only the drawing differs: ngspice has no polarity, so it writes the same element line as
a plain capacitor and simulates exactly the same, even if you wire it backwards. To model the
series resistance or the leakage of a real electrolytic, wire a resistor in series or in
parallel. To change one kind into the other, delete the part and place the other. Pressing `C`
twice attaches the polarized capacitor (see [Shortcuts](shortcuts.md)).

## Sources

Voltage sources have the letter V and current sources the letter I. For a current source, positive
current flows through the source from its upper terminal to its lower one.

![The independent and behavioral sources on the canvas, each with its value](images/sources.png)

| Component | Parameters |
|-----------|------------|
| **DC Voltage Source**, **DC Current Source** | **DC value** |
| **AC Voltage Source**, **AC Current Source** | DC value, AC magnitude and phase for an AC analysis, and a sine for a transient analysis: offset, amplitude, frequency, delay, damping and phase |
| **Pulse Voltage Source**, **Pulse Current Source** | initial and pulsed value, delay, rise time, fall time, width and period; optional DC and AC values. A timing field may be empty only if all later ones are empty too |
| **PWL Voltage Source**, **PWL Current Source** | a table of time and value points joined by straight lines, edited with **Add point** and **Remove**; at least two points with increasing times |
| **Behavioral Voltage Source**, **Behavioral Current Source** | **Expression**, any ngspice expression such as `v(a)*v(b)`; letter B |

## Semiconductors

![The diodes, bipolar transistors and MOS transistors on the canvas](images/semiconductors.png)

| Component | Letter | Built-in model parameters |
|-----------|--------|---------------------------|
| **Diode** | D | IS, RS, N, CJO, TT |
| **Zener Diode** | D | as the diode, plus breakdown voltage BV (5.1 V) and current IBV |
| **Schottky Diode** | D | as the diode; about 0.25 V forward at 10 mA |
| **LED** | D | as the diode; about 2.2 V forward at 10 mA |
| **NPN Transistor**, **PNP Transistor** | Q | IS, BF, BR; optional VAF, CJE, CJC, TF |
| **N-Channel MOSFET**, **P-Channel MOSFET** | M | width and length; VTO, KP, Lambda (level 1 model) |
| **N-Channel JFET**, **P-Channel JFET** | J | VTO, BETA, LAMBDA, RD, RS, IS, CGS, CGD, PB, FC |

**Model** chooses between **Built-in**, whose parameters you edit in the popup, and **External**.
Under **External**, choose a real part from the [model library](model-library.md), or give the
**Model name** of a `.model` line in a [text block](text-blocks.md) or in an included file.

![The N-channel and P-channel JFETs, the transmission line and the 4-terminal transmission line on the canvas](images/jfets-and-lines.png)

A JFET has a drain (upper), a gate (left) and a source (lower) terminal. The arrow of the gate
points toward the channel for the N-channel part and away from it for the P-channel part. In
ngspice the threshold voltage **VTO** of both polarities is negative: a P-channel JFET keeps the
default of -2 V. The [model library](model-library.md) has no JFET parts yet, so under **External**
you give the **Model name** of a `.model` line.

A MOSFET connects its bulk to its source. Tick **Expose bulk terminal** to wire the bulk yourself.
A MOSFET with a library part has no bulk terminal, and the part fixes its width and length.

## Controlled sources, switches and op-amp

![The four controlled sources, the two switches and the op-amp on the canvas](images/controlled.png)

| Component | Letter | Parameters |
|-----------|--------|------------|
| **Voltage-Controlled Voltage Source** | E | voltage gain |
| **Voltage-Controlled Current Source** | G | transconductance, in siemens |
| **Current-Controlled Current Source** | F | current gain |
| **Current-Controlled Voltage Source** | H | transresistance, in ohms |
| **Voltage-Controlled Switch** | S | on and off resistance, threshold voltage, hysteresis, initial state |
| **Current-Controlled Switch** | W | controlling voltage source (**Pick source**), on and off resistance, threshold current, hysteresis, initial state |
| **Op-Amp** | X | open-loop gain, input resistance, output resistance |

The two control terminals of **E** and **G** sense a voltage. The two control terminals of **F**
and **H** carry the controlling current: wire them in series with the branch you want to sense.
Both must not be on the same node.

The built-in **Op-Amp** is ideal and linear: it has no supply pins, its output does not saturate,
and its bandwidth is unlimited. Choose **External** to take a real op-amp from the
[model library](model-library.md#op-amps); it has two supply terminals.

## Transformers and mutual inductors

![The ideal transformer, the symmetric transformer, two mutual inductors and three mutual inductors on the canvas](images/magnetics.png)

| Component | Letter | Parameters |
|-----------|--------|------------|
| **Ideal Transformer** | X | **Turns ratio**: the secondary voltage is the primary voltage divided by it |
| **Symmetric Transformer** | X | **Ratio 1** and **Ratio 2**, one for each of the two secondary windings, which share the primary |
| **Mutual Inductors** | K | inductances **L1** and **L2**, coupling factor **k** |
| **Three Mutual Inductors** | K | **L1**, **L2**, **L3** and the factors **k12**, **k13**, **k23** |

The primary of a transformer is on one side and the secondary on the other; the dots mark windings
that go the same way. The ideal transformer has no magnetizing inductance and no loss, and it also
transfers direct voltage. It is simulated with a small subcircuit that RigelSpice writes into the
netlist, once, when a transformer is used; the circuit file needs nothing else. A coupling factor
is a number from 0 to 1 (or a parameter name); 0 means no coupling. The inductances and the
turns ratio must be greater than zero, which is checked before a run.

## Transmission lines

| Component | Letter | Parameters |
|-----------|--------|------------|
| **Transmission Line** | T | **Z0** (ohms), **Length** (meters), **Loss**, **Temp** |
| **4-Terminal Transmission Line** | T | the same; a signal and a return terminal at each end |

The line has the delay of its length at the speed of light, 3.3 ns per meter. The two-terminal line
has the ground as its reference at both ends. The default length is 1 m. ngspice's line is
lossless: **Loss** and **Temp** are kept in the file but are not simulated, and the popup and the
check before a run say so.

Other parts, such as lossy lines and `.subckt` models of your own, are written as netlist lines in
a text block.

## File components

**SPICE Library Device**, **SPICE Netlist File**, **SPICE Generic Device** and
**XSPICE Generic Device** take their behavior from a file or from what you type. See
[file components](file-components.md).
