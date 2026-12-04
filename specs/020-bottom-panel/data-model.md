# Data Model

## Persisted settings (`Settings`)

| Field | Type | Default | Rule |
|-------|------|---------|------|
| `bottom_open` | bool | true | false means only the tab strip shows |
| `bottom_height` | f32 | 200 | at least 120; at most 60% of the window's free height, and leaving 260 above it (or the plot pane plus 120 when it is docked top or bottom) where the minimum allows |

Settings saved by 0.5.1 load with the defaults (`#[serde(default)]`).

## Session state

| Item | Content |
|------|---------|
| Selected tab | `Simulation` (default) or `Compiler`; not persisted |
| Live log | lines received from the running simulation; cleared when a run starts |
| Progress | latest progress text, only while running |

The log shown is the live log while running, otherwise `last_output.log`. A run that cannot start
clears `last_output`, so no stale log sits under a new failure.

## Run state (existing `RunState`)

```text
Idle ─┐
      ├─ start ─> Running ─> Succeeded | Failed(reason) | Stopped ─ start ─> Running
      └─ cannot generate netlist or start ─> Failed(reason)
```

Netlist generation errors set `Failed`, which they do not today.
