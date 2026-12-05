# Research: File Components

Experiments were run with ngspice 47 on 2026-12-04.

## R1. Terminals with names known only at run time

**Decision**: `Terminal.name` becomes `Cow<'static, str>`; `ComponentParams::terminals()` returns
`&[Terminal]` borrowed from `self`. File components build their terminal list once, when created.

**Rationale**: today names and lists are `'static`. Borrowing keeps one method and allocates nothing
per frame.

**Alternatives**: returning a new `Vec` (allocates in drawing loops); leaking strings.

## R2. Keeping definitions of different files apart

**Decision**: each distinct (definitions, parameters) pair becomes one wrapper subcircuit that holds
the copied definitions as nested ones and one `X` call of the chosen part.

**Evidence**: two wrappers, each holding a `.model rm` and a `.subckt part` of the same names with
other values, gave 0.5 V and 0.25 V, as calculated. Nested `.param`, `.func` and `params:` also
resolved correctly.

**Rationale**: no renaming inside a maker's text.

**Alternatives**: rewriting every name (must understand all syntax); `.include` of the whole file
(no copy, clashes between files).

## R3. How the copy reaches ngspice

**Decision**: for a run, the external sections are written to `external.inc` in the run folder and
included. In saved files and Show Netlist they stand inline.

**Evidence**: a model with PSpice `VSWITCH` failed inline under `ngbehavior=ps` and worked when
included; wrapped and included also worked. `psa` accepts it inline.

**Alternatives**: always inline (breaks the "libraries" modes).

## R4. What is copied

**Decision**: the chosen `.subckt`; every top-level `.subckt` and `.model` it names, transitively;
all top-level `.param` and `.func` lines. `.include` is expanded and `.lib file section` takes that
section. A file with sections asks the user for one. `.global`, `.options`, `.temp`, analyses and
other lines are dropped and listed.

**Decision**: text that is not UTF-8 is read as Latin-1. Limits: 16 MiB in total, depth 10, cycles
refused.

## R5. Safety

**Evidence**: a `.control` block with `shell` in an included file ran the command. A `*#` line did
not, either at top level or inside a subcircuit.

**Decision**: never copy `.control` blocks. Refuse definitions with `.exec`, or with XSPICE model
types that run programs, load code or read files: `d_process`, `d_cosim`, `d_source`, `d_state`,
`filesource`, `table2d`, `table3d`. Check again when a circuit file is opened.

**Scope**: text blocks are the user's own netlist and keep their present behavior.

## R6. Netlist file component

**Decision**: its element lines and definitions are wrapped in a subcircuit whose pins are the
chosen nodes. There is no separate `Ref` terminal as in `spicefile.cpp`: node `0` in the file is the
circuit's ground. Analyses and `.control` blocks are dropped and listed; Qucs-S's `Sim` option and
preprocessors are not ported.

The first line of the chosen file is its title, as in SPICE, and is not copied unless it is blank,
a comment, a directive or a continuation. Included files have no title.

## R7. Generic devices

**Decision** (from `spicegeneric.cpp`): 1 to 64 pins; element letter A–Z; line
`<letter><designator> nodes model params`. Designators are `GD1`, `GD2`, …

**Decision** (from `xspicegeneric.cpp`): the port list is comma separated types (`v`, `i`, `g`, `h`,
`d`, and differential `vd`, `id`, `gd`, `hd`), with `[` `]` around array ports. Differential ports
give two terminals. Each port is written `%type(node)` or `%type(node node)`. Designators `A1`, …
The `.model` is written by the user in a text block, as in Qucs-S.

## R8. Generated box symbol

**Decision**: as `spicelibcomp.cpp` `remakeSymbol`: pins alternate left and right in pin order, with
names inside the box; sized on the RigelSpice grid, two units between pins.

## R9. Gallery symbols

**Decision**: redraw the 28 symbols by hand as static data in the core, reusing the shapes of
RigelSpice's own symbols. Terminal *i* is `.PortSym` number *i* of the original. Pin counts: 2: buf,
inv, diac, diode, led, schottky, varactor, zener; 3: and2, nand2, nor2, or2, xor, darlington_npn,
darlington_pnp, opamp3t, thyristor, triac, tube_triode, zener3; 4: nmos4, pmos4, opto_bjt4,
tube_penthode; 5: opamp5t, opto_bjt5; 6: opamp6t; 7: opamp7t.

**Rationale**: the originals use a 10 px grid at about 1.5 times the size of RigelSpice symbols;
scaling them would look foreign (FR-019).

**Alternatives**: converting the `.sym` files by program.

**Source**: `qucs_s/library/symbols/*.sym` at revision f2964897, GPL-2.0-or-later with the project.

## R10. Missing or changed files

**Decision**: the circuit keeps the copy. When the dialog opens, the file is read again in the
background and compared: same, different, or not found.
