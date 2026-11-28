# Research: Icon Component Panel and Extended ngspice Components

**Date**: 2026-11-28 | **Spec**: [spec.md](spec.md)

All netlist behavior below marked "verified" was run with ngspice 47 on the development machine.
There are no open clarifications.

## R1. Component model

**Decision**: keep the closed enums. `ComponentKind` grows from 8 to 29 variants, one per panel
component. `ComponentParams` keeps one variant per kind and shares parameter structs between
kinds that have the same fields (for example voltage and current pulse sources). The
`schematic::component` module is split by family.

**Rationale**: exhaustive matching makes the compiler list every place that must handle a new
kind (constitution IV allows an enum for a closed set). One kind per panel item keeps the panel,
the file format and the netlist writer free of sub-type flags.

**Alternatives**: a trait object per component (rejected: the set is closed and the schematic must
be `Clone + Eq` for snapshot undo); fewer kinds with a `variant` field (rejected: invalid
combinations become representable).

## R2. Terminals that depend on parameters

**Decision**: `ComponentParams::terminals()` returns the terminal list. Only the MOSFET differs by
parameter: three terminals, or four when the bulk is exposed. All callers of
`ComponentKind::terminals()` move to the new method.

**Alternatives**: separate three-pin and four-pin kinds (rejected: doubles two kinds and their
files for one boolean).

## R3. Device models

**Decision**: a generic enum, `DeviceModel<P> { Builtin(P), External(ModelName) }`. Switching from
external back to built-in restores the default parameters. MOSFET `w` and `l` live outside the
enum. The popup keeps typed texts while it is open, so toggling there loses nothing.

**Rationale**: an external model has no hidden built-in values, which the netlist could not carry,
so the round-trip guarantee holds.

## R4. Model line syntax

**Decision**: write device models without parentheses, omitting empty parameters:
`.model d_D1 D is=10f rs=0 n=1 cjo=0 tt=0`, or `.model d_D1 D` when all are empty.

**Evidence (verified)**: ngspice fails on `D(is=p)` when the last value is a bare parameter name,
and accepts `D is=p`. Empty models are accepted.

## R5. Op-amp definition

**Decision**: one subcircuit per instance:

```text
X1 <inp> <inn> <out> opamp_X1
.subckt opamp_X1 inp inn out
Rin inp inn r=<rin>
E1 int 0 inp inn <gain>
Rout int out r=<rout>
.ends opamp_X1
```

**Evidence (verified)**: the `r=` form accepts numbers, brace expressions and bare global
parameter names. The positional form `Rout int out p` fails, because ngspice reads `p` as a model
name. The inverting amplifier gives -9.9989. An output resistance of `0` produces an ngspice
warning and is replaced by a very small value, which is acceptable.

**Alternatives**: one shared subcircuit with parameters (rejected: a user parameter named `gain`
would collide with the subcircuit parameter); a Norton form without the internal node (rejected:
it divides by the output resistance).

**Known effect**: results include internal vectors such as `v(x1.int)` and `i(e.x1.e1)`. They are
harmless and are not filtered.

## R6. Sense sources for F and H

**Decision**: the netlist holds the element line followed by its sense source:

```text
F1 <p> <n> V_F1 <gain>
V_F1 <cp> <cn> DC 0
```

The default name is `V_<designator>`, so the control current appears as `i(v_f1)`. An imported
name is stored in the component and reused. Sense names count as taken designators.

**Interpretation to note**: an imported component shows its control current under the preserved
name, which FR-022 requires. That name need not identify the component, so it is the one exception
to the naming rule of FR-014.

**Evidence (verified)**: both sources give the expected output, in either line order. ngspice
aborts with "shorted VSRC" when both sense terminals are one node, which the new check reports.

## R7. Generated names

**Decision**: one allocator for every generated name (`sw_`, `csw_`, `d_`, `q_`, `m_`, `opamp_`,
`V_`). It avoids, ignoring case, all text block tokens and designators, appending `_2`, `_3`, …
when needed. The loader computes the same default name, so a suffixed sense name is not stored as
a preserved name.

**Rationale**: FR-019. A duplicate `.model` name is silently accepted by ngspice (verified), so a
collision would change results without an error.

## R8. Automatic designators

**Decision**: `next_free` also skips the first word of every text block line and preserved sense
names.

**Rationale**: imported netlists keep subcircuit calls such as `X1` as text. A newly placed op-amp
must not become a second `X1`.

## R9. Behavioral expressions

**Decision**:

- The expression is one line, stored as typed. The popup rejects an empty value, `;`, a ` $ `
  comment marker and unbalanced parentheses or braces.
- Words in expressions join the reserved set of automatic node names.
- The pre-simulation check scans for `v(` not preceded by a letter, digit or `_`, and reads one or
  two names up to `)`. Names containing braces are skipped.
- A name is known when it is ground, a label on a net that has a terminal, or a token in a text
  block, ignoring case.

**Evidence (verified)**: node, node pair, source current, parameter, conditional and constant
expressions work. `;` starts a comment that silently truncates the expression. A missing node
gives a singular matrix error.

**Alternatives**: a full expression parser (rejected: ngspice is the authority on expressions, and
the spec limits checking to node names).

## R10. Pulse and piecewise-linear sources

