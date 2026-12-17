# Contract: Maintainer Tool `kicad_library`

A Cargo example of `rigelspice-core`, run by the maintainer; the build and the tests never run it.

```text
cargo run --release -p rigelspice-core --example kicad_library -- \
    --source ../../KiCad-Spice-Library [--ngspice ngspice] [--jobs 4] [--out models]
cargo run --release -p rigelspice-core --example kicad_library -- --check [--out models]
```

| Option | Meaning | Default |
|--------|---------|---------|
| `--source` | the KiCad SPICE Library clone (the folder holding `Models/`) | required to generate |
| `--ngspice` | the ngspice program | `ngspice` from `PATH` |
| `--jobs` | parallel ngspice runs | 4 |
| `--out` | the bundled library folder | `models` |
| `--timeout` | seconds per ngspice run (FR-007) | 20 |
| `--check` | check every bundled part again instead of generating (SC-001) | off |

## Generating

1. Refuses to start, writing nothing, when `--source` has no `Models/` folder, or ngspice is not
   found, or `ngspice --version` is not version 47 (the message names what is missing).
2. Lists every source part (data-model.md), checks it (research R3, R4), sorts it (R5).
3. Writes into a new temporary folder beside `--out`, then replaces `--out` with it, so a failed
   run leaves the previous library intact.
4. Writes `REPORT.csv` and `README.md` (data-model.md).
5. Prints totals: parts, bundled, excluded by reason, bundled by category and by mode, duration.

The exit status is 0 when the run completed, whatever the number of excluded parts.

Determinism (FR-008): the same source and the same ngspice give byte-identical output; parallel
results are collected and sorted before writing.

Exclusion list: `crates/rigelspice-core/examples/kicad_library/excluded.txt`, one source path or
`path:part` per line with a reason after `#`; listed parts are reported as `excluded by maintainer`.

## Checking

Reads every bundled file with `ModelFile`, runs the test circuit of each part with the mode its file
name states, and checks that each file included whole loads. Prints every failure; exits 1 if there
is one.
