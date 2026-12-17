# Contract: The Bundled Library `models/`

```text
models/
├── README.md                 origin, licensing approval, ngspice version, date, totals
├── REPORT.csv                one row per source part (data-model.md)
├── Diodes/
│   ├── DIODE2.lib
│   └── …
├── Op-Amps/
│   ├── OpAmp_TI.lib
│   ├── OpAmp_TI (ltps).lib
│   └── …
├── Timers/timers.lib         holds LM555 (research R9)
└── … one folder per category of data-model.md that holds a part
```

## A bundled file

```text
* RigelSpice model library (feature 036): generated, do not edit.
* Source: KiCad SPICE Library, Models/uncategorized/Bordodynovs Electronics Lib/sub/timers.lib
* Source revision: 3d7c89f
* Verified: ngspice 47, 2026-12-17
* Compatibility mode: none
* Corrections: LM555: model PN: LPNP written as PNP
*
* ---- notice of the source file, unchanged ----
<the source file's leading comment lines>
* ----
<definitions, in source order>
```

- Line ends are `\n`; text is UTF-8 (sources read as Latin-1 are converted, feature 023 R4).
- Only `.subckt` … `.ends`, `.model`, `.param` and `.func` lines and comments are written; no
  `.control`, analyses, `.include` or `.lib` lines (FR-005).
- A part's definitions are written once even when several parts of the file use them.
- Read by the SPICE library device, every subcircuit in the file is listed and copies without an
  error; included whole by a netlist, the file loads in ngspice 47 with the mode of its name.

## REPORT.csv

Header `source,part,kind,outcome,category,mode,corrections,rule,reason`; RFC 4180 quoting; rows
sorted by `source` then `part`; `kind` is `subckt` or `model`; `outcome` is `bundled` or
`excluded`; `corrections` separated by `; `.
