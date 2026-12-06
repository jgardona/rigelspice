# Notice: Component Model Library

The data in this folder is derived from the component libraries of
[Qucs-S](https://github.com/ra3xdh/qucs_s), distributed under the GNU General Public License,
version 2 or any later version. It is distributed here under GPL-3.0-or-later. Part
descriptions and model comments keep their author, source and manufacturer lines.

- Qucs-S revision: `f29648979cf1ef831a5837f669809576f14a67c6`
- Netlists written by Qucs-S 26.1.1

## Approved parts

The following parts have no stated license or origin of their own. The maintainer approved
including them on 2026-11-29 because Qucs-S, a GPL project, distributes them (plan of feature
010). If an owner objects, the part is excluded and the data generated again.

| Parts | Source file |
|-------|-------------|
| `TL071`, `MAX495`, `ad822`, `OP491`, `LF356` | `library/SpiceOpamp.lib` |
| `TIP140`, `TIP141`, `TIP142`, `TIP145`, `TIP146`, `TIP147` | `library/BJT_Darlington.lib`, `library/BJT_Darlington/DarlingtonTIP14X.cir` |

## Source files

- `library/BJT_Darlington.lib`
- `library/BJT_Darlington/DarlingtonTIP14X.cir`
- `library/BJT_Extended.lib`
- `library/Diodes.lib`
- `library/DiodesSchottky.lib`
- `library/Diodes_Extended.lib`
- `library/GeDiodes.lib`
- `library/LEDs.lib`
- `library/MOSFETs.lib`
- `library/NMOSFETs.lib`
- `library/OpAmp_140.lib`
- `library/OpAmp_544.lib`
- `library/PIN_Diodes.lib`
- `library/PMOSFETs.lib`
- `library/SpiceOpamp.lib`
- `library/Transistors.lib`
- `library/VDMOS.lib`
- `library/VDMOS_IR.lib`
- `library/Varactor.lib`
- `library/Varactor_RF.lib`
- `library/Z-Diodes.lib`

## Ideal transformer subcircuit

The subcircuit `rigel_xfmr` that RigelSpice writes into the netlist of a circuit with an ideal
transformer (`crates/rigelspice-core/src/netlist/magnetic.rs`) is translated from the Qucs-S library
file `library/spicelibrary/xfmr.cir` (Qucs-S, GPL-2.0-or-later). The symbols of the transformers,
mutual inductors, JFETs and transmission lines (`src/ui/canvas/symbols/magnetic.rs`) follow the Qucs-S
components `transformer`, `symtrafo`, `mutual`, `mutual2`, `jfet`, `tline` and `tline_4port`
(copyright (C) 2003 Michael Margraf and the Qucs-S authors).
