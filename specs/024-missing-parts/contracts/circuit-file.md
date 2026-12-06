# Contract: Circuit File Annotations

The drawing is stored in `*@rigel` comment lines (see `docs/manual/files.md`). New parts follow the
rule of the existing ones: the placement annotation names the kind with `k`, and parameters are
recovered from the netlist lines.

| Part | `k` value | Recovered from |
|------|-----------|----------------|
| Ideal transformer | `transformer` | the `X… rigel_xfmr` line |
| Symmetric transformer | `symtransformer` | the two `X…_1`, `X…_2` lines |
| Mutual inductors | `mutual2` | the `L…_1`, `L…_2` and `K…_12` lines |
| Three mutual inductors | `mutual3` | the three `L` and three `K` lines |
| N- and P-channel JFET | `njfet`, `pjfet` | the `J` line and its `.model` |
| Transmission line | `tline`, `tline4` | the `T` line; `alpha` and `temp` in an `ext` annotation key |

Loss and temperature of a line have no netlist form, so they are stored in the placement
annotation (`"alpha"`, `"temp"`) and returned when the file is read.

## Version

- Files holding none of these parts are written with the version they would have had before.
- A file holding one is written as **format version 7**. A build that reads at most 6 reports
  "file format version 7 is newer than this RigelSpice supports (6)".
- Files of versions 0 to 6 open unchanged.
