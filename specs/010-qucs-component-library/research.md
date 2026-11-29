# Research: Qucs-S Component Model Library

**Date**: 2026-11-29. Observations were made with ngspice-47, the Qucs-S sources and libraries in
`../qucs_s` (commit `f2964897`) and the program built at
`../../Cpp/qucs_s/builddir/qucs/qucs-s` (reports 26.1.1; its checkout is at `fe422342`). The
measurements come from a throwaway prototype; the committed generator must reproduce them.

## R1. Where the converted models come from

Library parts take three shapes: one Qucs component line (diode, BJT, MOSFET, VDMOS), a Qucs
sub-circuit netlist (`.Def:`), or a ready SPICE block. Qucs-S turns the first two into SPICE with
per-component code (`qucs/components/{diode,bjt,mosfet,vdmos}.cpp`) and
`qucs/extsimkernels/qucs2spice.cpp`, and loads the third as is (`qucs/components/libcomp.cpp`).

**Decision**: take the SPICE text from Qucs-S itself. A schematic that places every candidate part
is exported with `qucs-s -n --ngspice -i <schematic> -o <netlist>`. All 2,596 line parts export in
one run (about 1 s) and 677 sub-circuit parts one by one (7 s in total).

**Rationale**: FR-005 asks for the behavior of Qucs-S. Its own output has that behavior by
definition, including value normalization and the reading of old formats (R7).

**Alternatives**: converting at run time in Rust was rejected: it re-creates six pieces of Qucs-S
code, each of which would need its own proof of equivalence. Converting by a throwaway script was
rejected: the data must be reproducible.

**Note**: the program looks for libraries in `../share/qucs-s/library` beside its own folder
(`qucs/main.cpp`). The generator copies the program and the libraries into a temporary folder with
that layout and gives it a private home folder. Nothing in `../qucs_s` or the build folder changes.

**Build used** (checked while implementing, 2026-11-29): that program was built from a checkout
other than the reference, with local changes. The reference revision could not be built (the Qt SVG
development files are not installed), so the sources that shape the data were compared instead:
the netlisting functions of the diode, BJT, MOSFET, VDMOS and library components, of
`qucs2spice.cpp` and `spicecompat.cpp`, `form_spice_param_list`, the name and number helpers of
`misc.cpp`, and the component defaults. They differ only in notation, except the default `Bv` of a
diode (1000 in the reference, 10 in the build), which no library line relies on: every one gives
`Bv`.

## R2. The generator

**Decision**: a Cargo example, `crates/rigelspice-core/examples/model_library/`, with
`test = true`. Inputs: the Qucs-S library folder, the Qucs-S program and ngspice. Output: the JSON
files, `EXCLUDED.md` and the reference netlists.

**Rationale**: it stays compiled and linted with the project, is not part of the program, and the
build never runs it.

## R3. Forms of a part

- **Device** (line parts): the component's own element letter, one `.model` line, and instance
  parameters on the element line. `AREA=1.0` is the ngspice default and is dropped (a device line
  in RigelSpice has no area field). MOS parts keep `L`, `W`, `Ad`, `As`, `Pd`, `Ps`.
- **Sub-circuit** (`.Def` and SPICE parts): an `X` element whose first node is ground (`0`),
  followed by the part's terminals in Qucs port order.

Every definition is renamed to `<Library>_<Part>` with other characters replaced by `_`. This also
repairs 10 `NMOSFETs`/`Z-Diodes` parts whose definition name differs from the name Qucs-S calls.
A trailing top-level `.end` is removed, since it would end the user's netlist. A file that a part
includes (the Darlington model file) is copied into the part, taking only the definitions it calls.
Helper definitions that stand beside the part's own (in `TL071`, `OP491`, `LF356` and the
Darlingtons) are moved inside it, so that they stay local. Each definition then has exactly one
top-level `.model` or `.subckt` and no file reference (checked: all 3,222), all names are unique,
and one netlist holding every definition simulates.

## R4. Terminal order

