# Research: Probe Tool

Each decision cites the code it rests on. Paths are relative to the repository root.

## R1: The unlabeled voltages are deleted from the results

- **Finding**: when a run succeeds, `app.rs` (`poll_run`) calls `UnlabeledNodes::remove_from`
  (`crates/rigelspice-core/src/signal/unlabeled.rs`). It deletes the unlabeled voltages and the
  internal currents from every `PlotData` and returns a `HiddenSignals` that keeps only their
  names and reasons. The data of those vectors is dropped. The spec's assumption that "the shown
  result already holds them" is therefore false: the data of the last run is gone for exactly the
  nets the user wants to probe.
- **Decision**: `remove_from` keeps the removed vectors, per plot, in the value it returns
  (`HiddenSignals` gains a store of withheld vectors). Nothing else changes for spec 011: the
  results the plot pane receives still lack them, and no consumer sees them.
- **Rationale**: it satisfies "work from the last run's data" with no new simulation, and it
  keeps every spec 011 behavior as it is. The vectors are moved, not copied, so memory does not
  grow: the data that was dropped is now held instead.
- **Alternatives**: (a) stop deleting and filter at every consumer: touches the list, math,
  export, measurements and the operating-point table, and risks regressing spec 011. (b) Run
  ngspice again when a probe is added: violates the user's decision that probing is instant and
  consistent with the shown run.
- **Consequence**: `HiddenSignals` can no longer derive `Eq` (it holds `f64` data); it keeps
  `PartialEq`. Callers that compare it are few (tests).

## R2: Which vectors a run holds

- **Finding**: `prepare_netlist` (`sim/ngspice.rs`) runs the circuit and `write`s every plot.
  Without a `.save` line, ngspice writes all node voltages and the branch currents of voltage
  sources, inductors and similar elements, as `i(v1)`. It does not write the current of a resistor
  or capacitor (`@r1[i]`) unless the netlist says `.save @r1[i]` or `.options savecurrents`. The
  test `saved_device_currents_inside_a_subcircuit_are_hidden` notes that ngspice-47 cannot write
  every analysis with `savecurrents`.
- **Decision**: a current probe looks the current up under the names `i(<element>)`,
  `<element>#branch` and `i(@<element>[i])`, ignoring case, in the shown plot and in the withheld
  vectors. When none exists it adds nothing and says so with the way out: *"The current of R1 is
  not in this result. ngspice saves the currents of sources and inductors; for R1, add
  `.save @r1[i]` in a text block and simulate again."*
- **Rationale**: it is honest to the user's rule that probing uses the last run's data, it does
  not change what is simulated, and the message is actionable. Writing `savecurrents` into every
  netlist would change every run and breaks some analyses.
- **Alternatives**: (a) add `.options savecurrents` for the user: rejected above. (b) Compute a
  resistor's current as ΔV/R from two voltages: works only for linear parts, and duplicates what
  the differential probe plus the **Math…** dialog already offer. Recorded as a possible follow-up.

## R3: Resolving a click to a signal name

- **Finding**: `Connectivity::net_of_point` and `terminal_net` (`connectivity.rs`) give the `Net`
  of a point or pin, with `name` (ground `0`, a label, or a generated `nNNN`) and `generated`.
  Ground is `is_ground`. The canvas already hit-tests wires, junctions, labels and components
  (`interaction.rs`, `hit_test`) and recognizes terminals (`terminal_at`).
- **Decision**: the signal of a voltage probe is `v(<net name>)`, lower-cased as ngspice writes it.
  A click resolves in this order: a terminal under the pointer gives its net; a wire, junction or
  label gives its net; a component body gives a current probe.
- **Rationale**: it reuses the existing hit test and connectivity, so there is no second idea of
  what a net is.

## R4: Generated names change when the circuit changes

- **Finding**: generated names (`n001`, …) come from `Connectivity::build` and can be renumbered by
  any edit that adds or merges a net. A probe made on the drawing after an edit could name a
  *different* net in the shown run than the one clicked, and the trace would be wrong without any
  sign of it.
- **Decision**: a probe is made only when the netlist generated from the drawing now equals the
  netlist that was simulated (`App::run_netlist`, which the app already keeps). Edits that do not
  change the netlist, such as moving things or editing a painting, do not block probing. When the
  two differ the click says: *"The circuit changed since the simulation. Simulate again to probe
  it."* Probes already made are kept (FR-013) and are re-resolved by their anchor after each run.
- **Rationale**: it is the strongest form of the user's "keep consistence", it is cheap, and it
  turns a silent wrong trace into a clear message. The spec's FR-011 is widened to say so (see
  the plan).