**Decision**: pulse `v1` and `v2` are required. `td`, `tr`, `tf`, `pw` and `per` may be empty only
when all later ones are empty too, and the writer stops at the last one set. Piecewise-linear
points are a `Vec` of time and value pairs with at least two entries. Optional `DC` and `AC` come
before the waveform.

**Rationale**: defaults match FR-010, and allowing a trailing gap lets `PULSE(0 5)` import without
changing its meaning.

**Evidence (verified)**: `PULSE(0 5)`, brace values inside `PWL`, and `DC … AC … PULSE(…)` work.

## R11. File format

**Decision**: format version 2. Version 1 files still load. Component values keep coming from
element lines. Two annotation keys are added to placements: `k` (kind, for `D`, `Q`, `M` and the
op-amp) and `bulk` (exposed MOSFET bulk). Built-in against external models and sense sources are
derived from the netlist. See [contracts/file-format.md](contracts/file-format.md).

**Rationale**: the netlist stays the source of truth, so hand edits keep working. An external
transistor's polarity is not in its element line, hence `k`.

**Alternatives**: all parameters in annotations (rejected: breaks hand editing); writing version 1
when no new kind is used (rejected: extra logic for compatibility the spec does not require).

## R12. Import

**Decision**: extend `convert` with placement hints and one absorption rule for all models. See
[contracts/netlist-import.md](contracts/netlist-import.md). A diode is always placed, because the
letter `D` fixes its type; a transistor needs a model line to give its polarity.

**Interpretation to note**: FR-022 asks for a determinable model type. For diodes the element
letter is enough, so a diode whose model is only in an included file is placed with an external
model.

## R13. Icons and panel

**Decision**: draw component icons with the same code that draws canvas symbols, scaled into a
40 × 40 button. Tool icons are four small drawing functions. The button is a custom egui widget
that reports its name through `widget_info`, so assistive technology and `egui_kittest` find it by
label. Four buttons per row in the 190-point panel.

**Rationale**: icons cannot drift from the symbols (FR-002), follow the theme through widget
visuals (FR-007), and need no new dependency or asset.

**Size estimate**: 33 items form 9 rows, about 400 points of buttons plus 5 headings, within the
height available in a 720-point window (SC-001). A UI test verifies it.

**Alternatives**: SVG or PNG assets (rejected: new dependency, two copies of each symbol, theme
variants); an icon font (rejected: no electronic symbol coverage).

## R14. Qucs-S symbols

**Decision**: translate the geometry for controlled sources, waveform source marks, Zener and
Schottky bars and MOSFETs into Rust drawing code, coordinates rescaled to the RigelSpice grid. Keep
the copyright notices and cite the files in the module documentation:

| Source file under `../qucs_s/qucs/` | Copyright |
|-------------------------------------|-----------|
| `components/{vcvs,vccs,cccs,ccvs,diode,mosfet}.cpp` | 2003 Michael Margraf |
| `components/ipulse.cpp` | 2004 Michael Margraf, 2015 Vadim Kuznetsov |
| `components/irect.cpp` | 2004 Michael Margraf, 2015 Mike Brinson |
| `spicecomponents/{vPWL,iPWL}.cpp` | 2007 Gunther Kraut, 2015 Mike Brinson |

The files checked are GPL-2.0-or-later, compatible with GPL-3.0-or-later. The license header of
each file is re-checked when it is translated. `spicecomponents/src_eqndef.cpp` has no header, so
the behavioral source symbol is an original drawing.

## R15. Version

**Decision**: the first commit that changes the file format moves the workspace to `0.2.0`; each
other commit increments the patch number.

**Rationale**: constitution VII treats an incompatible change before 1.0 as a MINOR increment, and
older builds cannot open version 2 files.

## R16. Parameter names without braces (defect fix, in scope)

The popup accepts a bare parameter name in value fields, but several lines the writer produces
then fail in ngspice. A "name" here is a value that is neither a number nor a brace expression.

**Decision**: the writer changes the line form only where a name needs it. Lines with numbers and
brace expressions stay as today, except switch models, which lose their parentheses.

| Position | Fails today | Form that works |
|----------|-------------|-----------------|
| Resistance, capacitance, inductance | `R1 a b p` (read as a model name) | `R1 a b r=p`, `c=p`, `l=p` |
| AC magnitude (V and I) | `AC p 0` | `acmag=p acphase=0` |
| First argument of `SIN`, `PULSE`, `PWL` | `SIN(p …)` | `SIN( p …)` |
| Last value of a switch model | `SW(… ROFF=p)` | `SW … ROFF=p` |

All other positions work as written: DC values, AC phase after a numeric magnitude, later waveform
arguments, `tc1`, `tc2`, `ic`, and the other switch parameters.

**Resistance, capacitance and inductance** are special, because a name in that position is also
how ngspice refers to a model. The keyword form is written only when the name is defined by a
`.param` line in a text block and no `.model` line there defines it. Otherwise the line is written
as today.

**Evidence (verified)**: each position was run with a parameter name and compared with the same
netlist using the number. The listed failures reproduced, and each working form gave the same
results, including `acmag=` combined with `SIN`, `PULSE` and `PWL`. `acmag=p 0` fails, so the
phase must be written as `acphase=`.

**Alternatives**: wrapping names in braces (rejected: changes the text the user typed and breaks
the round trip); always writing `r=` for a name (rejected: would silently break model references);
asking the user to type braces (rejected: the popup accepts bare names).

**Limit**: a parameter defined only in an included file still needs braces for R, C and L.
