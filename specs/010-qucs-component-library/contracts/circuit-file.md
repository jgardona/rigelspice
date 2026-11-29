# Contract: Netlist and File Format Version 4

Extends [002 file-format.md](../../002-icon-panel-components/contracts/file-format.md) and the
painting format of version 3. All rules not named here are unchanged.

## Netlist

For a component with a library part:

| Form | Element line |
|------|--------------|
| device | `<designator> <nodes> <model> [<instance>]` |
| sub-circuit | `<element> <nodes> <model> [<instance>]`, where `<element>` is the designator if it starts with `X`, otherwise `X` followed by the designator, made unique |

Each definition appears once, however many components use it, after the other definitions, in order
of `<model>`. If a text block defines that name, a component uses it as an external model, or two
different definitions share it, a suffixed name (`_2`, `_3`, …) replaces it in the definition head
and the element lines.

## Header

`"version":4` when any component has a library part; otherwise 3 or 2 as before. Readers accept
1 to 4.

## Placement keys

| Key | Meaning |
|-----|---------|
| `part` | the definition name used in this file |
| `el` | the element name, when it differs from the designator |

`c` stays the designator.

## Part sections

```text
*@rigel {"part_begin":"Z_Diodes_1N746","library":"Z-Diodes","name":"1N746","symbol":"zener","form":"subcircuit","nodes":["0","k","a"],"instance":""}
.SUBCKT Z_Diodes_1N746 gnd _net0 _net1
…
.ENDS
*@rigel {"part_end":"Z_Diodes_1N746"}
```

`model` is added to `part_begin` when the name in the file is a suffixed one, and holds the
original name.

## Example

```text
clamp
*@rigel {"format":"rigelspice","version":4}
*@rigel {"c":"D1","at":[10,4],"rot":0,"mir":false,"k":"zener","part":"Z_Diodes_1N746","el":"XD1"}
XD1 0 0 out Z_Diodes_1N746
*@rigel {"part_begin":"Z_Diodes_1N746", …}
…
*@rigel {"part_end":"Z_Diodes_1N746"}
.end
```

## Loading

1. Part sections are taken out of the netlist body.
2. A placement with `part` and a matching section and element line becomes a component with that
   part. Its nodes are ignored, as connectivity comes from the drawing.
3. If the section or the element line is missing or does not name the part, or the section breaks a
   rule of [data-model.md](../data-model.md), the lines are kept as text and a load warning names
   the designator. Nothing is lost.
4. A section no component uses is kept as text.

## Guarantees

- `load(save(s)) == s`, including library parts.
- The saved file runs with `ngspice -b` without the library.
- Files without library parts are written byte for byte as before.
- A netlist without RigelSpice annotations is imported as before; it never gains library parts.
