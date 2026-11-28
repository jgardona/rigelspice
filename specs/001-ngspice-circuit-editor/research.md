# Research: ngspice Circuit Editor

**Feature**: [spec.md](spec.md) | **Plan**: [plan.md](plan.md) | **Date**: 2026-11-27

The experiments below were run on the development machine with ngspice-47 and rustc 1.100.0.

## R1. GUI framework and versions

- **Decision**: `eframe` 0.37 (with the `persistence` feature) as the application shell, `egui` 0.37 as the
  immediate-mode UI, and `egui_plot` 0.38 for the plot pane. `cargo tree -i egui` confirms that all
  three resolve to a single `egui` 0.37.0.
- **Rationale**: the user requires egui. `eframe` is the official native shell for egui and provides
  window creation, the event loop, and key-value persistence. `egui_plot` is the maintained plotting
  crate for the same egui release.
- **Alternatives considered**: `egui` with a hand-assembled winit and renderer backend, rejected
  because it duplicates what `eframe` does. A hand-drawn plot widget, rejected because `egui_plot`
  already provides axes, zoom, pan, legends and line drawing. Cursors are layered on top of it (R9).

## R2. Docked plot pane (LTspice style)

- **Decision**: use egui's built-in panels. The plot lives in a resizable `TopBottomPanel` (top or
  bottom) or `SidePanel` (left or right), chosen from a `DockSide` enum, and the schematic canvas
  fills the `CentralPanel`. The dock side, the panel size and the visibility flag are stored in
  eframe persistence.
- **Rationale**: this meets FR-034a with no extra dependency. Only two panes exist, so a general
  docking framework is not needed.
- **Alternatives considered**: `egui_dock` (tabs and arbitrary splits), rejected as unnecessary for
  two fixed panes. It remains an option if more panes are added later.

## R3. Running ngspice

- **Decision**: write the netlist to a per-run temporary directory and run
  `ngspice -b -r <run>/result.raw <run>/circuit.cir` with `std::process::Command`. Capture stdout and
  stderr through pipes, each drained by its own thread. A supervisor thread polls `Child::try_wait`
  every 20 ms and checks an `AtomicBool` cancel flag. On cancel it calls `Child::kill` and reports
  `Stopped`. The UI polls a `std::sync::mpsc` receiver once per frame and requests a repaint while a
  run is active.
- **Findings** (experiments):
  - Without a `.control` block, `-b -r` writes every analysis to one raw file as consecutive plots.
    A netlist with `.tran` and `.ac` produced an "AC Analysis" plot (61 points) followed by a
    "Transient Analysis" plot (511 points).
  - With a user `.control` block, ngspice ignores `-r` and writes no raw file. Adding
    `write <path>` immediately before `.endc` produces the raw file, but only when `-r` is not
    also given: with both, ngspice-47 discards the written file (found during implementation).
    The adapter therefore passes `-r` only for netlists without a `.control` section.
  - **Revised after release testing**: with `-r`, ngspice-47 crashes (SIGSEGV, core dump) when
    a netlist error such as an unknown subcircuit interrupts parsing; without `-r` it exits
    cleanly with status 1. The adapter now never uses `-r`. Every netlist gets control commands
    that write all plots (`foreach … setplot … write`, with `appendwrite`) and `quit`, added in
    a new `.control` section when there is none. Errors printed as "simulation(s) aborted" or
    "Simulation interrupted" also count as failures, because the exit status is 0 in that case.
  - A netlist error (an unknown subcircuit) makes ngspice print `Error: …` lines and exit with
    status 1. A successful run exits with 0.
- **Consequence**: when the netlist contains a `.control … .endc` section, the runner injects
  `write <run>/result.raw` as the last line before `.endc`, and the plot shows whatever plots are
  current at that point. This is documented in [contracts/simulator.md](contracts/simulator.md).
  The file saved to disk is never modified; the injection happens only in the copy sent to
  ngspice.
- **Success rule**: a run succeeds only when the exit status is 0, no stderr line starts with
  `Error`, and the raw file parses. Otherwise it fails, and no results are published (FR-029).
- **Rationale**: batch mode with a raw file is the simplest documented ngspice interface, and the
  user requires a child process. Using std threads avoids pulling in an async runtime.
- **Alternatives considered**: shared-library ngspice (`libngspice`) through FFI, rejected because
  the user requires a child process and FFI would need `unsafe`. Interactive `ngspice -p` over a
  pipe, rejected because prompt parsing is fragile. `-o logfile` instead of pipes, rejected because
  pipes give the output without an extra file and deal with stdout and stderr separately.
- **Locating ngspice**: use `RunRequest.ngspice_path` (set in **Simulation → Settings…**) if set, otherwise search `PATH` for `ngspice`
  (`ngspice.exe` on Windows). If it is not found, the run fails with the `SimError::NotFound`
  error, which tells the user where to configure the path (FR-041).

