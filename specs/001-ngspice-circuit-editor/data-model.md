# Data Model: ngspice Circuit Editor

**Feature**: [spec.md](spec.md) | **Plan**: [plan.md](plan.md)

Unless noted, all types live in the `rigelspice-core` crate and have no GUI dependency. The names
are the intended Rust type names.

## Geometry

| Type | Fields | Notes |
|------|--------|-------|
| `GridPoint` | `x: i32`, `y: i32` | Integer grid coordinates. The canvas maps one grid unit to N screen pixels × zoom. Snapping is implicit because the model stores only grid points (FR-017). |
| `Orientation` | `rotation: Rotation` (`R0`, `R90`, `R180`, `R270`), `mirrored: bool` | Applied to symbol-local terminal offsets. |
| `Segment` | `a: GridPoint`, `b: GridPoint` | Invariant: horizontal or vertical (`a.x == b.x \|\| a.y == b.y`) and non-zero length. Enforced by `Segment::new` returning `Result`. |

## Document and schematic

### `Document`
| Field | Type | Rule |
|-------|------|------|
| `schematic` | `Schematic` | |
| `path` | `Option<PathBuf>` | `None` until the first save. Save with `None` behaves as Save As. |
| `dirty` | `bool` | Set by every committed edit, cleared on a successful save or open (FR-006, FR-032). |
| `history` | `History` | Undo and redo snapshots (R10). |

### `Schematic`
| Field | Type | Rule |
|-------|------|------|
| `title` | `String` | Netlist title line. Defaults to the file stem or `untitled`. |
| `components` | `Vec<Component>` | Designators are unique, case-insensitive. Ground symbols have none. |
| `wires` | `Vec<Wire>` | |
| `junctions` | `Vec<GridPoint>` | Explicit junction dots. They join crossing wires (FR-018). |
| `labels` | `Vec<NodeLabel>` | |
| `text_blocks` | `Vec<TextBlock>` | |

### `Component`
| Field | Type | Rule |
|-------|------|------|
| `id` | `ComponentId` (newtype `u64`) | Stable within a session. Used by the UI for selection. |
| `kind` | `ComponentKind` | |
| `designator` | `Option<Designator>` | `Some` for every kind except `Ground`. |
| `position` | `GridPoint` | Symbol origin. |
| `orientation` | `Orientation` | |
| `params` | `ComponentParams` | Matches `kind` (enforced by the enum). |

`ComponentKind` is a closed enum, so exhaustive matching applies (constitution IV):
`Resistor`, `Capacitor`, `Inductor`, `DcVoltageSource`, `AcVoltageSource`, `VoltageSwitch`,
`CurrentSwitch`, `Ground`.

`ComponentParams` is an enum with one variant per kind. Every field is a `Value` (R8) unless noted.
Defaults come from FR-010.

| Variant | Fields (default) | Terminals (local offsets, order = netlist order) |
|---------|------------------|----------------------------|
| `Resistor` | `r` (`1k`), `tc1` (empty), `tc2` (empty) | `p`, `n` |
| `Capacitor` | `c` (`1u`), `ic` (empty) | `p`, `n` |
| `Inductor` | `l` (`1m`), `ic` (empty) | `p`, `n` |
| `DcVoltageSource` | `dc` (`1`) | `p` (+), `n` (−) |
| `AcVoltageSource` | `dc` (`0`), `ac_mag` (`1`), `ac_phase` (`0`), `sin_offset` (`0`), `sin_ampl` (`1`), `sin_freq` (`1k`), `sin_delay` (`0`), `sin_damping` (`0`), `sin_phase` (`0`) | `p`, `n` |
| `VoltageSwitch` | `ron` (`1`), `roff` (`1meg`), `vt` (`0.5`), `vh` (`0`), `initial: SwitchState` (`Off`) | `p`, `n`, `cp`, `cn` |
| `CurrentSwitch` | `ron` (`1`), `roff` (`1meg`), `it` (`1m`), `ih` (`0`), `initial: SwitchState` (`Off`), `control: Value` (no default; required, validated as a `V…` designator by the popup) | `p`, `n` |
| `Ground` | none | `g` (always net `0`) |

Each variant exposes parameter metadata (key, label, description, required flag) for the popup
(FR-012).

### `Designator`
A newtype around `String`. It is validated so that the first character is the element letter of
its kind (`R`, `C`, `L`, `V`, `S`, `W`) and the rest is `[A-Za-z0-9_]+`. Automatic assignment uses
the lowest unused number for the prefix (FR-009). Uniqueness is checked against the schematic,
ignoring case (FR-015).

### `Value`
A newtype around the `String` exactly as typed. `numeric() -> Option<f64>` (R8). An empty value is
allowed only for optional parameters.

### `Wire`
`id: WireId`, `points: Vec<GridPoint>` (an orthogonal polyline; `Wire::new` validates every
segment and removes duplicate and collinear points; `segments()` returns them as `Segment`s).

### `NodeLabel`
`anchor: GridPoint`, `name: NodeName`. `NodeName` is validated as non-empty, free of whitespace,
`(`, `)`, `=` and `,`, and not `0` or `gnd`; use a ground symbol for ground.

