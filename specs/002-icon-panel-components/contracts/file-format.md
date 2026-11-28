# Contract: File Format Version 2

Extends [001 file-format.md](../../001-ngspice-circuit-editor/contracts/file-format.md). All rules
not named here are unchanged.

## Header

`*@rigel {"format":"rigelspice","version":2}`. Readers accept versions 1 and 2. Saving always
writes 2.

## Placement keys

| Key | On | Values | Default when absent |
|-----|----|--------|---------------------|
| `k` | `D`, `Q`, `M` and op-amp `X` placements | `diode`, `zener`, `schottky`, `led`, `npn`, `pnp`, `nmos`, `pmos`, `opamp` | `D`: `diode`. `Q`, `M`: from the model line type |
| `bulk` | MOSFET placements | `true` when the bulk terminal is exposed | `false` if the bulk node equals the source node, otherwise `true` |

A `k` that does not fit the element letter is ignored with a load warning. For all other kinds the
element line alone determines the kind.

## Example

```text
rectifier
*@rigel {"format":"rigelspice","version":2}
*@rigel {"c":"D1","at":[10,4],"rot":0,"mir":false,"k":"zener"}
*@rigel {"c":"F1","at":[20,4],"rot":0,"mir":false}
*@rigel {"c":"X1","at":[30,4],"rot":0,"mir":false,"k":"opamp"}
D1 a 0 d_D1
F1 out 0 V_F1 2
V_F1 s 0 DC 0
X1 0 inv amp opamp_X1
.model d_D1 D is=10f rs=0 n=1 cjo=0 tt=0 bv=5.1 ibv=1m
.subckt opamp_X1 inp inn out
Rin inp inn r=10meg
E1 int 0 inp inn 100k
Rout int out r=10
.ends opamp_X1
.end
```

## Parameter names

Saving may write `r=`, `c=`, `l=`, `acmag=` and `acphase=`, and writes switch models without
parentheses ([netlist-generation.md](netlist-generation.md)). A RigelSpice file loads the keyword
forms and both the old and new forms. A version 1 file with a bare name keeps the value, and the
next save writes the working form.

## Source of truth

Lines inside text markers are text. Outside them:

- **Models**: a device whose model line is in this part of the file, is absorbable
  ([netlist-import.md](netlist-import.md)) for its kind, and is used by devices only, gets a
  built-in model, and the line is consumed. Otherwise the device refers to the name as an external
  model; a model line left over goes to an `Imported` text block.
- **Sense sources**: a `V` line without a placement, with a zero DC value only, named by exactly one
  `F` or `H` line, belongs to that component. Its nodes are ignored, as connectivity comes from the
  drawing. A name equal to the computed default is not stored as preserved.
- **Op-amp**: an `X` line whose placement has `k` = `opamp`, with a `.subckt` of the referenced name
  in the canonical five-line form, becomes an op-amp with the three values from that block. If the
  block differs, both stay verbatim and the placement is dropped with a warning.
- An `F` or `H` placement whose control source cannot be treated as a sense source stays verbatim,
  and the placement is dropped with a warning.
- Unplaced new elements are arranged automatically, as in 001.

## Save order

As in 001, with element lines in the letter order of
[netlist-generation.md](netlist-generation.md) and definitions after them.

## Round-trip guarantee

`load(save(s)) == s` for every valid schematic, now also comparing model choice, model name, bulk
choice, PWL points, expressions and preserved sense names (SC-006).

## Compatibility

A version 1 fixture file saved by the current build is added to the tests and must load unchanged
(FR-021).
