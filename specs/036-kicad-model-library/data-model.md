# Data Model: KiCad Model Library

The entities live in the maintainer tool (`crates/rigelspice-core/examples/kicad_library/`); the
core library is not changed (research R2). The application itself reads the bundled library only
as ordinary model files.

## Source part

One definition found in the source library.

| Field | Meaning |
|-------|---------|
| `source` | path of the source file, relative to the source library's `Models` folder |
| `name` | the part name as written |
| `shape` | `Subcircuit { pins, params }` or `Model { device_type }` |
| `definition` | the lines the part needs (R3): for a subcircuit, what `ModelFile::definition` copies; for a model, its `.model` line and the file's top-level `.param`/`.func` lines |
| `notice` | the comment lines at the top of the source file, up to its first definition |

Validation: a name that is empty or holds characters RigelSpice cannot write on an element line is
excluded with reason `unusable name` (R6).

## Category

A closed set, in this order; folder names are the labels.

| Category | Folder |
|----------|--------|
| Diodes | `Diodes` |
| Bipolar transistors | `Bipolar Transistors` |
| MOSFETs | `MOSFETs` |
| JFETs | `JFETs` |
| Op-amps | `Op-Amps` |
| Comparators | `Comparators` |
| Timers | `Timers` |
| Voltage regulators | `Voltage Regulators` |
| Optocouplers | `Optocouplers` |
| Digital logic | `Digital Logic` |
| Switches and thyristors | `Thyristors and Switches` |
| Other | `Other` |

Assignment follows R5. Each verification result also records the rule that chose the category.

## Correction

A closed set (FR-004):

| Correction | Example |
|------------|---------|
| `RemovedLabel(name)` | `mfg=OnSemi` removed from a `.model` line |
| `RenamedDevice(from, to)` | `LPNP` written as `PNP` |

## Verification result

| Field | Meaning |
|-------|---------|
| `part` | the source part (file and name) |
| `outcome` | `Bundled { category, mode, corrections }` or `Excluded { reason }` |
| `mode` | `None` (no compatibility mode) or one of the library modes `ltps`, `ps`, `lt`, `hs` (R4) |
| `rule` | how the category was chosen (R5) |

`Excluded.reason` is one of: `unsupported syntax` (with ngspice's first message), `needs a
definition from another file` (with its name), `fails to simulate` (with the message), `time limit`,
`unusable name`, `refused content` (the existing R5 safety rule of feature 023), `unknown model
type`, `duplicate within file`.

Transitions: a part is first `Pending`, then tried without a mode, then without and with
corrections in each mode (R4); the first pass makes it `Bundled`; otherwise it is `Excluded` with
the reason of the attempt without mode and without corrections.

## Bundled file

`models/<Category folder>/<source stem>[ (<mode>)].lib`

- holds the verified parts of one source file, of one category and one mode, in source order,
  each with the definitions it needs, a definition shared by several parts written once
- starts with a header: the source file path in the KiCad SPICE Library, its revision, the
  compatibility mode needed (or "none"), the corrections made, then the source file's own notice
  lines unchanged (FR-012, FR-013)
- a file name that would clash, because two source files have the same stem, gets the parent folder
  name added: `OpAmp_TI (TI).lib`

## Report

`models/REPORT.csv`, one row per source part, sorted by source file then name:
`source,part,kind,outcome,category,mode,corrections,rule,reason`.

`models/README.md` holds the notice (FR-014) and the totals per category, per mode and per reason.

## Relationships

Source file 1—n Source part; Source part 1—1 Verification result; Bundled file 1—n Bundled part;
Category 1—n Bundled file.