## R4. Raw file reader

- **Decision**: write an in-house reader for the ngspice raw format, in both binary and ASCII forms,
  covering real and complex data and multiple plots per file. The header supplies `Title`, `Date`,
  `Plotname`, `Flags` (`real` or `complex`), `No. Variables`, `No. Points`, the
  `Variables:` table (index, name, type) and then `Binary:` or `Values:`. Binary values are
  little-endian `f64`. Complex values are stored as pairs (re, im) for every variable, including the
  independent one.
- **Rationale**: the format is small and well defined, and no maintained Rust crate covers it under
  a compatible license. Owning the code lets us test it against fixture files produced by ngspice-47
  and stored in the repository. The ASCII variant (`SPICE_ASCIIRAWFILE=1`) was confirmed to have the
  same header.
- **Alternatives considered**: parsing `print` output from stdout, rejected because it is lossy and
  depends on the number format.

## R5. File format: one netlist that also stores the drawing

- **Decision**: a saved document is a plain ngspice netlist. Drawing data is stored in comment lines
  that start with `*@rigel `, each followed by one compact JSON object. Electrical content comes from
  the netlist body; the annotations hold geometry only (placement, orientation, wires, labels,
  text block positions). Text block contents are enclosed by `*@rigel {"text_begin":…}` and
  `*@rigel {"text_end":…}` markers. The full grammar is in
  [contracts/file-format.md](contracts/file-format.md).
- **Rationale**: ngspice ignores `*` comment lines, so every saved file runs unchanged (SC-004).
  Because the netlist body is the source of truth for values, a value edited by hand outside
  RigelSpice is respected. A single loader path serves both RigelSpice files and foreign netlists
  (FR-031a): any element without an annotation is simply auto-placed. JSON per line keeps each
  annotation self-contained and lets future fields be added compatibly.
- **Alternatives considered**: a separate schematic file plus an exported netlist (like Qucs-S
  `.sch`), rejected because the spec requires the saved file itself to be a valid netlist. A single
  large JSON block in comments, rejected because one corrupt line would lose the whole layout.

## R6. Importing hand-written netlists

- **Decision**: a line reader handles the title line (first line), `*` comments, inline `;` and `$ `
  comments, `+` continuation lines, case-insensitive keywords and `.end`. Element lines are
  dispatched by first letter: `R`, `C`, `L`, `V` (DC-only → DC source; with `SIN(...)` and/or
  `AC` → AC source), `S` and `W` (their `.model … SW/CSW` lines are absorbed into switch
  parameters). Everything else (other elements, `V` with `PULSE`/`PWL`/`EXP`/`SFFM`/`AM`, `X`
  subcircuit calls, unknown models, directives, `.control` sections) is kept verbatim in an
  "imported" text block. Nodes `0` and `gnd` (case-insensitive) become ground. Every other original
  node becomes a node label with the same name, so that the verbatim lines stay consistent. The
  importer returns an `ImportReport` with counts of placed and verbatim lines (FR-031a). Grammar:
  [contracts/netlist-import.md](contracts/netlist-import.md).
- **Auto-placement**: components are laid out in a grid in netlist order, at a fixed pitch of
  12 × 10 grid units (widened from the planned 8 × 6 during implementation so that labels do not
  touch), wrapping after ⌈√n⌉ columns. Each terminal gets a short stub wire ending in a node
  label (or a ground symbol). The imported text block goes below the grid. This is deterministic,
  never overlaps, and is easy to verify (SC-010). Readability beyond that is not a goal (spec
  Assumptions).
- **Alternatives considered**: drawing real wires between terminals, rejected because routing is
  costly and error-prone for a first version. Force-directed placement, rejected because it is not
  deterministic and is hard to test.

## R7. Connectivity and node naming

- **Decision**: build nets with union-find over grid points. Terminal points, wire segment
  endpoints, explicit junction points and label anchors are unioned when they touch. A wire endpoint
  lying on the interior of another segment connects (T-junction). Crossing interiors never connect
  (FR-018). Ground symbols force their net to `0`. A labeled net takes the label's name; two
  different labels on one net is a check error. Unlabeled nets are named `n<k>` with
  three-digit padding, numbered by the smallest (y, x) point of the net so that names stay stable
  across saves. If a generated name collides with a node name used in a text block or a label, the
  next free number is used.
- **Rationale**: union-find is O(n α(n)), and fast enough for SC-009 on 200 components.

## R8. Engineering values

- **Decision**: a `Value` newtype keeps the user's text exactly as typed (FR-014) and offers
  `numeric()`, which parses ngspice syntax: optional sign, decimal or exponent, and a
  case-insensitive suffix (`f p n u m k meg g t`, with `mil` also accepted). Trailing letters after a
  suffix are ignored, as ngspice does (`1kOhm` = 1000). `numeric()` returns `None` for brace
  expressions. A separate formatter prints engineering notation with units for plot readouts.
