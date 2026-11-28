# Contract: Netlist Import (additions)

Extends [001 netlist-import.md](../../001-ngspice-circuit-editor/contracts/netlist-import.md). The
line reader is unchanged. A line that matches no row, or only partly, is kept verbatim and
reported; nothing is dropped.

## Element mapping

| Line pattern | Result |
|--------------|--------|
| `R…`/`C…`/`L… a b r=val` (`c=`, `l=`), with the options of the 001 row | The same component as the positional form. In a foreign netlist, a name must be defined by `.param`; a brace expression that reads `v(` or `i(` is kept verbatim |
| `acmag=m [acphase=ph]` in a `V` or `I` line | Same as `AC m [ph]` |
| `V…`/`I… a b [DC] val` | DC source |
| `V…`/`I… a b [DC x] [AC m [ph]] [SIN(...)]` with `AC` or `SIN` | AC source (rules as in 001) |
| `V…`/`I… a b [DC x] [AC m [ph]] PULSE(v1 v2 [td [tr [tf [pw [per]]]]])` | Pulse source |
| `V…`/`I… a b [DC x] [AC m [ph]] PWL(t v t v …)` with at least two complete pairs | PWL source |
| `B… a b V=expr` or `I=expr`, with nothing after the expression | Behavioral source |
| `D… a k model` | Diode |
| `Q… c b e model`, model type `NPN` or `PNP` | BJT |
| `M… d g s b model [w=x] [l=y]`, model type `NMOS` or `PMOS` | MOSFET; three terminals when `b` equals `s` (ignoring case) |
| `E…`/`G… a b c d gain` | Controlled source |
| `F…`/`H… a b vname gain`, where `vname` is a sense source | Controlled source with preserved sense name |

Kept verbatim, among others: other transient functions (`EXP`, `SFFM`, `AM`), two transient
functions on one line, a pulse count, `PWL` options `r=`/`td=`, area factors, substrate nodes,
other instance options, `value=`, `vol=`, `table` and `poly` forms, behavioral options such as
`tc1=`, `temp=` or `m=`, and every `X` line.

## Sense sources

In a foreign netlist, `vname` is a sense source when all hold:

1. it is a `V` element whose whole specification is a zero DC value (`0` or `DC 0`);
2. exactly one `F` or `H` line names it as control, counting lines that are kept verbatim;
3. no `W` line names it.

The `V` line is then consumed: its two nodes become the control terminals, in the same order, and
its name is preserved. References to the name in directives and expressions stay valid.

## Models

Model types read: `SW`, `CSW`, `D`, `NPN`, `PNP`, `NMOS`, `PMOS`.

A device model line is **absorbable** by a device when its type fits and every parameter is one the
device's built-in model offers. `NMOS` and `PMOS` may also state `level=1`. Foreign diodes are
general diodes, so a model with `bv` is not absorbable.

| Situation | Result |
|-----------|--------|
| Absorbable by all its users and mentioned nowhere else | Each user gets a built-in model with the line's values; absent parameters are empty; the line is consumed |
| Not absorbable, or mentioned by another line, block or directive | Users get an external model with that name; the line is kept verbatim |
| Diode whose model line is absent | Diode with an external model |
| Transistor whose model line is absent | Element kept verbatim |

Switch models keep the 001 rules. They are read with and without parentheses.

A positional name as an R, C or L value is handled as in 001, so model references keep working.

## Placement and report

Placement is unchanged. A consumed sense source counts toward its F or H component in
`placed_elements`, not as a separate element.

## Verification

At least 5 new fixtures in `crates/rigelspice-core/tests/data/import/` (SC-007), covering every new
kind, shared and external models, sense and non-sense controls, and unsupported forms. Each is
compared in ngspice with the original. The 001 test that expects a diode to stay verbatim
(`rc_with_diode.cir`) and the unit tests that expect `PULSE`, `PWL` and `D` to be unsupported are
updated, because this feature changes that behavior.