| Parts | Order in the Qucs-S netlist |
|-------|------------------------------|
| Diode line parts | anode, cathode |
| BJT line parts | collector, base, emitter |
| MOSFET line parts | drain, gate, source, bulk tied to source |
| VDMOS line parts | drain, gate, source |
| Diode sub-circuits | ground, cathode, anode |
| BJT sub-circuits | ground, collector, base, emitter |
| MOS sub-circuits | ground, gate, drain, source |
| Op-amp SPICE blocks | ground, non-inverting, inverting, V+, V−, output |

The simulation checks of R5 confirm each order: a wrong one fails the family test.

A diode part is offered under the symbol of its library (`Z-Diodes`: Zener; `DiodesSchottky`:
Schottky; `LEDs`: LED; the others: diode). The four parts of `Diodes.lib` described as Schottky are
offered under Schottky. Transistor polarity comes from the model type.

## R5. Which parts pass

A part is offered when it passes all of: terminal count equals the symbol's; ngspice loads it
without errors; and a family check in an operating point:

| Family | Check |
|--------|-------|
| Diode | at 5 V through 1 kΩ it conducts (0.02 V to 4.8 V across it); at −1 V it blocks |
| BJT | 5 V and 100 Ω: current gain above 3 at 1 mA base current; above 4 V across it with none |
| MOS | 5 V and 1 kΩ: on at 20 V gate drive, off at −20 V |
| Op-amp | follower on ±15 V, 1 V in: 1 V ± 0.05 V out |

Prototype result for 3,251 tested parts: 3,222 offered, 17 fail a family check and 12 fail in
ngspice. A further 9 have the wrong terminal count. Failures seen: some VDMOS parts do not
converge; three Darlington transistors (`BD675`, `BD675A`, `BD676`) are converted into invalid
netlists by Qucs-S; some library values are plainly wrong (for example a saturation current of
1.3 A in `Diodes/S2K`) and no reliable source for the right ones is at hand.

The off-state check of the BJT family was added after the first run, which had passed PNP parts
tested as NPN through their protection diode.

The check is stricter than FR-005 requires: a part that behaves in Qucs-S as badly as here is still
left out. Counts per library are in [source-inventory.md](source-inventory.md).

## R6. Licensing

Qucs-S is distributed under GPL-2.0-or-later and the libraries in scope carry no notice of their
own, except `LaserDiodes.lib` (not offered: wrong terminals). The constitution requires parts with
unclear terms to be left out unless the maintainer approves them.

Eleven parts have unclear terms: `TL071` names an outside author; `MAX495`, `ad822`, `OP491` and
`LF356` have comments and node numbering typical of vendor macromodels (a judgement, not a notice);
the six `TIP14x` Darlingtons include a file taken "From file TIP140.LIB".

**Decision**: include all eleven, on the maintainer's approval of 2026-11-29 recorded in the
[plan](plan.md). Their attribution comments are kept.

**Alternative**: leaving them out was the first proposal; the maintainer decided otherwise.

## R7. Values that Qucs-S misreads

The generator corrects a library line **before** giving it to Qucs-S, so that Qucs-S still writes
the model. A correction needs a reliable source and is listed here and noted on the part.

### Old diode layout (121 parts: all parts of `Diodes.lib`)

119 parts store 17 values and 2 store 27. Both follow the property order of
`qucs/components/diode.cpp` before commit `672481e3` (5 March 2007), where `Temp` stood after `Tt`
and `Ikf` did not exist. Today's compatibility code (`Component::load` in
`qucs/components/component.cpp`) reads them wrongly: it puts the temperature in `Ikf`
(`Ikf=26.85`) and, for 17 values, sets `Ibv=0`.

**Correction**: map the values by name using the old order and give parameters that the line lacks
the defaults of `diode.cpp`. Checked: the `1N4148` then exports `Bv=75` and `Ibv=1u` as the library
line says, and no knee current. The misreading had shifted its voltage by 0.8 mV at 10 mA, 8 mV at
1 A and 0.3 V in breakdown.

