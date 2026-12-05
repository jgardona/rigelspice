# Research

## R1. Netlist equivalence
**Decision**: replace each source by an ammeter in the file only.
**Rationale**: an ammeter `X` is written as `VX p n DC 0` (`netlist/writer.rs`, `meter_lines`).
This was incomplete: a script naming the element renamed it (see the plan's amendment).
**Alternative rejected**: changing application code; nothing is missing.

## R2. Labels and names
**Decision**: `VNeg`, `VPos`, `VIc` become `Neg`, `Pos`, `Ic`; all others become `AM1`…
**Rationale**: follows the spec. The three meaningful labels also keep their element names.
Wheatstone's `V2` and every `VPr…` had no meaning to keep.
**Alternative rejected**: labels `Pr1` or an `"el"` override to keep old element names: scripts
would be untouched, but a non-default name hides how the meter is read.

## R3. Two names per reading
Scripts inside `.control` and `ngspice -b` use the raw name `i(vam1)`. The application renames
the result to `i(am1)` (feature 018, R2). So scripts use the raw name, texts for the user use the
shown name, and the checkpoints, which run the netlist directly, use the raw name.

## R4. Geometry
Source pins are `(0,∓2)`, meter pins `(∓2,0)`. Adding 90° to the rotation puts `p` and `n` on
the same points (270→0, 0→90, 90→180); no wire changes. Mirrored sources, if any, are checked
by comparing netlists.

## R5. Conversion method
**Decision**: edit the files, then require that load → save reproduces them and that the netlist
differs from the old one only in the renamed elements (a one-time check, not a kept tool).
**Alternative rejected**: a migration command in the application: needed once, for 17 files.

## R6. Side effect on the plot
The plot does not pick a meter signal as the first trace (feature 018). In an example whose
measured current was shown by default, the user now checks it, or clicks the meter. The texts of
those examples already say which signal to display.
