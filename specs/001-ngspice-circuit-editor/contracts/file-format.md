# Contract: RigelSpice File Format (`.cir`)

A saved document is a valid ngspice netlist (SC-004). Drawing data is carried in comment lines that
ngspice ignores.

## Layout

```text
<title line>
*@rigel {"format":"rigelspice","version":1}
*@rigel {"c":"R1","at":[10,4],"rot":0,"mir":false}
*@rigel {"c":"#gnd1","at":[14,12],"rot":0,"mir":false}
*@rigel {"w":[[10,4],[14,4],[14,8]]}
*@rigel {"j":[14,4]}
*@rigel {"l":"out","at":[20,4]}
R1 in out 1k
C1 out 0 1u ic=0
V1 in 0 DC 1
S1 out 0 ctl 0 sw_S1 OFF
.model sw_S1 SW(VT=0.5 VH=0 RON=1 ROFF=1meg)
*@rigel {"text_begin":1,"at":[2,20]}
.tran 10u 5m uic
.param rval=2k
*@rigel {"text_end":1}
.end
```

## Rules

1. The first line is the title (an ngspice rule). It is written from `Schematic::title`.
2. The header annotation `{"format":"rigelspice","version":N}` appears exactly once, before any
   other annotation. A reader MUST reject `version` values greater than it supports, with an error
   that names the version. A file without a header annotation is a **foreign netlist** and goes
   through import ([netlist-import.md](netlist-import.md)).
3. Annotation kinds (exactly one discriminating key per object):
   - `c`: placement of the component with that designator. Ground symbols use synthetic ids
     `#gnd<k>`, since they have no element line.
   - `w`: a wire as a list of points. Consecutive points form orthogonal segments.
   - `j`: an explicit junction.
   - `l`: a node label `{l: name, at}`.
   - `text_begin` / `text_end`: delimit a text block whose content is the verbatim lines between
     them. The ids must match.
4. Unknown annotation keys MUST be ignored (forward compatibility). Malformed JSON on a line MUST
   produce a load warning naming the line number, and that line is skipped.
5. **Source of truth**:
   - Component values come from element lines. A hand edit to `R1 in out 2k` is loaded as 2k.
   - Connectivity comes from the drawing. Node names in element lines are regenerated on save.
   - Element lines whose designator has no `c` annotation are auto-placed as in import.
   - `c` annotations with no element line are dropped with a load warning.
   - `.model` lines named `sw_<designator>` / `csw_<designator>` belong to switches and are absorbed
     into their parameters. Other lines outside text markers become a new text block of origin
     `Imported`.
6. Order on save: title, header, all annotations (components sorted by designator, then wires,
   junctions, labels), element lines sorted by designator prefix order R, C, L, V, S, W and then by
   number, switch model lines, text blocks in reading order (top to bottom, then left to right,
   FR-023), `.end`.
7. Line endings are written as `\n`. The reader accepts `\n` and `\r\n`. The encoding is UTF-8.
8. Saving is atomic: write to `<file>.tmp` in the same directory, then rename. On failure the
   original file is untouched and the document stays dirty (spec edge case).

## Round-trip guarantee

`load(save(s)) == s` for every valid schematic `s`, compared on components (kind, designator,
position, orientation, parameter text), wires, junctions, labels and text blocks (SC-003). This is
verified with integration tests.
