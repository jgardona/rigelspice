# Model Library

[← Table of contents](README.md)

RigelSpice contains models of about 3,200 real parts, taken from the component libraries of
[Qucs-S](https://github.com/ra3xdh/qucs_s). You need neither Qucs-S nor any file of your own.

| Component | Parts |
|-----------|------:|
| **Diode** | 253 |
| **Zener Diode** | 94 |
| **Schottky Diode** | 46 |
| **LED** | 5 |
| **NPN Transistor** | 796 |
| **PNP Transistor** | 547 |
| **N-Channel MOSFET** | 1295 |
| **P-Channel MOSFET** | 160 |
| **Op-Amp** | 26 |

## Choosing a part

1. Double-click the component.
2. Choose **External**.
3. Open a library in the list, or type part of a name into **Search parts**. The search ignores
   letter case; **Clear** empties it.
4. Click a part. Its name, library and description appear below the list.
5. Click **OK**.

![The parameter popup of a diode: the search field holds 1N41, the part 1N4148 is selected in the list, and its description is shown above the model name](images/model-list.png)

The list shows only parts that fit the component: a **PNP Transistor** offers PNP parts only, a
**Zener Diode** Zener parts only. After a click in the list you can also move with `↑` and `↓` and
choose with `Enter`.

The name under the symbol becomes the part's name. To go back to the model whose values you edit
yourself, choose **Built-in**. Both steps can be undone.

To use a model of your own, type its name into **Model name** instead of choosing a part, and
define it in a [text block](text-blocks.md) or an included file.

## Showing a model

With a part selected, **Show model** opens its description and, under **SPICE**, the definition
that ngspice receives.

![The model window of the diode 1N4148, with its description, a note about corrected values and the SPICE definition wrapped to the window](images/model-window.png)

Long lines are wrapped to the window; a long model scrolls up and down. You can select and copy the
text, but not change it, and what you copy keeps its lines as they are. **Close** or `Esc` returns
to the popup.

## MOS transistors

A library part fixes the transistor's geometry, so **Width**, **Length** and **Expose bulk
terminal** are not offered for it: the transistor has its drain, gate and source terminals.

## Op-amps

A library op-amp needs power. When you choose one, the symbol gains a positive supply terminal
above and a negative one below. Wire them to your supply sources.

![A follower built with the library op-amp LM324, its supply terminals wired to the nodes vcc and vee](images/library-op-amp.png)

Wires already drawn stay where they are, and connect if a new terminal falls on them. Before a
simulation, RigelSpice names any supply terminal you left unconnected. **Built-in** returns to the
ideal op-amp with three terminals; wires to the supplies then stay in the drawing, unconnected.

The library has no µA741: Qucs-S does not offer it for ngspice.

## Circuits that use parts

Each circuit file holds the definitions of the parts it uses, so it opens on any computer and runs
with `ngspice -b` alone. Copying a component copies its part. Such a file needs RigelSpice 0.4 or
later.

If a text block of your circuit defines a model with the same name as a part, the netlist gives
the part another name, ending in `_2` or a higher number; **Simulation → Show Netlist** shows it.

A later RigelSpice may change its library. A circuit then keeps simulating with the definition it
was saved with, and the popup says that the part differs from the library or is not in it. Choose
the part again to take the new definition.

## How accurate the parts are

A part behaves as it does in Qucs-S with ngspice, with these corrections, which **Show model**
notes on each part concerned:

- the diodes of the library `Diodes`, such as the 1N4148, whose values Qucs-S reads in the wrong
  order;
- the MOSFETs IRF740, IRFP462 and IRLML6401_AB of `VDMOS_IR`, whose drain-source resistance ngspice
  would read a billion times too small.

Every part was checked to behave like its kind in a simple circuit, which does not show that it
matches its data sheet. For work that depends on exact values, compare them with the maker's data.
Some parts may fail to find an operating point in a difficult circuit.

## What is not included

For a part that is not here, look in the [bundled models](bundled-models.md) of the `models` folder,
which include 555 timers, JFETs and regulators, or use the maker's model file with a
[library device](file-components.md).

Junction FETs, thyristors, tubes, integrated circuits such as the 555 timer, and parts whose
terminals do not match a RigelSpice symbol. The complete list, with reasons, is in
[EXCLUDED.md](../../crates/rigelspice-core/library/EXCLUDED.md). Where the models come from and
under which terms is stated in [NOTICE.md](../../crates/rigelspice-core/library/NOTICE.md).
