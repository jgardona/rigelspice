# Data Model: prometheuscs Examples

Files only; no change to the circuit format or to application types.

## Example

A `.cir` file under `examples/`.

| Field | Where | Rule |
|-------|-------|------|
| path | folder and file name | unique; lower case, words joined by `-`; folder from the topic table of the [contract](contracts/examples.md) |
| title | circuit title and a text painting | not empty |
| description | text painting | says what it shows and which signals to look at |
| circuit | components, wires, labels | existing symbols only |
| analyses | one `.control` section | ends with `quit` |

The name of a new example comes from its title in the prometheuscs menu, so that it is
descriptive (FR-005); two examples never share a path.

## Source pin

`crates/rigelspice-core/tests/data/examples/sources.json`

| Field | Type | Meaning |
|-------|------|---------|
| `ported` | object: example path → source | the source of every example |
| `not_ported` | list of sources | every source with no example |

A source is `<path>.sch` (Qucs-S, relative to its `examples/ngspice` folder) or
`circuits/<name>.txt` (prometheuscs). The two parts together hold 109 Qucs-S and 374
prometheuscs sources, each exactly once.

## Index row

`examples/README.md`. *Ported*: category, file, description, analysis, source, differences.
*Not ported*: source, reason. Format in the [contract](contracts/examples.md).

## Checkpoint

`crates/rigelspice-core/tests/data/examples/checkpoints.json`, format unchanged: `example`,
`plot`, `signal`, `measure`, position where the measure needs one, `expected`, `origin`. For new
examples `origin` starts with `prometheuscs:` and names the element and the quantity read. The
tolerance of a checkpoint is 1% when the source circuit holds only resistors, capacitors,
inductors and independent sources, and 5% otherwise; the checkpoint states it in an optional
`tolerance` field, whose default stays 1%.

## States of a candidate

```text
candidate -> converted -> verified drawing (passes file, layout and simulation rules) -> ported
     \            \                  \
      +------------+------------------+--> not ported, with a reason
```
