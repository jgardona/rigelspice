# Tasks: Voltmeter and Ammeter Probes

**Input**: [spec.md](spec.md), [plan.md](plan.md), [research.md](research.md),
[data-model.md](data-model.md), [contracts/](contracts/), [quickstart.md](quickstart.md)

**Tests**: required by constitution Principle V. Write each test task first and see it fail.

**Rules for every task**: all text in English; public items have `///` docs; no new dependency;
`../qucs_s` is read-only. Core is `crates/rigelspice-core/`. Limit heavy cargo runs with `-j 4`
(uncapped runs have exhausted memory). Do not commit unless the user asks.

## Phase 1: Setup

- [X] T001 Run `cargo test --all-features -j 4` on the untouched tree and note failures that already exist, so they are not attributed to this feature
- [X] T002 Set `version = "0.5.0"` in `[workspace.package]` of `Cargo.toml` and update `Cargo.lock` (research R10)

## Phase 2: Foundational (blocks all stories)

### Remove the Probe tool (research R9, FR-014)

- [X] T003 Delete the UI of the Probe tool: files `src/app/probing.rs`, `src/ui/canvas/probe.rs`, `tests/probe_tool.rs`, `tests/probe_perf.rs`; their fields and calls in `src/app.rs` (`probes`, `probe_results`, `probe_math`, `probe_seen`, `shown_results` becomes the last successful results, keeping any public accessor tests still need); `Tool::Probe`, `probe_markers`, `probe_note`, `probe_pending`, `probe_click`, `probe_cancel`, `resolve_probe`, the `P` key and hint in `src/ui/canvas/interaction.rs` and `src/ui/canvas/mod.rs`; `ToolKind::Probe` in `src/ui/component_bar.rs`; the `probe` icon in `src/ui/icons.rs`. First move the net-segment lookup (`net_segments` closure in `src/app/probing.rs`) and `neutral()` into a new `src/ui/canvas/meter.rs`
- [X] T004 Remove probed signals from the plot: `probed`, `probed_changes`, `set_probed`, `set_revealed` in `src/ui/plot_pane/view.rs`; probed grouping and sorting in `src/ui/plot_pane/signal_list.rs`; replace `probed_operating_point_rows` with `operating_point_rows` in `src/ui/plot_pane/mod.rs`. Keep `emphasized`, `list_hover`, `trace_color`. Adjust `tests/plot_view.rs`
- [X] T005 Remove probe support from core: delete `crates/rigelspice-core/src/signal/probe.rs` and `crates/rigelspice-core/tests/probe_ngspice.rs`; drop `SignalGroup::Probed` in `signal/listing.rs`; in `signal/unlabeled.rs` drop `withheld`, `revealed`, `set_revealed` so removed vectors are discarded (hidden reasons stay, as in spec 011); update `signal/mod.rs` and tests
- [X] T006 Gate: `cargo clippy --all-targets --all-features -j 4 -- -D warnings` and `cargo test --all-features -j 4` pass with the tool gone

### Meter components (data-model.md)

- [X] T007 Write unit tests in `crates/rigelspice-core/src/schematic/designator.rs` and `schematic/component/mod.rs`: automatic names are the lowest free `VM<n>` / `AM<n>`; "the designator starts with its prefix and is unique, ignoring case"; a DC source added after `VM1` is still `V1`; both kinds have no parameters and terminals `p` (-3, 2), `n` (3, 2)
- [X] T008 Add `Voltmeter` and `Ammeter` to `ComponentKind` (update `ALL`, display names) and `ComponentParams` in `crates/rigelspice-core/src/schematic/component/mod.rs`; make `Designator::new` / `next_free` and every caller handle the text prefixes `VM` and `AM` in `schematic/designator.rs` and `schematic/edit.rs` (including paste and rename validation); netlist order in `netlist/writer.rs` puts meters after the other elements of their letter
- [X] T009 Add the two kinds to every exhaustive match so the workspace compiles: `crates/rigelspice-core/src/{check.rs,connectivity.rs,netlist/layout.rs,netlist/writer.rs,document/format.rs}`, `src/ui/canvas/symbols/mod.rs`, `src/ui/param_dialog.rs`, `src/ui/component_bar.rs` (placeholders only where a later task fills them)
- [X] T010 Draw the symbol in `src/ui/canvas/symbols/mod.rs` per contracts/ui.md: circle with `V` or `A`; leads sideways then down to the pins; `+` beside pin `p`; meter name above the circle; empty value box under the circle, between the leads. Name, letter, `+` and value stay upright under every rotation and mirror, the box stays horizontal. Include the box in the bounds used by hit testing, `content_bounds` and image export. Theme colors only (FR-015). No parameter dialog on double click (skip like ground in `src/ui/canvas/interaction.rs`)
- [X] T011 Add **Voltmeter** and **Ammeter** buttons where **Probe** was in `src/ui/component_bar.rs`, placing the components, with icons after the spec image in `src/ui/icons.rs`; no shortcut. Update `tests/component_panel.rs` (buttons present, Probe absent, `P` does nothing)

