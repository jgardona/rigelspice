# Data Model: File Components

## Component kinds

| Kind | Designator | Parameters |
|------|-----------|------------|
| SpiceLibraryDevice | `X` | `LibraryDevice` |
| SpiceNetlist | `X` | `NetlistBlock` |
| SpiceGeneric | `GD` | `GenericDevice` |
| XspiceGeneric | `A` | `XspiceDevice` |

## ExternalDefinition

| Field | Rule |
|-------|------|
| `source_path` | as chosen; relative to the circuit's folder when below it |
| `part` | name of the `.subckt`, or the file stem for a netlist block |
| `section` | `.lib` section, optional |
| `pins` | 1 or more, unique ignoring case |
| `lines` | validated: balanced blocks, nothing refused by R5, no file references |

## LibraryDevice

| Field | Rule |
|-------|------|
| `definition` | optional until a part is chosen |
| `params` | list of (name, value) |
| `symbol` | `Box` or a gallery symbol with as many terminals as the part has pins |
| `assignment` | for each symbol terminal one pin; every pin exactly once |

## NetlistBlock

`definition` (optional), whose pins are the chosen nodes: at least 1, never ground.

## GenericDevice

`pins` 1–64, `letter` A–Z, `model` and `params` single-line text, both optional.

## XspiceDevice

`ports`: parsed port list (balanced, not nested brackets; known types; at least one port);
`model`: a model name.

## GallerySymbol

`id` (the Qucs-S file name), `title`, `terminals` (grid offsets, in port order), drawing primitives.

## Netlist section

(wrapper name, definition lines, parameters). Equal definition and parameters share one section.
Wrapper names start with `rsx_` and are made unique against every name in the netlist.

## States of a device with a file

`Empty` → `Chosen` (copy held). At dialog opening a chosen device is `Same`, `Differs` or
`FileMissing`; only choosing again changes the copy. `Empty` stops simulation with a message.

A change that alters the terminals is one undo step; wires stay (FR-011).
