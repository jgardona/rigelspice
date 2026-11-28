# Validation Results: Oscilloscope and Measurement Tools

## Baseline (T001), 2026-11-28

Branch `feature/enhance-osciloscope-measure-tools` at `79b6504`, before any source change.
Rust 1.100.0, ngspice 47.

| Gate | Result |
|------|--------|
| `cargo fmt --all --check` | pass |
| `cargo clippy --all-targets --all-features -- -D warnings` | pass |
| `cargo test --all-features` | pass (286 tests; 2 timing tests ignored in debug) |
| release performance tests | pass (2 tests) |

## Defect fixes (T003 to T010), 2026-11-28

Version `0.2.5`, uncommitted.

### Failing tests before each fix

| Test | Result before the fix |
|------|-----------------------|
| `y_cursors_use_the_axis_units_not_the_first_trace_unit` | Y1 read `500 mA`, expected `500 mV` |
| `steep_edges_have_even_brightness` (SC-001) | 75 % peak coverage variation at scale 1.0 (limit 20 %) |
| `noise_is_drawn_to_its_true_extent` (SC-003) | columns off at every scale and sample count, up to 24 px missing and 48 px excess |

With band mode off but the line left at 1.5 points, SC-001 still failed (25 % at scale 1.0), so
both parts of the drawing fix are needed.

### Gates after the fixes

| Gate | Result |
|------|--------|
| `cargo fmt --all --check` | pass |
| `cargo clippy --all-targets --all-features -- -D warnings` | pass |
| `cargo test --all-features` | pass (292 tests, including 2 render tests; 2 timing tests ignored in debug) |
| release performance tests | pass (2 tests) |

### Quickstart cases

| Case | Status | Evidence |
|------|--------|----------|
| 1 rectifier edges (SC-001) | **open: needs a person** for the screen capture | Render tests at scales 1.0 and 2.0; the plot pane rendered offscreen from an ngspice-47 run of the reported circuit was inspected and shows even edges |
| 3 Y cursor units | **open: needs a person** | Unit tests of the readout and of cursor removal; not exercised in the running application |

## Preparation (T011 to T020), 2026-11-28

Version `0.2.5`, uncommitted.

| Test | Result before the fix |
|------|-----------------------|
| `a_descending_sweep_stays_complete_when_zoomed` | zoomed to 3..4 V, the trace was reduced to 1 point at 0 V |

All gates pass: 306 tests with all features (2 timing tests ignored in debug) and the 2 release
performance tests.

## User Story 1 (T021 to T030), 2026-11-28

Version `0.2.5`, uncommitted. All tests were written first and failed to build against the missing
items.

| Gate | Result |
|------|--------|
| `cargo fmt --all --check` | pass |
| `cargo clippy --all-targets --all-features -- -D warnings` | pass |
| `cargo test --all-features` | pass (315 tests, including 3 render tests; 2 timing tests ignored in debug) |
| `cargo test` | pass (285 tests; 2 timing tests ignored in debug) |
| release performance tests | pass (2 tests) |

The SC-002 test was checked against a deliberately broken reduction (every k-th sample): it failed.

| Case | Status | Evidence |
|------|--------|----------|
| 1 rectifier edges (SC-001) | **open: needs a person** for the screen capture | Render tests at scales 1.0 and 2.0 |
| 2 sample markers | **open: needs a person** | Marker selection and menu tests; an offscreen render of the ngspice-47 rectifier showed markers when zoomed to 100 µs and none in the full view |
| 14 descending sweep | **open: needs a person** | Unit tests; an offscreen render of an ngspice-47 sweep from 5 V to 0 V over two sources, zoomed to 3..4 V, showed three complete lines |
| SC-006 responsiveness with 1 000 000 samples | not yet measured | `tests/plot_perf.rs` belongs to T066 |

### Differences from the design documents

| Design | Built |
|--------|-------|
| `ascending_runs` (T013, research R3) | `monotonic_runs`: splitting only into ascending runs would break a downward sweep over two sources into single points |

## User Stories 2 to 4 (T031 to T053), 2026-11-28

Version `0.2.5`, uncommitted. In each story the tests were written first and failed.

