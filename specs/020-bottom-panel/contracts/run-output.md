# Contract: reading output of a running simulation

Extends `specs/001-ngspice-circuit-editor/contracts/simulator.md`.

```rust
pub struct LogUpdate {
    pub lines: Vec<LogLine>,
    pub progress: Option<String>,
}

pub trait RunHandle: Send {
    fn read_output(&mut self) -> LogUpdate { LogUpdate::default() }
}
```

- Never blocks on the simulator.
- Each line is returned at most once, in order per stream.
- `progress` is the latest progress text so far, or `None`.
- Once the run is terminal, `RunOutput::log` is the complete log and replaces whatever was read;
  `read_output` may then return nothing.
- Progress text never appears in `lines` or in `RunOutput::log`.
