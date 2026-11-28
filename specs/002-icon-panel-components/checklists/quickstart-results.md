# Validation Results: Icon Component Panel and Extended ngspice Components

## Baseline (T001), 2026-11-28

Branch `feature/complete_right_panel` at `69bbd14`, before any source change. Rust 1.100.0,
ngspice 47.

| Gate | Result |
|------|--------|
| `cargo fmt --all --check` | pass |
| `cargo clippy --all-targets --all-features -- -D warnings` | pass |
| `cargo test --all-features` | pass (185 tests; 2 timing tests ignored in debug) |
| release performance tests | pass (2 tests) |

## Final validation (T093), 2026-11-28

Version `0.2.5`, uncommitted. Rust 1.100.0, ngspice 47.

### Automated gates

| Gate | Result |
|------|--------|
| `cargo fmt --all --check` | pass |
| `cargo clippy --all-targets --all-features -- -D warnings` | pass |
| `cargo test --all-features` | pass (286 tests; 2 timing tests ignored in debug) |
| release performance tests (SC-008, 200 components of every kind) | pass (2 tests) |
| `cargo test` with an `ngspice` on `PATH` that records calls and fails | pass (259 tests; never called) |

### Manual scenarios

No scenario was performed by hand in the running application. The table records what stands in
for each.

| Scenario | Status | Evidence |
|----------|--------|----------|
| M1 panel (SC-002) | **open: needs a person** | The panel was rendered offscreen in both themes and inspected; layout, highlight, tooltips, click, drag, keyboard and scrolling have UI tests. Whether a person names at least 30 of 33 icons is untested. |
| M2 four circuits (SC-005) | **open: needs a person** for the five-minute timing | Behavior checked once in ngspice: rectifier output 0 to 4.31 V from a 5 V peak; common emitter 13.2 dB and -179.9 degrees at 11 kHz; CMOS inverter 5 V and 0 V inverted; op-amp output -0.99989 V. |
| M3 controlled and behavioral sources | covered by tests | `behavioral_expressions_and_control_currents`, `shorted_control_pins_are_reported`, `missing_expression_nodes_are_reported`. Selecting `i(v_f1)` in the plot pane was not exercised. |
| M4 files | covered by tests | `controlled_sources_round_trip`, `version_1_files_load_unchanged`, `saved_files_with_every_kind_run_in_plain_ngspice`, import fixture tests |
| M5 popup | covered by tests | `tests/param_dialog.rs` |
| M6 parameter names | covered by tests | `parameter_names_in_*` runs and writer golden tests |

The scenario steps named in the checkpoint tasks T023, T049, T065, T083 and T089 were covered the
same way.

### Differences from the design documents

| Design | Built |
|--------|-------|
| `Expression` newtype for behavioral expressions | The expression is a `Value` marked `FieldKind::Expression`, checked by `validate::expression_error`, so that it shares the parameter metadata and popup with every other field |
| One `GainParams` and `SensedGainParams` | One struct per controlled source, so each field has its own label and description; `SensedParams<G>` for F and H |
| `element_line` | Renamed `component_lines`, returning element and definition lines |
| `ConvertOptions { foreign }` | Also carries the netlist's parameter names, placement hints and op-amp subcircuits |