| Gate | Result |
|------|--------|
| `cargo fmt --all --check` | pass |
| `cargo clippy --all-targets --all-features -- -D warnings` | pass |
| `cargo test --all-features` | pass (363 tests; 3 timing tests ignored in debug) |
| `cargo test` | pass (330 tests; 3 timing tests ignored in debug) |
| release performance tests | pass (3 tests, including amplitude and timing of 1 000 000 samples under 30 ms) |

| Case | Status | Evidence |
|------|--------|----------|
| 4 sine, 5 pulse, 6 RC step | **open: needs a person** | ngspice-47 end-to-end tests within the tolerances of SC-004 |
| 7 peak to peak | **open: needs a person** | `jumping_between_peaks_measures_one_period` |
| SC-005 two actions | **open: needs a person** for the timing | `frequency_and_rms_are_read_in_two_actions` |
| SC-006 responsiveness of the whole application | not yet measured | `tests/plot_perf.rs` belongs to T066 |

### Found and fixed on the way

A fast cursor drag could miss the cursor and pan the plot: the pointer position at the time the
drag was recognized was used instead of the position of the press. This predates the feature
(`a fast drag` step of `snapping_to_samples_rests_the_cursor_on_them`).

### Differences from the design documents

| Design | Built |
|--------|-------|
| Cursor controls listed in the readout panel | Inside a folded **Snap cursors** section, so that they do not push the values out of sight (contract updated) |
| One readout column | Cursors and measurements in two columns when there is room, so that measurements stay visible (contract updated) |

## User Stories 5 and 6 (T054 to T070), 2026-11-28

Version `0.2.5`, uncommitted. In each story the tests were written first and failed, except the
speed test of T066, which measures rather than specifies new behavior.

| Gate | Result |
|------|--------|
| `cargo fmt --all --check` | pass |
| `cargo clippy --all-targets --all-features -- -D warnings` | pass |
| `cargo test --all-features` | pass (400 tests; 4 timing tests ignored in debug) |
| `cargo test` | pass (364 tests; 4 timing tests ignored in debug) |
| release performance tests, core | pass (3 tests) |
| release performance test, plot (SC-006: 1 000 000 samples, each frame under 100 ms) | pass |

| Case | Status | Evidence |
|------|--------|----------|
| 8 RLC step, 9 RC low-pass | **open: needs a person** | ngspice-47 end-to-end tests within the tolerances of SC-004 |
| 10 stacked plots and axis zoom | **open: needs a person** | `tests/plot_view.rs`; an offscreen render of the stacked ngspice-47 rectifier was inspected |
| 15 responsiveness | covered by the release test | `panning_zooming_and_dragging_cursors_stay_under_100_ms`; frame time includes tessellation, not the GPU |

### Found and fixed on the way

| Problem | Test |
|---------|------|
| When the readout area appeared, the view collapsed to the first samples and crept back (also in `79b6504`): automatic bounds and reduced points shrank each other | `showing_the_readout_beside_the_plot_keeps_the_whole_result_in_view` |
| The zoom was lost when the readout area appeared, because the plot's identity followed the layout | `the_zoom_is_kept_when_the_readout_appears_and_goes` |
| Stacked plot areas of different widths when axis labels differed in length | `stacked_plot_areas_line_up_whatever_their_axis_labels` |

### Differences from the design documents

| Design | Built |
|--------|-------|
| Readout beside the plot when the pane is more than 2.5 times as wide as the readout | Beside the plot whenever the plot keeps 400 points: long reasons otherwise pushed measurements into a few lines below the plot (contract updated) |

## Sweep axis label (FR-025a), 2026-11-28

Added on request. The axis of a DC sweep read `v(v-sweep) (V)`; it now reads, for example,
`V1 sweep (V)`. Sweep names checked against ngspice-47: `v(v-sweep)`, `i(i-sweep)`, `res-sweep`,
`temp-sweep`. Tests written first: `what_the_dc_lines_sweep`,
`a_sweep_axis_is_named_after_what_is_swept`, `the_sweep_axis_names_the_source_of_the_dc_line`.

`cargo clippy --all-targets --all-features -- -D warnings` and `cargo test --all-features` pass
(404 tests; 4 timing tests ignored in debug).

