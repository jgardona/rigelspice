# Contract: Simulator Port and the ngspice Adapter

## Port (`rigelspice-core::sim`)

```text
trait Simulator: Send + Sync {
    fn start(&self, request: RunRequest) -> Result<Box<dyn RunHandle>, SimError>;
}
trait RunHandle: Send {
    fn poll(&mut self) -> RunStatus;   // non-blocking; returns Running until a terminal state
    fn cancel(&mut self);              // idempotent; leads to Stopped unless already terminal
}
```

Contract for every implementation (Liskov):

- `start` returns quickly and never blocks on the simulation itself.
- `poll` never blocks. Once it returns a terminal status (`Succeeded`, `Failed` or `Stopped`),
  every later call returns the same status.
- `results` is `Some` only in `Succeeded` (FR-029).
- `RunOutput.post_exit` measures the time from the simulator process's exit to the terminal status
  (SC-005: under 1 s for a 50-component circuit). A fake reports `Duration::ZERO`.
- Log lines are delivered in order per stream and are available in every terminal state
  (SC-008).
- Dropping a handle in the `Running` state cancels the run, so no orphan processes remain.

The app crate uses a `FakeSimulator` in its tests. The core crate provides `NgspiceSimulator`.

## ngspice adapter (`rigelspice-core::sim::ngspice`)

1. **Locate**: use `RunRequest.ngspice_path` when it is set, or search `PATH` for `ngspice`.
   The adapter keeps no path of its own, so every run sees the current setting. If nothing is found, return
   `SimError::NotFound { searched }`.
2. **Prepare**:
   - Create a unique run directory under the system temp directory.
   - Write `circuit.cir` with commands that write every plot to `<run>/result.raw` and `quit`:
     inserted before the last `.endc` (and before a final `quit`/`exit`) when the netlist has a
     `.control` section, otherwise added in a new `.control` section with `run` before `.end`.
     The internal `constants` plot is dropped from the results.
   - Set the working directory of the process to `RunRequest.working_dir_hint` when it is given, so
     that relative `.include` paths resolve.
3. **Spawn**: run `ngspice -b <run>/circuit.cir`. `-r` is never used: ngspice-47 crashes with
   SIGSEGV under `-r` when a netlist error interrupts parsing, with stdin set to null and
   stdout and stderr piped and drained by reader threads.
4. **Supervise**: poll `try_wait` every 20 ms. When the cancel flag is set, call `kill`, `wait`, and
   then report `Stopped`.
5. **Classify** on exit:
   - Exit 0, no line matching `^\s*Error` on either stream, and a raw file that parses → `Succeeded`.
   - Otherwise → `Failed`, with the first applicable reason: `Exit`, then `ReportedErrors`, then
     `RawFile`.
6. **Clean up**: remove the run directory after the raw file is parsed, in every terminal state.

## Raw file reader (`rigelspice-core::sim::rawfile`)

```text
fn read_raw(bytes: &[u8]) -> Result<ResultSet, RawError>
```

- It accepts one or more plots, each made of a header followed by `Binary:` or `Values:`.
- Flags `real` and `complex` are supported. `padded` is accepted; other flags are rejected with
  `RawError::UnsupportedFlag`.
- Binary data: little-endian `f64`, point-major. For a complex plot, every variable is (re, im).
- ASCII data: a point index followed by one value per variable, with complex values written as
  `re,im`.
- Errors: `Truncated { plot, expected_points }`, `BadHeader { line }`, `UnsupportedFlag`.
- Fixtures are generated with ngspice-47 and stored in `crates/rigelspice-core/tests/data/raw/`:
  transient (binary), AC (binary complex), DC sweep (ASCII), and a two-plot file.
