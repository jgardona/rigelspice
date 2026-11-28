# Quickstart Validation Results

**Feature**: [spec.md](../spec.md) · **Guide**: [quickstart.md](../quickstart.md)
**Date**: 2026-11-27 · **Platform**: Linux (Fedora, KDE Plasma Wayland), ngspice-47, rustc 1.100.0

## How the scenarios were exercised

The manual scenarios could not be clicked through interactively from the implementation session.
A window launched from that shell received only its first frame from the compositor; a minimal
eframe probe app behaved the same way, so this is a property of that session, not of RigelSpice.

Instead, every scenario was covered by automated tests:

- headless UI tests with `egui_kittest`, which drive the real `RigelApp` with real input events
- end-to-end tests against ngspice-47

In addition, one offscreen render (egui_kittest with wgpu) of an imported circuit after a
simulation was inspected visually. It showed the symbols, node labels, the plot pane docked on
top with X1/X2 cursors, and a readout of v(out) = 632.1 mV at 1 ms, which matches the
analytical 1 − e⁻¹.

A hands-on pass of the 12 scenarios on a normal desktop session is still recommended. It is
listed as the open item below.

## Scenarios

- [x] 1 Draw and simulate: `tests/simulate.rs` (`placing_from_the_component_bar_creates_r1_at_the_click_point`, `drawing_a_wire_connects_two_terminals`, `f5_success_shows_status`) and `ngspice_e2e::rc_transient_matches_analytical_step_response`
- [x] 2 Parameters: `tests/param_dialog.rs` and `ngspice_e2e::param_from_text_block_is_used`
- [x] 3 Cursors, SC-007: `ngspice_e2e::rise_time_measured_with_cursors` (ΔX within 1 % of RC·ln 9) and `tests/dock_and_plot.rs::x_cursors_show_delta_readouts`
- [x] 4 Dock: `tests/dock_and_plot.rs::dock_right_is_persisted` and `settings::tests::persistence_across_restart`
- [x] 5 Save and reopen, SC-003 and SC-004: `tests/file_roundtrip.rs` and `ngspice_e2e::saved_files_run_in_plain_ngspice`
- [x] 6 Import, SC-010: `tests/import.rs::rc_with_diode` (3 placed, 3 kept as text), `ngspice_e2e::imported_fixtures_simulate_like_the_originals` and `tests/menus.rs::opening_a_foreign_netlist_shows_the_import_report`
- [x] 7 Switches: `tests/import.rs::switches_take_parameters_from_their_models` and `ngspice_e2e::every_kind_matches_hand_written_netlists`
- [x] 8 Errors, SC-008: `tests/simulate.rs::pre_run_warnings_can_be_overridden`, `failure_opens_the_output_log` and `ngspice_e2e::netlist_errors_fail_with_the_error_lines`
- [x] 9 Stop: `ngspice_e2e::cancel_stops_the_process` (the process is gone) and `tests/simulate.rs::second_run_is_refused_and_stop_cancels`
- [x] 10 Missing ngspice: `ngspice_e2e::missing_configured_path_then_path_search` and `tests/simulate.rs::settings_path_is_sent_with_the_next_run`
- [x] 11 Large data, SC-006: `performance::decimation_of_a_million_points_is_fast` (release build)
- [x] 12 Unsaved changes: `tests/menus.rs::unsaved_changes_dialog_on_new_open_and_exit`

## Open

- [ ] Hands-on run of scenarios 1–12 in an interactive desktop session. This includes
  drag-and-drop from the component bar, which no automated test covers.
