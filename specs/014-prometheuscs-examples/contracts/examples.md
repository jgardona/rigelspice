# Contract: The Examples Folder

This replaces the rules of
[feature 009](../../009-qucs-ngspice-examples/contracts/examples.md) where it says so. Rules not
mentioned here stay as they are, for old and new examples. The circuit file format is unchanged.

## Topic folders

| prometheuscs menu topic | Folder under `examples/` |
|-------------------------|--------------------------|
| Basics | `basics/` |
| A/C Circuits | `ac-circuits/` |
| Passive Filters | `passive-filters/` |
| Other Passive Circuits | `passive-circuits/` |
| Diodes | `devices/diodes/` |
| Transistors | `devices/transistors/` |
| MOSFETs | `devices/mosfets/` |
| Op-Amps | `general-electronics/op-amps/` |
| Active Filters | `general-electronics/active-filters/` (existing) |
| Controlled Sources | `controlled-sources/` |
| Power Converters | `power-electronics/` (existing) |
| Logic Families | `logic-families/` |
| Misc Devices | `misc-devices/` |
| Analog/Digital | `analog-digital/` |
| 2-D Scope | `scope-figures/` |

A circuit outside the menu goes to the folder that fits its content. A folder is created only
when it holds an example.

## Substitutions

An original part is drawn as follows. A part not listed here keeps its circuit out.

| Original | Drawn as | Index "Differences" |
|----------|----------|---------------------|
| resistor, capacitor, inductor, diode, Zener, LED, bipolar transistor, MOSFET, independent sources | the symbol of the same kind, with `.model` text blocks for its device values | none |
| wire, ground, labeled node, output, probe, logic output, audio output | wires, ground and node labels | none |
| scope, box, line, text | text and shapes, or omitted | none |
| ammeter | voltage source of 0 V | stated |
| potentiometer | two resistors | stated, with the position |
| variable source, logic input | DC source at the saved value | stated |
| switch, selector switch | wire or open end; where the click is what the circuit shows, a voltage-controlled switch and a pulse source | stated, with the times |
| analog switch | voltage-controlled switch | stated |
| clipping op-amp | behavioral source with a `tanh` limit; the ideal op-amp when no analysis reaches a limit | stated |
| transformer, tapped transformer (coupling below 1) | inductors and controlled sources | stated |
| JFET | depletion MOSFET and diode | stated |
| Darlington pair | two transistors | stated |
| crystal | its resistor, inductor and capacitors | stated |
| gyrator, current conveyor | controlled sources | stated |
| varactor | diode with a junction capacitance | stated |
| tunnel diode, frequency sweep, antenna, controlled source with an expression of present values | behavioral source | stated |

An expression that reads the previous time step or a derivative has no substitute.

## File rules (changes)

| # | Rule | Checked by |
|---|------|-----------|
| E4 | **Replaced**: no file ending in `.cir` holds `qucs`, `circuitjs` or `prometheuscs`, in any letter case, `_{_}` read as `_` | core tests |
| E5 | **Changed**: at least one text painting holds the title and description | core tests, review |

E1–E3 and E6–E15 apply unchanged to every example. E1 and E3 mean that each open end has a
1 Gohm load and each circuit a ground.

## Plot rules

As in feature 009. Nodes named in the description carry node labels.

## Index format (changes)

`examples/README.md` keeps its four parts and adds:

- `## License` holds one notice and credit paragraph per origin: the Qucs-S one as it is, and
  one for CircuitJS1 (Paul Falstad and Iain Sharp, GPL-2.0-or-later) and its prometheuscs port
  (Julio C. B. Gardona).
- `Source` is `<path>.sch` or `circuits/<name>.txt`.
- A paragraph before *Ported* says which of the two projects each form of source belongs to.
- *Candidates for later features* counts missing parts over both origins.

## Index rules (changes)

| # | Rule |
|---|------|
| I2 | **Replaced**: Ported and Not ported rows hold exactly the sources of `sources.json`: 109 Qucs-S and 374 prometheuscs, each once |
| I3 | **Replaced**: a Ported row's source equals the source pinned for its file in `sources.json` |
| I4 | **Unchanged**: every reason begins with `Missing part:`, `No simulation:`, `Does not simulate:` or `License:` |

I1 and I5 are unchanged.
