# Contract: The Examples Folder

Entities are defined in the [data model](../data-model.md). The circuit file format is unchanged
([file format](../../001-ngspice-circuit-editor/contracts/file-format.md),
[paintings](../../007-paintings-panel/contracts/file-format.md)).

## Layout

```text
examples/
├── README.md                      # the index
├── b-sources/*.cir
├── devices/*.cir
├── general-electronics/*.cir
│   ├── active-filters/*.cir
│   ├── audio-amplifiers/*.cir
│   └── waveform-generation/*.cir
├── ngspice-features/*.cir
├── power-electronics/*.cir
└── rf/<group>/*.cir
```

Nothing else is stored under `examples/`.

## Example file rules

| # | Rule | Checked by |
|---|------|-----------|
| E1 | Loads with no warnings and no import report, and has at least one component and one wire | core tests |
| E2 | Saving the loaded circuit gives the committed file, byte for byte | core tests |
| E3 | The pre-run check reports no warning | core tests |
| E4 | A text painting names the source as `Source: Qucs-S examples/ngspice/<path>`, writing each underscore as `_{_}`, since a single one starts a subscript | core tests |
| E5 | At least one other text painting holds the title and description | core tests, review |
| E6 | Exactly one `.control` … `.endc` section, in one text block, ending with `quit` | core tests |
| E7 | The control section has no `write`, `wrdata`, `destroy all`, `reset`, `shell` or `>` redirection | core tests |
| E8 | No `.include`, `.lib` or absolute path anywhere in the file | core tests |
| E9 | No text block line is longer than 90 characters | core tests |
| E10 | Printable ASCII only outside paintings (English text) | core tests |
| E11 | No component box overlaps another component box or a text block or text painting | layout test, review |
| E12 | Runs through the RigelSpice simulator adapter successfully within 30 s | ngspice tests |
| E13 | `ngspice -b <file>` exits 0 | ngspice tests |
| E14 | The messages of both runs hold no error line, `no such …` or aborted analysis | ngspice tests |
| E15 | Its checkpoints pass | ngspice tests |

## Plot rules

- Nodes named in the description carry node labels with the original names.
- A parameter sweep gives one plot with one signal per step, named `<quantity>_<value>`
  (a decimal point is written `p`: `ic_16p25`), and a plot name that begins with the analysis name.
- The first plot holds the main result.

## Index format

`examples/README.md` holds, in this order:

1. A title and one paragraph on opening and running an example.
2. `## License`: GPL-2.0-or-later notice of the Qucs-S examples, credit to the Qucs-S authors.
3. `## Ported`: a table.

   | Category | File | Description | Analysis | Source | Differences |
   |----------|------|-------------|----------|--------|-------------|

   `File` is a relative link to the example. `Differences` is `None` or states every intentional
   difference (FR-007).
4. `## Not ported`: a table.

   | Source | Reason |
   |--------|--------|

   `Reason` begins with one of:

   - `Missing part:` followed by the parts (library component, subcircuit, S-parameter port, …)
   - `No simulation:`
   - `Does not simulate:`
   - `License:`

## Index rules

| # | Rule |
|---|------|
| I1 | Every `.cir` file under `examples/` has exactly one Ported row, and every row's file exists |
| I2 | Ported and Not ported rows together hold 109 different sources |
| I3 | A row's source equals the source named in its file (E4) |
| I4 | Every Not ported reason begins with one of the four prefixes |
| I5 | Every example has at least one checkpoint, and every checkpoint names an existing example |