### File format (research R8, contracts/netlist-and-file.md)

- [X] T012 Write tests in `crates/rigelspice-core/tests/file_roundtrip.rs`: a circuit with both meters (rotated, mirrored) saves with header version 5 and annotations `"k":"voltmeter"` / `"k":"ammeter"`; save → open → save is byte-identical; names, places and wiring are kept; a user element or label colliding with `VAM1`/`VM1` still round-trips; a placement without its element lines is dropped with a warning; files without meters keep today's version
- [X] T013 Implement netlist lines in `crates/rigelspice-core/src/netlist/writer.rs`: ammeter `VAM1 <p> <n> DC 0`; voltmeter `EVM1 VM1 0 <p> <n> 1` and `RVM1 <p> <n> 100meg`; element names and the output node are allocated with `NameAllocator` (suffix on clash). Add `Netlist::meters: Vec<MeterReading>` with `component`, `designator`, `raw_vector` (`v(vm1)`, `i(vam1)`) and `signal` (`v(vm1)`, `i(am1)`), lower case. Golden unit tests beside the code, citing `qucs/components/{iprobe,vprobe}.cpp`
- [X] T014 Implement version 5, the placement annotation (`"el"` when the element name differs from the default) and loading in `crates/rigelspice-core/src/document/format.rs`: build each meter from its placement and consume its element lines before `convert`, so they are not placed again or kept as text. Foreign netlist import does not detect meters. T012 passes

**Checkpoint**: meters can be placed, wired, saved and netlisted.

## Phase 3: User Story 1 - Voltmeter in op (P1) 🎯 MVP

**Goal**: the voltmeter's box shows the voltage in bold after `.op`.
**Independent Test**: quickstart steps 1 (voltmeter part), 2 and 3.