A cut-off right axis label was also reported. It does not happen: in the application the label
ends inside the visible area with the plot docked top, bottom, left or right. The screenshot was
cropped there, and an earlier offscreen reproduction was an effect of the bare test window.

## User Stories 7 to 9 and polish (T071 to T095, T097), 2026-11-28

On top of commit `2a1d489`; version `0.2.5`. In each story the tests were written first and failed.

### Final gates (T097)

| Gate | Result |
|------|--------|
| `cargo fmt --all --check` | pass |
| `cargo clippy --all-targets --all-features -- -D warnings` | pass |
| `cargo test --all-features` | pass (455 tests; 5 timing tests ignored in debug) |
| `cargo test` | pass (419 tests; 5 timing tests ignored in debug) |
| release performance tests, core (including SC-007) | pass (4 tests) |
| release performance test, plot (SC-006) | pass |

### The quickstart circuits in the application, headless

A scratch program, not part of the repository, opened each netlist in the application, ran it with
ngspice 47 and read the results from the drawn frame. It does not replace T096.

| Case | Read |
|------|------|
| 3 Y cursor units | 500 mV left, 500 µA right; cursor removed when the voltage was hidden |
| 4 sine | peak-to-peak 2 V, RMS 707.1 mV, 1 kHz |
| 5 pulse | duty cycle 25 % |
| 6 RC step | rise time 219.7 µs |
| 7 peak to peak | ΔX 1 ms |
| 8 RLC step | overshoot 72.93 %, settling time 3.838 ms |
| 9 RC low-pass | upper cutoff 1.592 kHz, lower cutoff not available |
| 10 stacked plots | two plots |
| 11 math signal | 629.4 mV at the peak, the same after a new run |
| 12 spectrum | 0.00 dB at 1 kHz, -20.00 dB at 5 kHz |
| 13 export | 10 008 rows for 10 008 samples; PNG written; unwritable path reported by name |
| 14 descending sweep | 3.5 V read at 3.5 V when zoomed; axis `V1 sweep (V)` |

### Found and fixed on the way

| Problem | Test |
|---------|------|
| An exported image contained the open **Export** menu | `the_image_is_the_plot_area_of_the_screen` |
| After a failed export the status bar still reported an earlier success | `a_failed_export_does_not_keep_the_message_of_an_earlier_success` |

### Differences from the design documents

| Design | Built |
|--------|-------|
| A synthetic screenshot passed to the image handler (T086) | The test harness delivers real screenshots, so the export is tested end to end; exact cropping is a unit test of `write_png` |
| `Unit::mul` and `Unit::div` (T012) | `Unit::dimension` and `from_dimension`: expressions keep exponents, so that an unknown unit stays unknown |
| Shortest text for numbers (export contract) | Shortest digits, as plain decimals for ordinary sizes (contract updated) |

### Still open (T096)

| Check | Why it needs a person |
|-------|-----------------------|
| SC-001 on a real screen capture at 100 % and 200 % | the pixel tests render offscreen |
| Quickstart cases 1, 2 and 15 by hand | look and feel in the running application |
| One image export with the native file dialog | the tests use a scripted dialog |
| SC-005 timing by a user | a human measure |

### Known limits

- The spectrum's highest frequency can exceed half the simulator's sampling rate; small
  components there (about -120 dB in the rectifier) come from resampling.
- `cargo doc` reports two warnings, one of them from before this feature.

## Math dialog size and instructions, 2026-11-28

Reported in the running application: the dialog was so small that its fields held a few
characters (the name field was 40 points wide). The UI tests filled the fields directly and did
not check their size. The dialog is now 440 points wide, explains what a math signal is, inserts
signal names with a click and shows operators and examples.

Tests written first: `the_math_dialog_is_wide_enough_to_write_in`,
`the_math_dialog_says_how_to_use_it`, `signals_are_inserted_into_the_expression_with_a_click`
(these three failed) and `the_math_dialog_fits_the_smallest_window`.

`cargo clippy --all-targets --all-features -- -D warnings` and `cargo test --all-features` pass
(459 tests; 5 timing tests ignored in debug). In the application with ngspice 47, headless, the
expression and name were typed with keyboard events and the signal was added and plotted.