- **Alternatives**: keep the connectivity of the run and map clicks through it: needs the old
  geometry, which the document does not keep.

## R5: How a probed signal reaches the plot

- **Finding**: traces are built from a `PlotData` (`traces.rs::build_traces`), and math signals
  are evaluated with `Expression::evaluate(&PlotData)`. Both read vectors from the plot passed in.
  The **Math…** dialog and `Expression` refuse names found in `HiddenSignals` (spec 011, FR-011).
- **Decision**: the plot pane builds an *effective plot* for the shown plot: the results' plot plus
  the withheld vectors named by probes, appended once per run and per probe change and cached by
  the existing `generation`. Traces, measurements, cursors, export and math then read it unchanged.
  `HiddenSignals::reveal(name)` removes a probed name from the refusal set, so a math signal may
  use a probed voltage and nothing else that is hidden.
- **Rationale**: it needs no change in the trace, cursor or measurement code, it keeps spec 011
  intact for every other signal (FR-010), and it follows how math signals already work.
- **Alternatives**: a second kind of trace source in `build_traces`: duplicates the decimation
  and caching paths.

## R6: Differential probe as a math signal

- **Finding**: `MathSignal { name, expression }` lives in `PlotView::math` and is recalculated for
  every result (`plot_pane/math.rs`).
- **Decision**: a differential probe registers one `MathSignal` with the name `v(A) - v(B)` and
  the expression `v(A) - v(B)`, marked as owned by a probe so that the probe set removes it with
  the probe. It evaluates against the effective plot (R5), so unlabeled nets work. It appears in
  the **Math…** dialog like any math signal; deleting it there removes the probe.
- **Rationale**: it is what the user asked for ("using the existing math-signal machinery") and it
  inherits units, AC handling and export.

## R7: Marker colors and highlighting

- **Finding**: a displayed signal holds a `ColorSlot` in `Selection` (`signal/selection.rs`) and
  `palette::color(slot, dark_mode)` gives its color. The plot has no emphasis of a single trace
  today; the only grep hits for "highlight" are unrelated.
- **Decision**: the marker color is the color of the slot of its signal in the displayed
  selection, so it always matches the trace. A signal that is not displayed gives a neutral color.
  `PlotView` gains one field, the emphasized signal name, set by clicking a trace label or a
  legend entry, and read by the canvas; the canvas gives the plot the name of the probe under the
  pointer. The trace of the emphasized signal is drawn with a thicker stroke.
- **Rationale**: no second color table to keep in sync, and the neutral color is already needed by
  User Story 5.

## R8: Where probes live

- **Finding**: `Document` owns the schematic and the undo history; `is_dirty` follows edits.
  `App` owns the canvas, the plot view and the run state.
- **Decision**: a `ProbeSet` (core crate, plain data) lives in `App` beside the document, is
  cleared when a document is opened, created or closed, and is never given to `Document`, the file
  writer or the history. Anchors (a grid point for a net, a component id for a current) let the
  set drop a probe whose net or element no longer exists after each edit.
- **Rationale**: FR-012 and FR-015 follow from where it lives, with no special cases in the file
  or history code.

## R9: The Probe tool in the canvas

- **Finding**: tools are `Tool` variants (`interaction.rs`), keys are read there for `W` and `L`
  with no modifiers, the panel has `ToolKind::{Select, Wire, Label}` with icons (`icons.rs`), and
  each tool gives a status line (`interaction.rs`, near the "Label — click…" text). The canvas
  returns requests to the app through `CanvasOutput`, as it does for `open_params`.
- **Decision**: add `Tool::Probe { mode, pending }` and `ToolKind::Probe`, key `P` (free: no
  `Key::P` binding exists in `src`), an icon, a status line, and `CanvasOutput::probe_click`
  carrying the clicked point and whether `Shift` was held. The app resolves it, because it alone
  holds the results. The mode switch is a two-button control drawn over the canvas while the tool
  is active; the pending first click is kept in the tool.
- **Rationale**: the canvas stays free of results and simulation, as Principle VI wants.

## R10: Performance (Principle X)

- **Decision**: adding or removing a probe copies at most one withheld vector per probe, once, off
  the draw path, and the effective plot is cached by generation, so a frame costs what it costs
  now. Markers are drawn as a few shapes per probe. A release test measures the 95th percentile
  frame time with 40 displayed signals and 20 probes (SC-006), as the existing `plot_perf` and
  `zoom_performance` tests do.

## R11: Version and identity

- **Decision**: the change is a backward-compatible feature before 1.0.0, so the version goes from
  0.4.7 to 0.4.8 (Principle VII). The icon and the thumbnail are reviewed and need no change: a
  probe marker adds nothing the artwork depicts.