- [X] T015 [P] [US1] ngspice tests in `crates/rigelspice-core/tests/meter_ngspice.rs` (analytical values with tolerances, 100 MΩ loading included): divider reads 5 V; swapped pins read -5 V; both pins on one net read 0 V; two voltmeters on the same points give two vectors; AC phase of an RC output is correct
- [X] T016 [P] [US1] UI tests in `tests/meters.rs` (egui_kittest, helpers in `tests/common/mod.rs`): after op the box shows only value and unit; empty before a run, after a failed run, after an edit that changes the netlist, and when the shown plot is not op; moving a part keeps the value; unconnected pin gives an empty box
- [X] T017 [US1] Create `src/app/meters.rs`: from `Netlist::meters` of the run, the shown plot (the first op signal is the plot's `scale`) and the drawing, produce value text per meter with `format_engineering`; empty unless the shown plot is an operating point and the drawing still generates the run's netlist, and neither pin's net holds only that pin. Cache per (run, plot index, drawing change), never per frame (research R7). Verify the existing `UnconnectedTerminal` warning of `check.rs` names the meter in the run output
- [X] T018 [US1] Draw the values in `src/ui/canvas/meter.rs`, bold (`theme::bold_family`), horizontal, centered in the box and shortened to fit it (fewer digits, never clipped); pass them from `src/app.rs` through `CanvasState`; include them in image export

**Checkpoint**: MVP.

## Phase 4: User Story 2 - Ammeter in op (P1)

**Goal**: the ammeter's box shows the branch current.
**Independent Test**: quickstart step 1 (ammeter part).

- [X] T019 [P] [US2] Extend `crates/rigelspice-core/tests/meter_ngspice.rs`: 10 V over 2 kΩ reads 5 mA from `p` to `n`; reversed reads -5 mA; every other result equals the circuit without the ammeter within tolerance; the result holds `i(am1)` and not `i(vam1)`
- [X] T020 [US2] Rename each meter's `raw_vector` to its `signal` in `crates/rigelspice-core/src/sim/results.rs` (all plots, including a scale; ignoring case) with unit tests, and apply it in `poll_run` of `src/app.rs` before the unlabeled signals are removed
- [X] T021 [US2] Add ammeter cases to `tests/meters.rs`, including a current too long for the box, and fix `src/app/meters.rs` if needed

## Phase 5: User Story 3 - Selected meter glows (P2)

**Goal**: a click selects, a second click deselects; its wires glow.
**Independent Test**: spec User Story 3, with or without a result.

- [X] T022 [US3] Tests in `tests/meters.rs`: click selects and glows both nets and no other wire; second click clears; another meter takes over; empty click and `Esc` clear; drag, rubber band and Select All change nothing; two quick clicks count as two; deleting the active meter or opening another circuit clears it
- [X] T023 [US3] In `src/ui/canvas/interaction.rs` report a primary click on a meter (without drag, `Shift` excluded) and a click elsewhere or `Esc`, including clicks that egui reports as double; normal editor selection is unchanged (research R5)
- [X] T024 [US3] Keep `active_meter: Option<ComponentId>` (at most one) in `src/app.rs` / `src/app/meters.rs` following the transition table of data-model.md; draw the glow of the wire segments of the nets on both pins in `src/ui/canvas/meter.rs` (stroke 5, 45 % opacity, scaled with zoom as before) in the trace color, else the neutral color; give the meter symbol the same color; compute segments only when the drawing or active meter changes

## Phase 6: User Story 4 - Waveforms (P2)

**Goal**: meter clicks check and uncheck signals and bring traces to the front.
**Independent Test**: quickstart steps 4 to 7.

- [X] T025 [US4] First, in `tests/meters.rs`, confirm that the plot response of `egui_plot` 0.38 reports the legend item under the pointer (`hovered_plot_item`); if it does not, record in `research.md` R4 the fallback used (ids of legend entries in plot memory)
- [X] T026 [US4] Tests in `tests/meters.rs` for every row of the data-model.md transition table: first run leaves all meter signals listed and unchecked; click checks; second click unchecks; previous meter stays checked; clicking a checked inactive meter keeps it checked; unchecking the active meter in the list deselects; checking in the list does not select; checks survive a rerun; legend or list-row hover glows without changing selection or check
- [X] T027 [US4] In `src/ui/plot_pane/view.rs` skip meter signals when `on_new_results` picks the default signal (research R6); the view receives the meter signal names from `Netlist::meters`; remove checks of deleted meters
- [X] T028 [US4] Link in `src/app/meters.rs`: activate → `selected.show(signal)`; second click → `selected.hide(signal)`; list uncheck of the active signal (also by **Hide all** or **Only**) → no active meter; set `view.reset` as the signal list does
- [X] T029 [US4] Replace the `width * 2.5` emphasis with `Line::highlight(true)` (and the same for its marker points) in `src/ui/plot_pane/draw.rs` and `src/ui/plot_pane/spectrum_plot.rs`, matching AC trace names with `AcQuantity::strip` and the ` (right)` suffix (research R3)
- [X] T030 [US4] Legend hover and signal-list hover of a meter signal make its meter's wires glow while the pointer stays, in `src/ui/plot_pane/draw.rs`, `src/ui/plot_pane/view.rs` and `src/app/meters.rs`; a legend click keeps its present behavior

## Manual and Visual Identity (required)

- [X] T031 Write `docs/manual/meters.md` (place, wire, polarity, 100 MΩ, op values, clicks, signal list, legend, `.save` limit of research R2, saved with the file) with text alternatives; delete `docs/manual/probe.md` and `images/probe-*.png`
- [X] T032 Update Probe mentions in `docs/manual/{README,components,editing,shortcuts,plot-pane,troubleshooting,files}.md` and `README.md`; set the version statement in `docs/manual/README.md` to 0.5.0
- [X] T033 Replace the probe scenes in `tests/manual_screenshots.rs` with meter scenes (op values; selected meter after a transient), regenerate every screenshot that shows the component panel, and review them
- [X] T034 Review `assets/identity/` icon and thumbnail against the feature, change them only if inaccurate, record the outcome in `specs/018-meter-probes/plan.md`, and tell the maintainer to publish a changed `thumbnail.png`

## Polish

- [X] T035 Release frame-time test `tests/meter_performance.rs`: 20 meters, 40 traces of 1000 samples; selecting, hovering and moving meters keep the 95th percentile at most 16.7 ms (SC-005)
- [X] T036 Run the four gates of `specs/018-meter-probes/quickstart.md` with `-j 4`
- [ ] T037 Walk through `specs/018-meter-probes/quickstart.md` in the running application on both themes; report any step not verified

## Dependencies

- Phase 1 → Phase 2 (T003 → T004 → T005 → T006 → T007…T014) → stories.
- US1 and US3 need only Phase 2. US2 needs US1's `src/app/meters.rs`. US4 needs US3.
- Manual, identity and polish come last; T036 after all code.

## Parallel Opportunities

Few, because the exhaustive enums and `src/app.rs` are shared. T015 with T016, and T019 alongside
US1 UI work, are in separate files.

```text
Task: T015 crates/rigelspice-core/tests/meter_ngspice.rs
Task: T016 tests/meters.rs
```

## Implementation Strategy

MVP: Phases 1 to 3 (voltmeter op reading). It is not releasable alone, since the Probe tool is
gone and meters show no waveform selection yet; validate it, then add US2, US3, US4.