- **Validation in the popup**: a value must be non-empty and must either parse numerically or be a
  balanced brace expression. A parameter reference may also be a bare identifier where ngspice
  allows it.

## R9. Plot, cursors and large data

- **Decision**: `egui_plot::Plot` renders the lines. Cursors are drawn as `VLine` and `HLine` items.
  Dragging is done by hit-testing the pointer against cursor screen positions, using
  `PlotResponse` and the plot transform, with the plot's own drag-pan disabled while a cursor is
  held. Measurement math (linear interpolation, ΔX, 1/ΔX, ΔY, out-of-range → `None`) lives in the
  core `measure` module and is unit tested. AC results are shown as 20·log10|v| (dB) and phase in
  degrees, against log10(f) with a custom tick formatter that labels in Hz. ΔX for a log axis is
  computed on the real frequencies (spec edge case).
- **Large data**: before drawing, each trace is decimated to min/max pairs per horizontal pixel
  column of the visible range. This keeps drawing proportional to the plot width rather than the
  number of points, which supports SC-006 at 1,000,000 points. Decimation is in core and unit
  tested (it must preserve extrema).

## R10. Undo and redo

- **Decision**: a snapshot history. Every committed edit pushes a clone of the `Schematic` onto an
  undo stack capped at 200 entries, and any new edit clears the redo stack. Continuous interactions
  such as a drag commit one snapshot when they finish.
- **Rationale**: a 200-component schematic clones in microseconds, and snapshots cannot get out of
  sync the way inverse commands can. Command objects can be introduced later if memory becomes a
  concern.

## R11. File dialogs

- **Decision**: `rfd` 0.18 with its default `xdg-portal` backend on Linux, hidden behind a
  `FileDialogs` trait in the app crate so that UI tests can inject a fake.
- **Rationale**: native dialogs are what desktop users expect. The portal backend avoids a GTK
  build dependency.
- **Alternatives considered**: `egui-file-dialog` (pure egui), which is acceptable but less native.
  It is kept as a fallback if portals are unavailable on a target system.

## R12. Testing strategy

- Core unit tests sit next to the code: units, geometry, connectivity, the netlist writer, the line
  reader, the importer, the raw reader, measure, decimation and history.
- Core integration tests in `crates/rigelspice-core/tests/`:
  - file save → load round-trip (SC-003)
  - importing fixture netlists (SC-010)
  - raw file fixtures (binary and ASCII, real and complex, multiple plots) generated by ngspice-47
    and committed under `tests/data/`
- ngspice end-to-end tests (SC-002, SC-007) live behind the cargo feature `ngspice-tests`. The
  quality gate runs `cargo test --all-features`, so they run on any gated commit and need ngspice on
  `PATH`. Without the feature, plain `cargo test` stays free of external processes. Expected values
  come from analytical solutions (for example, RC rise time 2.2·R·C) and from ngspice-47 runs of
  hand-written netlists, as recorded in each test.
- App integration tests in `tests/` use `egui_kittest` 0.37 to drive menus, the component bar, the
  parameter popup, the unsaved-changes dialog and the dock position, with a fake simulator and fake
  file dialogs injected.

## R13. Dependency licenses (constitution: License)

The dependency tree was resolved and checked with `cargo metadata` (436 packages):

- **Direct dependencies**: `eframe`, `egui`, `egui_plot`, `egui_kittest`, `serde` and `serde_json`
  are MIT OR Apache-2.0. `rfd` and `thiserror` are MIT OR Apache-2.0 or MIT. All are compatible with
  GPL-3.0-or-later.
- **Transitive dependencies under Apache-2.0 only** (pulled in by the eframe windowing and font
  stack): `winit`, `glutin`, `glutin_egl_sys`, `glutin_glx_sys`, `glutin_wgl_sys`,
  `accesskit_winit`, `ab_glyph`, `ab_glyph_rasterizer`, `owned_ttf_parser`, `gethostname`,
  `gl_generator`, `khronos_api`, `spirv`, `codespan-reporting` and `unicode-general-category`.
  Apache-2.0 is compatible with GPL-3.0 but not with GPL-2.0. There is no egui desktop stack without
  `winit`.
- **Resolution (2026-11-27)**: the maintainer moved the project to **GPL-3.0-or-later**
  (constitution 2.0.0), which makes every dependency above compatible.
- `self_cell` (Apache-2.0 OR GPL-2.0-only) and the ICU `Unicode-3.0` crates are compatible.
- **Follow-up**: add a `cargo-deny` license policy in a later feature to keep this checked
  automatically.