### `TextBlock`
`id: TextBlockId`, `position: GridPoint`, `text: String` (verbatim, multi-line), `origin:
TextOrigin` (`User` or `Imported`).

## Connectivity (derived, never stored)

### `Netlist view`
| Type | Fields |
|------|--------|
| `Net` | `name: NodeName` or ground, `points: Vec<GridPoint>`, `terminals: Vec<(ComponentId, TerminalIndex)>` |
| `Connectivity` | `nets: Vec<Net>`, `terminal_net: HashMap<(ComponentId, TerminalIndex), NetIndex>` |

It is rebuilt from the `Schematic` on demand (R7). Pure function:
`Connectivity::build(&Schematic, reserved_names) -> Connectivity`. Label conflicts are reported in
`Connectivity::conflicts` as `LabelConflict { names, at }` instead of failing, so that saving
still works; strict netlist generation turns them into `GenerateError::ConflictingLabels`.
Labels with the same name (ignoring case) are connected.

## Pre-simulation checks

`check(&Schematic, &Connectivity) -> Vec<CheckWarning>`, where `CheckWarning` is an enum:
`NoGround`, `UnconnectedTerminal { designator, terminal }`, `NoAnalysis`,
`MissingSwitchControl { switch, control }`. The user can proceed past warnings (FR-030).
An analysis is detected by a case-insensitive line start of `.tran`, `.ac`, `.dc`, `.op`, `.noise`,
`.tf`, `.sens`, `.pz` or `.disto`, or by any of `tran`, `ac`, `dc`, `op`, `run` as a command inside
a `.control` block.

## Simulation

### `Simulator` trait (core, dependency inversion)
```text
fn start(&self, request: RunRequest) -> Result<Box<dyn RunHandle>, SimError>
```
`RunHandle`: `poll() -> RunStatus`, `cancel()`. See [contracts/simulator.md](contracts/simulator.md).

### `RunRequest`
`netlist: String` (generated text), `working_dir_hint: Option<PathBuf>` (the document folder, so
that relative `.include` paths resolve), `ngspice_path: Option<PathBuf>` (from `Settings`, read at
each Run so that a change in **Simulation → Settings…** applies to the next run, FR-041).

### `RunStatus` state machine
```text
Running ──(exit 0, raw parsed, no Error lines)──► Succeeded(Arc<RunOutput>)
   │──(exit ≠ 0 or Error line or raw invalid)──► Failed(Arc<RunOutput>, SimError)
   └──(cancel())──────────────────────────────► Stopped(Arc<RunOutput>)
```
Terminal states are final. Only one run may be `Running` per document; a second Run request is
refused (spec edge case).

`RunOutput`: `log: Vec<LogLine>` (stream `Stdout` or `Stderr`, text), `results: Option<ResultSet>`
(`Some` only in `Succeeded`), `duration: Duration`, `post_exit: Duration` (the time from the child's
exit to the terminal status, covering raw parsing, classification and cleanup; asserted
< 1 s for SC-005).

`SimError`: `NotFound { searched: Vec<PathBuf> }`, `Spawn(io::Error)`, `Exit { code: Option<i32> }`,
`ReportedErrors { lines }`, `RawFile(RawError)`, `Io(io::Error)`.

### `ResultSet`
`plots: Vec<PlotData>`, in raw file order.

`PlotData`: `name: String` (for example "Transient Analysis"), `analysis: AnalysisKind`
(`Transient`, `Ac`, `DcSweep`, `Op`, `Other(String)`, inferred from the plot name and the type of
the first vector), `scale: Vector` (the first variable), `vectors: Vec<Vector>`.

`Vector`: `name: String` (for example `v(out)`, `i(v1)`), `quantity: Quantity` (`Time`,
`Frequency`, `Voltage`, `Current`, `Other(String)`), `data: VectorData` (`Real(Vec<f64>)` or
`Complex(Vec<Complex64>)`, where `Complex64` is a small in-house `{re, im}` struct to avoid a
dependency).

## Plot view state (app crate)

| Type | Fields |
|------|--------|
| `PlotView` | `plot_index: usize`, `selected: Vec<String>` (vector names, kept across runs when present: FR-035 and scenario 4.6), `ac_mode: AcMode` (`MagDb`, `Phase`, `Both`), `x_cursors: [Option<f64>; 2]`, `y_cursors: [Option<f64>; 2]` |
| `CursorReadout` (core `measure`) | `x: f64`, `values: Vec<(String, Option<f64>)>`; `delta_x: Option<f64>`, `inv_delta_x: Option<f64>`, `delta_y: Option<f64>` |

## App settings (app crate, persisted with eframe storage)

`Settings`: `ngspice_path: Option<PathBuf>` (FR-041), `dock_side: DockSide` (`Top`, the
default, `Bottom`, `Left`, `Right`), `plot_size: f32`, `plot_visible: bool` (FR-034a).

## Import report

`ImportReport`: `placed_elements: usize`, `verbatim_lines: usize`, `notes: Vec<String>` (for
example "V3: PULSE source kept as text"). It is shown after opening a foreign netlist (FR-031a).
