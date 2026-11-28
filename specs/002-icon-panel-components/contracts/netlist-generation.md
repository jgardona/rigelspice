# Contract: Netlist Generation (additions)

Extends [001 netlist-generation.md](../../001-ngspice-circuit-editor/contracts/netlist-generation.md).
Values and expressions are written as typed. Existing lines change only as described under
"Parameter names".

## Element lines

`[x]` is written only when set.

| Kind | Line |
|------|------|
| DC current | `I<n> <p> <n> DC <dc>` |
| AC current | as the AC voltage source, with `I<n>` |
| Pulse (V, I) | `<des> <p> <n>[ DC <dc>][ AC <ac_mag>[ <ac_phase>]] PULSE(<v1> <v2>[ <td>[ <tr>[ <tf>[ <pw>[ <per>]]]]])` |
| PWL (V, I) | `<des> <p> <n>[ DC <dc>][ AC <ac_mag>[ <ac_phase>]] PWL(<t1> <v1> <t2> <v2> …)` |
| Behavioral V | `B<n> <p> <n> V=<expr>` |
| Behavioral I | `B<n> <p> <n> I=<expr>` |
| Diodes | `D<n> <a> <k> <model>` |
| BJT | `Q<n> <c> <b> <e> <model>` |
| MOSFET | `M<n> <d> <g> <s> <b> <model>[ w=<w>][ l=<l>]`; with three terminals `<b>` repeats `<s>` |
| E, G | `<des> <p> <n> <cp> <cn> <gain>` |
| F, H | `<des> <p> <n> <sense> <gain>` followed directly by `<sense> <cp> <cn> DC 0` |
| Op-amp | `X<n> <inp> <inn> <out> <subckt>` |

`<model>` is the external name, or the generated name of the built-in model.

## Parameter names

A *name* is a value that is neither a number nor a brace expression (research R16). These rules
apply to existing and new kinds:

| Case | Written as |
|------|------------|
| R, C or L value is a name defined by `.param` in a text block and by no `.model` there | `R<n> <p> <n> r=<name>`, `c=<name>`, `l=<name>`, followed by the usual options |
| AC magnitude is a name | `acmag=<name>[ acphase=<ac_phase>]` instead of `AC <ac_mag>[ <ac_phase>]` |
| First argument of `SIN`, `PULSE` or `PWL` is a name | a space after `(` |
| Switch models, always | `.model sw_<des> SW VT=… VH=… RON=… ROFF=…` and the `CSW` form alike, without parentheses |

`.param` names are read from every `.param` line of every text block, continuation lines included,
ignoring case.

## Definitions

Written after all element lines, in component order: switch models, device models, then
subcircuits.

| For | Definition |
|-----|------------|
| Diode kinds | `.model d_<des> D[ key=value]…` |
| NPN, PNP | `.model q_<des> NPN\|PNP[ key=value]…` |
| NMOS, PMOS | `.model m_<des> NMOS\|PMOS[ key=value]…` |
| Op-amp | `.subckt opamp_<des> inp inn out` / `Rin inp inn r=<rin>` / `E1 int 0 inp inn <gain>` / `Rout int out r=<rout>` / `.ends opamp_<des>` |

Device models have no parentheses; empty parameters are omitted; keys are written in the order of
the parameter table. External models produce no definition.

## Names

- Sense source default: `V_<des>`; a preserved name replaces it.
- Every generated name that matches, ignoring case, a text block token or a designator gets the
  first free suffix `_2`, `_3`, …
- Automatic node names (`n001`, …) skip tokens of text blocks and of behavioral expressions.

## Order of element lines

Designator letter in the order `R C L V S W I B E F G H D Q M X`, then number. Existing letters
keep their relative order.

## Errors

Unchanged. `InvalidValue` also covers an empty expression, an empty external model name and fewer
than two PWL points.

## Verification

- A golden-text unit test per new kind, plus: external model, empty model, exposed bulk, preserved
  sense name, name collision.
- Parameter names: a golden test per row of the table, including a model reference that stays
  positional. The existing switch golden tests change to the form without parentheses.
- `ngspice-tests`: every value field of every kind with a name, against the number (SC-009). Each
  case of the R16 table fails before the fix.
- `ngspice-tests`: each new kind against a hand-written netlist in `tests/data/netlists/equiv/`
  within 0.1 % (SC-003); default diode forward voltages and Zener voltage (SC-004); op-amp gain.
