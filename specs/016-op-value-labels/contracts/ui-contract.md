# UI Contract: Probe Marker Tag

| State | Tag text | Weight |
|-------|----------|--------|
| Op result, signal present | `<value> <unit>`, e.g. `5 V`, `-1.2 mA` | Bold |
| Op result, signal missing | signal name | Regular |
| Any other analysis | signal name (unchanged) | Regular |
| Pending first click | signal name | Regular |

The tag keeps its pill background, position, and zoom scaling. It never contains `=`, `v(`, `i(`
or a difference expression when bold. The tag's font weight is the only styling change.
