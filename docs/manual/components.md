# Components

[← Table of contents](README.md)

The panel on the right holds every component and tool, in five groups, followed by the
[file components](file-components.md) and the group of [paintings](paintings.md). Hover over an icon to see its name; click it, or drag a component onto
the canvas.

![The component panel with the groups Tools, Passives, Sources, Semiconductors, Controlled, File components and Paintings](images/component-panel.png)

**Tools**: **Select** (`Esc`) selects, moves and opens items. **Wire** (`W`) and **Node Label**
(`L`) are described in [editing](editing.md) and **Text Block** in [text blocks](text-blocks.md).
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
| **Inductor** | L | **Inductance**; optional initial current **IC** |
| **Ground** | — | none; it marks node `0` |

Initial values are used by a transient analysis written with `uic`.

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

**Model** chooses between **Built-in**, whose parameters you edit in the popup, and **External**.
Under **External**, choose a real part from the [model library](model-library.md), or give the
**Model name** of a `.model` line in a [text block](text-blocks.md) or in an included file.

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

Other parts, such as transformers, JFETs, transmission lines and `.subckt` models of your own, are
written as netlist lines in a text block.

## File components

**SPICE Library Device**, **SPICE Netlist File**, **SPICE Generic Device** and
**XSPICE Generic Device** take their behavior from a file or from what you type. See
[file components](file-components.md).