All other diode lines store 28 values in today's order. No other line part shows a temperature in a
parameter where it cannot be meant.

### Mega written as `M` (3 parts: `VDMOS_IR`)

Qucs reads `M` as mega; the export keeps the letter, which ngspice reads as milli. `IRF740`,
`IRFP462` and `IRLML6401_AB` give the drain-source shunt `Rds` as `1M`, `5M` and `15M`. As
milliohms it shorts the transistor, and all three failed the family check; Qucs notation and the
parameter's default (1e7 Ω in `vdmos.cpp`) show megaohms were meant.

**Correction**: write `Meg`. All three then pass.

### Not corrected

`BSX59`, `BSX60` and `BC369` write a gain (`Bf` or `Br`) with `M`, where neither mega nor a certain
other value can be shown to be meant. They stay as Qucs-S exports them; `BSX59` and `BSX60` fail
the family check and are left out.

## R8. How a component holds a part

**Decision**: the component's model is an enum: built-in values, an external name, or a shared,
immutable library part (`Arc`). The op-amp gets the same kind of enum: ideal values or a library
part.

**Rationale**: undo keeps snapshots of the schematic, and copy and paste clone parameters, so the
part travels with no extra code. A part no longer used disappears with its last component. The
invalid state "reference without definition" cannot exist.

**Alternative**: a table of parts in the schematic, referenced by name, was rejected: every edit,
paste and delete would have to keep it consistent.

## R9. The circuit file

**Decision**: write each used definition once, in the netlist body, between two annotation lines,
and record the part on the placement line ([contracts/circuit-file.md](contracts/circuit-file.md)).
Files with parts declare format version 4, so that earlier versions refuse them instead of losing
the link; other files keep version 2 or 3.

**Rationale**: the file stays a plain netlist that ngspice runs by itself (FR-019). Descriptions are
not stored; they come from the installed library.

## R10. Name clashes

A definition keeps its library name unless a text block defines the same name, a component uses it
as an external model name, or a different definition of the same name is already in the circuit
(a part pasted from a file made with older data). Then a free name with a suffix is allocated and
the definition's head and its element lines use it. Every clash is therefore avoided, and FR-018's
report of an unavoidable clash cannot occur. The file records the original name, so loading
restores it.

## R11. Reading the library

**Decision**: one JSON file per Qucs-S library, built into the program with `include_str!`, parsed
once on a background thread started with the application. The dialog shows that it is loading if it
opens first. The data is 2.8 MB: definitions, descriptions and correction notes. The original
Qucs-S code is not kept; it was shown in the model window at first, and dropped after review.

**Alternatives**: shipping files beside the program was rejected: installation would have to place
and find them. Shipping the `.lib` files and parsing them at run time follows from the rejected
option of R1.

## R12. The list and the model window

**Decision**: the picker flattens open groups and their parts into rows of equal height and draws
only the visible ones, so cost does not grow with the library. Search filters by name ignoring
case, opens matching groups and hides the others; clearing restores which groups were open.
"Show model" opens a second modal window with selectable, read-only text, wrapped to the window,
which consumes Escape so that the component dialog stays open.

## R13. Op-amp supply terminals

**Decision**: a library op-amp adds `vp` at (0, −2) and `vn` at (0, +2), appended after the three
existing terminals so that their order is unchanged. Short lines join them to the triangle.
Unwired supplies are reported by the existing unconnected-terminal check, which satisfies the edge
case without new code. Wires already at those points connect, as for any terminal.

## R14. Proving results (SC-003, SC-004)

- The simulation test runs the family check of R5 on every offered part.
- Unit tests of the generator check the corrections of R7 against the library values.
- For two parts of every offered library, the generator stores the netlist Qucs-S writes for a
  small test circuit (from the corrected line for a corrected part). The test builds the same circuit in RigelSpice, runs both with the installed
  ngspice and compares the named voltages and currents within 1%.
