# Contract: Netlist Import (Foreign Netlists)

`import(text: &str) -> Result<(Schematic, ImportReport), ImportError>` handles a netlist without a
RigelSpice header (FR-031a). The same line reader is used for RigelSpice files.

## Line reader

1. Line 1 is the title, always, as in ngspice.
2. Lines starting with `*` are comments. In a RigelSpice file, `*@rigel ` lines are annotations;
   in a foreign file they are kept as comments. Blank lines are skipped.
3. `+` at the start of a line continues the previous logical line.
4. Inline comments starting with `;` or ` $ ` are stripped from element lines. Directive lines are
   kept verbatim, including their comments.
5. Keywords and element letters are case-insensitive. Node names keep their case for display, and
   ngspice is case-insensitive for them.
6. `.end` stops reading. Anything after it is ignored and counted in a note.
7. `.control … .endc` and `.subckt … .ends` (nested subcircuits included) are each kept as one
   verbatim block, so element lines inside a subcircuit are never placed as top-level symbols
   (found during implementation).

## Element mapping

| Line pattern | Result |
|--------------|--------|
| `R… a b val [tc1=x] [tc2=y]` | Resistor |
| `C… a b val [ic=x]` | Capacitor |
| `L… a b val [ic=x]` | Inductor |
| `V… a b [DC] val` with no other source spec | DC source |
| `V… a b [DC x] [AC m [ph]] [SIN(...)]` with `AC` or `SIN` present, and no other transient function | AC source. Missing fields take the defaults in FR-010. |
| `S… a b c d model [ON\|OFF]` with `.model model SW(...)` present | Voltage switch. The model line is consumed. |
| `W… a b vname model [ON\|OFF]` with `.model model CSW(...)` present | Current switch. The model line is consumed. |
| anything else (other letters, `X`, `V` with `PULSE`/`PWL`/`EXP`/`SFFM`/`AM`, switches whose model is missing or shared with non-switches, element lines that fail to parse) | Kept verbatim in the imported text block, with a note |
| directive lines (`.…`) not consumed above | Kept verbatim in the imported text block |

If a switch model is shared by several switches, it is consumed only when every user of it maps
cleanly. Otherwise every line involved is kept verbatim.

## Placement

See research R6: grid layout in netlist order, stub wires ending in node labels named after the
original nodes, and ground symbols for `0` and `gnd`. The imported text block is placed below the
grid. Placement is deterministic: the same input always gives the same layout.

## Report and guarantees

- `ImportReport { placed_elements, verbatim_lines, notes }`.
- Running the generated netlist of an imported schematic gives the same results as running the
  original file in ngspice (scenario 3.8, SC-010). This is verified in `ngspice-tests` with fixture
  netlists in `crates/rigelspice-core/tests/data/import/`.

## Errors

`ImportError::Empty` (no title line), `ImportError::Io`. Element lines that cannot be parsed are
never errors; they are kept verbatim with a note.
