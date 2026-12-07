# Contract: Keyboard Shortcuts

Active when the schematic has the keyboard and no text field, text block or dialog has focus
(same rule as the existing schematic shortcuts). A key with a modifier is never a part key.

| Key | Action | Was |
|-----|--------|-----|
| `R` | attach a resistor | rotate |
| `C` | attach a capacitor; again: polarized capacitor | |
| `L` | attach an inductor | Node Label tool |
| `G` | attach a ground | |
| `D` | attach a diode; again: Zener, Schottky, LED | |
| `Q` | attach an NPN; again: PNP | |
| `M` | attach an N-MOS; again: P-MOS | mirror |
| `J` | attach an N-JFET; again: P-JFET | |
| `T` | transformer; again: symmetric, two mutual inductors, three | |
| `E` | voltage-controlled voltage source; again: voltage-controlled current source, current-controlled current source, current-controlled voltage source | |
| `S` | voltage-controlled switch; again: current-controlled switch | |
| `O` | op-amp | |
| `P` | voltmeter; again: ammeter | |
| `X` | SPICE library device; again: netlist file, generic device, XSPICE device | |
| `B` | behavioral voltage source; again: behavioral current source | |
| `V`, `I` | voltage or current source; again: AC, pulse, PWL, DC | |
| `N` | Node Label tool | `L` |
| `Ctrl+R` | rotate (the selection, or the attached part) | `R` or `Ctrl+R` |
| `Ctrl+M` | mirror | `M` |
| `W`, `F`, `Esc` | unchanged | |

Behavior: pressing a part key while another tool is active (wire, label, painting, a part) first
ends that tool without losing work, then attaches the part. A click places a copy and the part
stays attached; `Esc` returns to Select.

Where shown: tooltips of the panel items, the Edit menu, the manual's shortcut table, and the
status line while a part is attached.
