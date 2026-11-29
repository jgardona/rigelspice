# Contract: Library Data and Generator

## Files

`crates/rigelspice-core/library/`:

- `<Library>.json`, one per offered Qucs-S library;
- `NOTICE.md`: license, Qucs-S revision, Qucs-S program version, source files;
- `EXCLUDED.md`: every library and every entry not offered, with one reason each.

## Format

```json
{
  "library": "Z-Diodes",
  "source": "library/Z-Diodes.lib",
  "parts": [
    {
      "name": "1N746",
      "symbol": "zener",
      "form": "subcircuit",
      "model": "Z_Diodes_1N746",
      "nodes": ["0", "k", "a"],
      "instance": "",
      "description": ["3.3V, 500mW Silicon", "Manufacturer: Motorola"],
      "definition": [".SUBCKT Z_Diodes_1N746 gnd _net0 _net1", "…", ".ENDS"]
    }
  ]
}
```

- `form`: `device` or `subcircuit`.
- `nodes`: `a k` (diodes), `c b e` (BJT), `d g s` (MOS), `inp inn out vp vn` (op-amp), in element
  line order; `0` is ground; a name may repeat (bulk tied to source).
- `correction` (optional, one string): the values corrected and the source of the right ones.
- Text is UTF-8; one array item per line; no trailing newlines.

## Rules checked by tests

| Rule | Check |
|------|-------|
| L1 | every file parses; unknown keys are errors |
| L2 | model names are unique ignoring case across all files |
| L3 | each definition has exactly one top-level `.model` or `.subckt`, named `model`, and no top-level `.end` or `.include` |
| L4 | `nodes` uses exactly the terminals of `symbol` |
| L5 | no definition refers to a file path |
| L6 | every library named in `EXCLUDED.md` or having a `.json` file is accounted for once |
| L7 | the parts approved in the plan keep their author and source comments |
| L8 | the parts of research R7, and no others, carry `correction`; their definitions hold the corrected values |

## Generator

```text
cargo run -p rigelspice-core --example model_library -- \
    --qucs-lib ../qucs_s/library --qucs-s <program> [--ngspice ngspice]
```

- Reads the Qucs-S folder; writes only into the repository and a temporary folder.
- Fails with a message naming the missing program or folder.
- Is deterministic: the same inputs give byte-identical output.
- Prints the offered and excluded counts per library.
