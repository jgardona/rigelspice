# Data Model: Operating-Point Value Labels

No stored data changes; the file format is untouched.

## LabelStyle (new, in-memory, `src/ui/canvas/probe.rs`)

| Variant | Content | Drawn as |
|---------|---------|----------|
| `Named(String)` | signal name (or name and value for non-op; unchanged) | regular weight |
| `ValueOnly(String)` | value with unit, e.g. `5 V` | bold family |

`ProbeMarker.label: String` becomes `ProbeMarker.label: LabelStyle`.

## Rules

- `ValueOnly` is produced only when the shown plot is an operating point and the probe's signal
  has a row in `probed_operating_point_rows`.
- Value text formatting is the existing one (FR-005).
- The pending marker is always `Named`.
