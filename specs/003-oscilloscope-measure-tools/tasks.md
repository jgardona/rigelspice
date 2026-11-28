---

description: "Task list for the oscilloscope and measurement tools"
---

# Tasks: Oscilloscope and Measurement Tools

**Input**: Design documents in `specs/003-oscilloscope-measure-tools/`

**Prerequisites**: [plan.md](plan.md), [spec.md](spec.md), [research.md](research.md),
[data-model.md](data-model.md), [contracts/](contracts/), [quickstart.md](quickstart.md)

**Tests**: required. Constitution V demands automated tests with every behavior change, and a
failing regression test for every bug fix. In each phase, write the test tasks first and confirm
they fail (a missing item that stops compilation counts as failing).

**Organization**: tasks are grouped by user story. Setup, the early defect fixes, the shared
preparation and the polish phase carry no story label.

## Format: `[ID] [P?] [Story?] Description`

- **[P]**: touches different files from the other open tasks of its group and depends on none of them
- **[US1]–[US9]**: user story from [spec.md](spec.md)

## Conventions for every task

- **Gates**, run from the repository root:
  `cargo fmt --all --check`,
  `cargo clippy --all-targets --all-features -- -D warnings`,
  `cargo test --all-features`,
  `cargo test --release -p rigelspice-core --test performance -- --include-ignored`.
  From T066 on, also `cargo test --release --test plot_perf -- --include-ignored`.
- **Compile checkpoints**: the workspace must build and pass the gates at each phase checkpoint.
- **Versions and commits**: commit only when the maintainer asks. Every commit increments the
  patch number of `version` under `[workspace.package]` in `Cargo.toml` and updates `Cargo.lock`.
- A task that creates a module also registers it in the parent `mod.rs` or `lib.rs`.
- Unit tests go in `#[cfg(test)]` modules beside the code. Every numeric expectation records its
  source (analytical, or ngspice-47) and its tolerance.
- Public items need `///` documentation. No `unwrap`, `expect` or `panic!` on caller-triggered
  conditions in library code. No new dependency other than `png` (T091).
- Paths under `src/ui/plot_pane/` exist from T016 on. Before that the code is in
  `src/ui/plot_pane.rs`.
- Cursor readouts, measurements, spectra and exports use all samples, never the reduced drawing
  points (FR-006).

---

## Phase 1: Setup

**Purpose**: a known-good baseline and the means to test pixels

- [X] T001 Confirm the working branch is `feature/enhance-osciloscope-measure-tools`, run all gates before changing code, and record the baseline result, with any failure, in `specs/003-oscilloscope-measure-tools/checklists/quickstart-results.md`
- [X] T002 In `Cargo.toml` add `[features]` with `render-tests = []` (comment: pixel tests, need a graphics adapter) and change the dev-dependency to `egui_kittest = { version = "0.37", features = ["wgpu"] }`; update `Cargo.lock`; confirm `cargo test --all-features` still passes

---

## Phase 2: Defect fixes that ship first

**Goal**: Y cursor units are right (FR-007, FR-007a, FR-007b, research R4) and the waveform is
drawn evenly and accurately (FR-001, SC-001, SC-003, research R1). Each fix can ship alone.

**Independent Test**: quickstart cases 1 and 3.

### Y cursor unit

- [X] T003 Add failing tests to the test module of `src/ui/plot_pane.rs`: (a) a transient result whose `vectors` list `i(v1)` before `v(out)`, both selected, `cached_traces` called, `place_y(0, 0.5)` and `place_y(1, 0.75)`: readout `Y1`, `Y2`, `ΔY` end in `V`, and `Y1 right`, `Y2 right`, `ΔY right` end in `A` with the values given by the right-axis map; (b) a result with `v(out)`, `i(v1)` and a vector of `Quantity::Other`: the right-axis units are `A` and no unit, its label is `A, no unit (right axis)`, and the `right` readouts carry no unit; (c) with a Y cursor placed, deselecting `v(out)` so the left unit becomes `A` removes the cursor; (d) a result with only `i(v1)` and the no-unit vector, listed in either order, gives the same left and right units
- [X] T004 In `src/ui/plot_pane.rs` replace the return of `secondary_axis` with a struct `AxisAssignment { left: &'static str, right: Vec<&'static str>, map: Option<AxisMap> }`. The left unit is the first present of `V`, `A`, `W`, `Ω`, `S`, `dB`, `°`, `s`, `Hz`, empty, never decided by the order of traces; all other units go right and share one `AxisMap` built from the value range of all right traces. The right label joins the units with `, ` (empty unit written `no unit`) followed by ` (right axis)`. Update `draw_plot` and the existing tests
- [X] T005 In `src/ui/plot_pane.rs` change `y_cursors` to `[Option<YCursor>; 2]` with `pub struct YCursor { y: f64, unit: &'static str }`; `place_y` and Y dragging record the current left unit; when traces are rebuilt, remove every Y cursor whose unit differs from the new left unit ("removed when the pane's left unit changes"); `readout` gives `Y1`, `Y2`, `ΔY` in the left unit and, when a right axis exists, `Y1 right`, `Y2 right`, `ΔY right` through the map, with a unit only when `right.len() == 1`

### Waveform drawing

- [X] T006 Add `pub fn transform(&self) -> Option<egui_plot::PlotTransform>` to `PlotView` in `src/ui/plot_pane.rs`, returning the last drawn transform
- [X] T007 Create `tests/plot_render.rs` (`#![cfg(feature = "render-tests")]`) with a helper that renders `plot_pane::show` offscreen (`Harness::builder().with_size(vec2(1703.0, 420.0)).with_pixels_per_point(p).wgpu()`, `harness.render()`) and the SC-001 test: signal `v(rectified)` = 10 000 samples over 10 ms of `max(0, 0.4·sin(2π·1000·t) − 0.03)`; for scales 1.0 and 2.0, on every pixel row between data levels 0.08 and 0.28 (from `transform()`), inside the left 80 % of the plot frame, group pixels whose trace-color channel exceeds the gray background by more than 12 (so gray grid lines do not count) and take each group's peak; assert `(max − min) / max ≤ 0.20` over all groups. Confirm it fails (today about 0.85 at scale 1.0)
- [X] T008 Add to `tests/plot_render.rs` the SC-003 test: a deterministic noisy sine with 7 single-sample spikes at 5 000, 20 000 and 1 000 000 samples, scales 1.0, 1.25 and 2.0. Reference per pixel column = vertical extent of the straight lines through all samples clipped to that column. Assert in every column that has samples: lit pixels of columns x−1..=x+1 cover the reference within 1 px, and lit pixels of column x do not extend more than 1 px beyond half the line width past the reference of columns within `ceil(half width) + 1`. Confirm it fails
- [X] T009 In `draw_plot` of `src/ui/plot_pane.rs` set `.allow_band(false)` and width `1.5f32.max(2.0 / ui.ctx().pixels_per_point())` on every trace `Line`, with a comment citing research R1; confirm T007 and T008 pass
- [X] T010 Run the gates and record the result in `specs/003-oscilloscope-measure-tools/checklists/quickstart-results.md`

**Checkpoint**: both reported problems are fixed.

---

## Phase 3: Foundational preparation (blocks all user stories)

**Purpose**: module split and the types of [data-model.md](data-model.md); the only behavior change
is the descending-sweep fix (research R3)

- [X] T011 Move `crates/rigelspice-core/src/measure.rs` to `crates/rigelspice-core/src/measure/mod.rs` and move `decimate_min_max` with its test to `crates/rigelspice-core/src/measure/decimate.rs`, re-exported so `rigelspice_core::measure::decimate_min_max` still works
- [X] T012 [P] Create `crates/rigelspice-core/src/signal/mod.rs` and `crates/rigelspice-core/src/signal/unit.rs` (register `pub mod signal` in `lib.rs`): `enum Unit` deriving `Ord`, declared in axis priority order `Volt, Ampere, Watt, Ohm, Siemens, Decibel, Degree, Second, Hertz, Percent, None`; `symbol()` (`V A W Ω S dB ° s Hz %`, empty); `From<&sim::Quantity>`; `mul` and `div` over volt and ampere exponents giving V·A = W, V/A = Ω, A/V = S, same/same = None, and None for every result outside the table or with `Decibel`, `Degree`, `Second`, `Hertz` or `Percent` operands. Unit tests for the whole table
- [X] T013 In `crates/rigelspice-core/src/measure/mod.rs` add with unit tests: `enum XOrder { Ascending, Descending, Unordered }` with `XOrder::of(&[f64])` ("Equal neighboring X values do not make data unordered"); `ascending_runs(&[f64]) -> Vec<Range<usize>>`; `Series<'a> { xs, ys }` whose constructor returns `None` unless lengths are equal and `xs` ascends; `Window { start, end }` with `start < end`, built from two values in either order and clipped to the series, failing with `Unavailable::NoData` (wholly outside) or `EmptyWindow` (equal ends)
- [X] T014 In `crates/rigelspice-core/src/measure/mod.rs` add `enum Unavailable { NoData, EmptyWindow, NoFullPeriod, NoEdge, Flat, NoStep, NotSettled, PeriodsDiffer, NoCutoff, UnorderedX, NotForAnalysis }` with a user text for each (`NoData` is `no data`; others read `not available: <reason>`), `struct Measured { value: f64, unit: Unit }` and `struct Reading { result: Result<Measured, Unavailable>, skipped: usize }`
- [X] T015 [P] Add failing tests to `src/ui/plot_pane.rs`: (a) a DC sweep of 100 000 points from 5 V down to 0 V: after zooming to 1..4 the decimated points span 1..4 with no gap larger than two pixel columns and none far outside the range; (b) a sweep whose X restarts (two ascending runs): traces draw each run separately, and cursor values read `not available: X is not in one direction`
- [X] T016 Split `src/ui/plot_pane.rs` into `src/ui/plot_pane/` with `mod.rs` (`show`, operating-point table, re-exports of every item that is public today), `view.rs` (`PlotView`, `AcMode`), `traces.rs` (`Trace`, `TraceCache`, `PlotX`, decimation caches), `axes.rs` (`AxisMap`, `AxisAssignment`, `YCursor` rules), `draw.rs` (plot widget and lines) and `cursors.rs` (placement, dragging, readout); move each test beside its code; no behavior change
- [X] T017 Replace `&'static str` units in `Trace`, `AxisAssignment` and `YCursor` with `rigelspice_core::signal::Unit` in `src/ui/plot_pane/traces.rs`, `axes.rs`, `cursors.rs` and `draw.rs`
- [X] T018 In `src/ui/plot_pane/traces.rs` store `XOrder` in `PlotX`; reverse X and Y once when `Descending`; for `Unordered` keep the run ranges, decimate and draw each run as its own line under one legend entry, and make cursor values `not available`; confirm T015 passes
- [X] T019 Add `pub fn measurement_window(&self, plot) -> Result<(f64, f64), Unavailable>` to `src/ui/plot_pane/view.rs`: real X values between the two X cursors when both are placed, otherwise the visible X range (AC: converted from log10); with unit tests
- [X] T020 Run the gates and record the result in `specs/003-oscilloscope-measure-tools/checklists/quickstart-results.md`

**Checkpoint**: same behavior as Phase 2, except descending and unordered sweeps are drawn correctly.

---

## Phase 4: User Story 1 - Read a clean waveform that hides nothing (Priority: P1) 🎯 MVP

**Goal**: first/min/max/last per physical pixel column, and sample markers (FR-001 to FR-006).
Together with the drawing fix of Phase 2 this completes the story.

**Independent Test**: plot the rectifier and a result with single-sample spikes; check edges,
spikes at several zoom levels, and markers when zoomed in.

### Tests

- [X] T021 [P] [US1] In the test module of `crates/rigelspice-core/src/measure/decimate.rs` add tests for `decimate`: each column yields its first, minimum, maximum and last sample in index order without duplicates; spikes of 1 000 000 samples are kept; at most `4·columns + 4` points; small data returned unchanged
- [X] T022 [P] [US1] Add to `tests/plot_render.rs` the SC-002 test: 1 000 000 samples with one single-sample spike; at the full range and at 1/10, 1/100, 1/1 000 and 1/10 000 of it, with the spike off center, call `PlotView::zoom_x(lo, hi)` and assert lit trace pixels reach the spike's screen position within 1 px, at scales 1.0 and 2.0
- [X] T023 [P] [US1] Add tests to `src/ui/plot_pane/draw.rs` for `marked_samples(&[Pos2]) -> Vec<usize>`: "A sample marker is drawn when both neighboring samples are at least 8 points away on screen" (an end sample needs its one neighbor), including uneven spacing
- [X] T024 [P] [US1] Add to `tests/dock_and_plot.rs` a test that the **View** menu has **Sample markers**, checked by default, that unchecking it clears `PlotView::markers`, and that the setting survives a new simulation

### Implementation

- [X] T025 [US1] Replace `decimate_min_max` by `decimate(xs, ys, x_range, columns)` in `crates/rigelspice-core/src/measure/decimate.rs` (first, min, max, last per column), and update `crates/rigelspice-core/tests/performance.rs` (`≤ 4·columns + 4` points, under 10 ms for 1 000 000)
- [X] T026 [US1] In `src/ui/plot_pane/traces.rs` use `decimate`, build overviews with it, and use an overview only while the visible range holds at least `8·columns` overview points (two overview columns per screen column); update the overview test's point limit
- [X] T027 [US1] In `src/ui/plot_pane/draw.rs` compute columns as plot frame width in points (from the last transform, else the widget width) × `pixels_per_point`, rounded up (FR-004)
- [X] T028 [US1] Add `pub markers: bool` (default `true`, so write `Default` for `PlotView` by hand) and `pub fn zoom_x(&mut self, lo: f64, hi: f64)` (applied to the plot bounds on the next frame) to `src/ui/plot_pane/view.rs`
- [X] T029 [US1] In `src/ui/plot_pane/draw.rs` draw markers (radius 2.5 points, trace color, same legend entry, not hoverable) at `marked_samples` of the full-resolution samples in view, only when `markers` is on and the visible samples number at most a quarter of the pixel columns
- [X] T030 [US1] Add the **View** menu with the **Sample markers** check box to the header in `src/ui/plot_pane/mod.rs`; confirm T021 to T024 pass and run the gates

**Checkpoint**: Story 1 complete.

---

## Phase 5: User Story 2 - Read correct and complete values with cursors (Priority: P1)

**Goal**: cursor labels, change and slope readouts, pointer readout (FR-008 to FR-011; the unit
rules of FR-007 are done in Phase 2).

**Independent Test**: plot a voltage and a current, place four cursors, compare every readout with
values computed by hand.

### Tests

- [X] T031 [P] [US2] Add tests to `src/ui/plot_pane/cursors.rs`: for a ramp of 1 000 V/s the readout has `Δ v(out)` and `slope v(out)` = `1 kV/s`; for AC results `slope v(out) dB` is in `dB/dec` and phase in `°/dec`; with ΔX = 0 the slope reads `not available`; with four cursors `ΔY/ΔX` (and `ΔY/ΔX right`) are given; and the SC-009 table: for voltage only, voltage plus current, current only, current plus no unit, and AC both modes, every readout value carries the unit of its own axis or signal
- [X] T032 [P] [US2] Create `tests/plot_cursors.rs` (using `tests/common/mod.rs`): after placing X1, X2, Y1, Y2 the drawn text shapes include `X1`, `X2`, `Y1`, `Y2`, the legend has no entry for cursors, and moving the pointer over the plot draws a readout with X, the left value in volts and the right value in amperes that changes when the pointer moves

### Implementation

- [X] T033 [US2] In `src/ui/plot_pane/cursors.rs` add per displayed signal `Δ <name>` (`y(X2) − y(X1)`) and `slope <name>` (Δ/ΔX in unit per X unit; AC: Δ / (log10 f2 − log10 f1), suffix `/dec`; ΔX = 0: `not available`), then `ΔY/ΔX` and `ΔY/ΔX right` with all four cursors; show the readout under a **Cursors** heading
- [X] T034 [US2] In `src/ui/plot_pane/draw.rs` paint cursor names with the UI painter from the plot transform (X names at the top edge, Y names at the left edge, clipped to the frame), without adding plot items
- [X] T035 [US2] In `src/ui/plot_pane/draw.rs` set `allow_hover(false)` on trace lines and markers, suppress the library's item label, and show a corner readout through `Plot::coordinates_formatter` with `x`, the left value and, with a right axis, the right value, each formatted by the rules of FR-007 and FR-007a
- [X] T036 [US2] Confirm T031 and T032 pass, update `tests/dock_and_plot.rs` where readout keys changed, and run the gates

**Checkpoint**: Stories 1 and 2 complete.

---

## Phase 6: User Story 3 - Amplitude and timing measurements (Priority: P2)

**Goal**: automatic measurements over the measurement window (FR-014 to FR-018, FR-022, FR-023),
defined in [contracts/measurements.md](contracts/measurements.md).

**Independent Test**: sine, pulse and RC step against analytical values (SC-004).

### Tests

- [X] T037 [P] [US3] Create `crates/rigelspice-core/src/measure/amplitude.rs` with the signature `amplitude(&Series, Window) -> Result<Amplitude { minimum, maximum, peak_to_peak, mean, rms, skipped }, Unavailable>` stubbed, and tests: sine over whole periods (mean 0, RMS A/√2, tolerance SC-004); strongly uneven sampling gives the same mean and RMS; window edges between samples are interpolated; non-finite samples are left out and counted; a flat signal; a window with no data
- [X] T038 [P] [US3] Create `crates/rigelspice-core/src/measure/timing.rs` with `timing(&Series, Window) -> Result<Timing, Unavailable>` (fields `period`, `frequency`, `duty_cycle`, `rise_time`, `fall_time`, each `Result<f64, Unavailable>`) and `rising_crossings(&Series, Window) -> Vec<f64>` stubbed, and tests: 1 kHz sine over ten periods; 25 % pulse; a noisy edge crossing the middle level several times counts once; less than one period gives `NoFullPeriod` while amplitude still works; flat gives `Flat`; RC step rise time τ·ln 9 over a window ≥ 10 τ and the mirrored fall time; no complete edge gives `NoEdge`
- [X] T039 [P] [US3] Add ngspice tests to `crates/rigelspice-core/tests/ngspice_e2e.rs` with at least 200 samples per period: `SIN(0 1 1k)`, a 25 % `PULSE` source, and an RC step (1 k, 100 n, `ic=0`, `uic`); amplitude within 0.5 % (or 0.5 % of peak-to-peak for zero), timing within 1 % (SC-004)
- [X] T040 [P] [US3] Add to `crates/rigelspice-core/tests/performance.rs`: amplitude plus timing on 1 000 000 samples in under 30 ms (release)
- [X] T041 [P] [US3] Create `tests/plot_measure.rs`: check **Measure v(out)** in the **Measure** menu (two actions, SC-005) and read **Frequency** and **RMS**; the heading names the signal and `visible range`, becomes `between X1 and X2` with both cursors, and values change when a cursor is dragged; a short window shows `not available:` with the reason; **Copy** puts the signal, window and every row on the clipboard; an operating-point result offers no measurements; a signal missing after a new run leaves the list while others stay

### Implementation

- [X] T042 [US3] Implement `crates/rigelspice-core/src/measure/amplitude.rs`: straight lines between samples; mean = ∫y dx / L; RMS from `h·(y0² + y0·y1 + y1²)/3` per segment, with L the length of finite segments
- [X] T043 [US3] Implement `crates/rigelspice-core/src/measure/timing.rs` exactly as the "Timing" section of the contract (`mid`, `h = 0.05·pp`, arming, period from first and last rising crossing, duty over whole periods, 10 %–90 % edges)
- [X] T044 [US3] In `crates/rigelspice-core/src/measure/mod.rs` add `enum Kind` with the labels `Minimum`, `Maximum`, `Peak-to-peak`, `Mean`, `RMS`, `Period`, `Frequency`, `Duty cycle`, `Rise time`, `Fall time`, `Kind::applies_to(&AnalysisKind)` (transient: all; DC sweep: amplitude; AC: minimum, maximum, peak-to-peak only), and `evaluate(kinds, &Series, Window, unit, &AnalysisKind) -> Vec<(Kind, Reading)>` computing each family once; with unit tests
- [X] T045 [US3] In `src/ui/plot_pane/view.rs` add `measured: Vec<MeasuredSignal { signal, kinds }>` with defaults "minimum, maximum, peak-to-peak, mean, RMS, frequency (those that apply)", entries of vanished signals dropped on new results, and a cache keyed by results, signal, window bits and kinds; build real-X ascending series from traces (AC: frequencies, not log10) and return `UnorderedX` for unordered data
- [X] T046 [US3] Create `src/ui/plot_pane/measure_panel.rs`: the **Measure** menu with a check box **Measure <signal>** per displayed signal and a **Choose measurements** submenu of applicable kinds; the **Measurements** section of the readout area with a heading (signal and `visible range` or `between X1 and X2`), one row per kind in engineering notation, a note `n samples left out` when skipped > 0, and a **Copy** button (`ctx.copy_text`)
- [X] T047 [US3] In `src/ui/plot_pane/mod.rs` show the readout area when there are cursors or measurements, using today's side-by-side or below placement; confirm T037 to T041 pass and run the gates

**Checkpoint**: Stories 1 to 3 complete.

---

## Phase 7: User Story 4 - Snap cursors to features of a signal (Priority: P2)

**Goal**: attach X cursors, snap to samples, jump to peaks, valleys and zero crossings (FR-012,
FR-013).

**Independent Test**: on a sine, jump X1 and X2 to successive peaks and read ΔX.

### Tests

- [X] T048 [P] [US4] Create `crates/rigelspice-core/src/measure/features.rs` with `enum Feature { Peak, Valley, ZeroCrossing }` and `find(&Series, Feature, threshold) -> Vec<f64>` stubbed, and tests: sine peaks and valleys one period apart; a bump below the threshold ignored; the middle sample of a flat top; end samples excluded; a zero crossing interpolated between samples; a stretch at exactly zero between two signs counted once at its middle; touching zero without changing sign not counted
- [X] T049 [P] [US4] Add to `tests/plot_cursors.rs`: attach X1 to `v(out)` with **Snap to samples X1** and drag it — it rests on sample X values and shows the exact sample; **Next X1** with **Peak** twice on a sine gives ΔX = period within sample spacing; asking past the last peak leaves the cursor and shows `No further peak in this direction` in the status bar; a target outside the view moves the view; hiding the signal keeps the position and frees the cursor; with snapping off dragging is free; attachment survives a new run; unordered data offers no snapping

### Implementation

- [X] T050 [US4] Implement `crates/rigelspice-core/src/measure/features.rs` as the "Snapping features" section of the contract
- [X] T051 [US4] In `src/ui/plot_pane/view.rs` replace `x_cursors` by `[Option<XCursor>; 2]` with `XCursor { x, attach: Option<Attach { signal, snap: Snap }> }`, `Snap::Free` (default) or `Snap::Samples`; free the attachment when its signal is hidden or vanishes; add `message: Option<String>`; update every use in `src/ui/plot_pane/` and `tests/`
- [X] T052 [US4] In `src/ui/plot_pane/cursors.rs` add per placed X cursor the controls **Attach X<n>** (none or a displayed signal), **Snap to samples X<n>**, **Feature X<n>** (`Peak`, `Valley`, `Zero`), **Previous X<n>** and **Next X<n>**; snap dragged positions to the nearest sample; find features with a threshold of 1 % of the signal's peak-to-peak in the visible range; pan with `zoom_x` when the target is outside the view; set `message` when none is found
- [X] T053 [US4] In `src/app.rs` move `PlotView::message` into `status_message` after showing the plot; confirm T048 and T049 pass and run the gates

**Checkpoint**: Stories 1 to 4 complete. This is the first useful release.

---

## Phase 8: User Story 5 - Step, pair and frequency-response measurements (Priority: P3)

**Goal**: FR-019, FR-020, FR-021. Depends on Story 3.

**Independent Test**: RLC step, two sines a quarter period apart, RC low-pass AC.

### Tests

- [X] T054 [P] [US5] Create `crates/rigelspice-core/src/measure/step.rs` with `step(&Series, Window) -> Result<Step { overshoot, settling_time }, Unavailable>` stubbed, and tests: RLC step with ζ = 0.1 (overshoot `exp(−πζ/√(1−ζ²))`, settling from the analytical response on a fine grid); a falling step; no overshoot reads 0 %; equal initial and final gives `NoStep`; last entry into the 2 % band within the last 10 % of the window gives `NotSettled`
- [X] T055 [P] [US5] Add tests to `crates/rigelspice-core/src/measure/timing.rs` for `delay_phase(&Series, &Series, Window) -> Result<Pair { delay, phase }, Unavailable>`: quarter-period lag gives delay +T/4 and phase −90°; a lead gives a positive phase; wrap into (−180°, 180°]; periods differing by more than 1 % give the delay but `PeriodsDiffer` for the phase
- [X] T056 [P] [US5] Create `crates/rigelspice-core/src/measure/response.rs` with `response(&Series, Window) -> Result<Response { peak_gain, peak_frequency, lower_cutoff, upper_cutoff, bandwidth }, Unavailable>` stubbed (X in hertz), and tests: first-order low-pass (upper cutoff 1/(2πRC), no lower cutoff, no bandwidth) and a band-pass with all values; cutoffs interpolated linearly in dB against log10 frequency at peak − 3.01 dB
- [X] T057 [P] [US5] Add ngspice tests to `crates/rigelspice-core/tests/ngspice_e2e.rs`: series RLC step (20 Ω, 10 mH, 1 µF), two sources `SIN(0 1 1k)` and `SIN(0 1 1k 0.25m)`, RC low-pass `.ac dec 100 10 1meg` (1 k, 100 n); within SC-004
- [X] T058 [P] [US5] Add to `tests/plot_measure.rs`: **Choose measurements** offers **Overshoot** and **Settling time** for transient signals; **Compare** with **Compare A** and **Compare B** shows **Delay** and **Phase**; for an AC dB signal it offers **Peak gain**, **Peak frequency**, **Lower cutoff**, **Upper cutoff**, **Bandwidth**, and not on phase traces; missing cutoffs read `not available:`

### Implementation

- [X] T059 [US5] Implement `crates/rigelspice-core/src/measure/step.rs` as the "Step response" section of the contract
- [X] T060 [US5] Implement `delay_phase` in `crates/rigelspice-core/src/measure/timing.rs` as the "Two signals" section of the contract
- [X] T061 [US5] Implement `crates/rigelspice-core/src/measure/response.rs` as the "Frequency response" section of the contract
- [X] T062 [US5] Add the nine new kinds with those labels to `Kind` in `crates/rigelspice-core/src/measure/mod.rs`: step and pair apply to transient only; frequency response to AC dB signals only (pass the signal's unit to `applies_to`)
- [X] T063 [US5] In `src/ui/plot_pane/measure_panel.rs` and `view.rs` add the **Compare** choice of two displayed signals and show the pair rows; drop the pair when either signal vanishes; confirm T054 to T058 pass and run the gates

**Checkpoint**: Story 5 complete.

---

## Phase 9: User Story 6 - Stacked plots and single-axis zoom (Priority: P3)

**Goal**: FR-024, FR-025 (research R5).

**Independent Test**: stack a voltage and a current, zoom each axis alone, place cursors.

### Tests

- [X] T064 [P] [US6] Create `tests/plot_view.rs`: **Stacked plots** in the **View** menu gives one plot per unit with the highest priority unit on top; zooming or panning X in one changes all; X cursors cross all; a Y cursor belongs to the plot it was placed in and is removed when that plot disappears; drag and scroll on the X axis change only X; on the left axis only the left bounds; on the right axis only the right-axis map (left bounds and cursor positions unchanged, right readouts updated); **Reset view** restores all; the layout survives a new run
- [X] T065 [P] [US6] Add tests to `src/ui/plot_pane/axes.rs` for `RightView { scale, offset }`: composing it with `AxisMap` keeps the map invertible and keeps the value under the pointer fixed while zooming; reset when the right units change
- [X] T066 [P] [US6] Create `tests/plot_perf.rs` (tests ignored in debug builds, as in `crates/rigelspice-core/tests/performance.rs`): with 1 000 000 samples and measurements shown, each frame while panning, zooming and dragging an X cursor takes under 100 ms (SC-006)

### Implementation

- [X] T067 [US6] In `src/ui/plot_pane/view.rs` add `enum Layout { Combined (default), Stacked }`, `right_view: RightView`, a read accessor for each pane's bounds for tests, and let `YCursor { y, pane: Unit }` identify its plot
- [X] T068 [US6] In `src/ui/plot_pane/axes.rs` implement `RightView` and zoom factors from drag distance and scroll over an axis
- [X] T069 [US6] In `src/ui/plot_pane/draw.rs` disable the library's Y-axis drag (`allow_axis_zoom_drag(Vec2b::new(true, false))`), sense drag and scroll on the left, right and X axis areas outside `transform.frame()`, and apply them to that axis only
- [X] T070 [US6] In `src/ui/plot_pane/draw.rs` draw the stacked layout: one `Plot` per unit with distinct ids, `link_axis` and `link_cursor` on X, equal Y axis widths, X label on the lowest only, heights sharing the available space; add **Stacked plots** to the **View** menu in `mod.rs`; confirm T064 to T066 pass and run the gates

**Checkpoint**: Story 6 complete.

---

## Phase 10: User Story 7 - Math signals (Priority: P4)

**Goal**: FR-026 to FR-029, with [contracts/math-expressions.md](contracts/math-expressions.md).

**Independent Test**: define a difference and a product and compare sample by sample.

### Tests

- [X] T071 [P] [US7] Add `add`, `sub`, `mul`, `div`, `neg` to `Complex64` in `crates/rigelspice-core/src/sim/results.rs`, tests first (analytical values; division by zero gives non-finite parts)
- [X] T072 [P] [US7] Create `crates/rigelspice-core/src/signal/math.rs` with `Expression::parse(&str) -> Result<Expression, MathError>` and `Expression::evaluate(&PlotData) -> Result<(VectorData, Unit), MathError>` stubbed, and tests for every grammar rule (precedence, unary minus, `abs`, SPICE suffixes, `v(a,b)`, quoted names, case and space handling), every unit rule of the contract, complex evaluation, and each error with its position: "empty expression, unexpected character, unexpected end, missing parenthesis, invalid number, unknown signal"
- [X] T073 [P] [US7] Add to `tests/plot_view.rs`: **Math…** adds `v(a) - v(b)` (name defaults to the expression), shown in volts, plottable, read by cursors and measured; `v(a) * i(v1)` shows watts; a syntax error, unknown signal or "name already in use" shows a message and adds nothing; **Edit** and **Remove** work; after a new run values are recalculated; a missing operand keeps the signal marked `(unavailable)`

### Implementation

- [X] T074 [US7] Implement the parser and evaluator in `crates/rigelspice-core/src/signal/math.rs` (recursive descent, numbers through `units::parse_spice_number`, refer to result signals only, non-finite samples kept as gaps). `Unit::mul` and `div` treat `Unit::None` as a plain number, so the evaluator must itself remember that a sub-expression has an unknown unit: `(v(a)*v(b))*i(r)` has no unit, not amperes
- [X] T075 [US7] In `src/ui/plot_pane/view.rs` add `math: Vec<MathSignal { name, expression }>` with names "unique, also against result signals", kept when unavailable and re-evaluated on new results
- [X] T076 [US7] In `src/ui/plot_pane/traces.rs` build traces from a combined signal list (result vectors with their `Unit`, then math signals), apply AC dB and phase to complex math signals, assign colors by position in that list, break lines at non-finite samples, and include the math list in the trace cache key
- [X] T077 [US7] Create `src/ui/plot_pane/math_dialog.rs` with fields **Name** and **Expression**, **Add**, **Edit**, **Remove** and error text; open it from a **Math…** header button in `mod.rs`; confirm T071 to T073 pass and run the gates

**Checkpoint**: Story 7 complete.

---

## Phase 11: User Story 8 - Frequency spectrum (Priority: P4)

**Goal**: FR-030 to FR-032 (research R7).

**Independent Test**: spectrum of two sines of known amplitude and frequency.

### Tests

- [X] T078 [P] [US8] Create `crates/rigelspice-core/src/spectrum.rs` (register `pub mod spectrum`) with `spectrum(&Series, Window, WindowFunction) -> Result<Spectrum { frequencies, amplitudes, resolution, max_frequency, window }, SpectrumError>` stubbed, and tests: the FFT matches a direct DFT on 64 points; 1 V at 1 kHz plus 0.1 V at 5 kHz read 0 dB and −20 dB within 0.5 dB, with both window functions and for a frequency halfway between bins; uneven sampling gives the same result; resolution = 1 / window length, maximum = N / (2 × window length); fewer than 16 samples gives `TooFewSamples`
- [X] T079 [P] [US8] Add to `crates/rigelspice-core/tests/performance.rs`: spectrum of 1 000 000 samples under 2 s (release, SC-007)
- [X] T080 [P] [US8] Add to `tests/plot_view.rs`: **Spectrum** appears for transient results only; **Window** offers `Hann` (default) and `None`; **Log frequency** is off by default; the readout states **Resolution** and **Maximum frequency**; both X cursors limit the analyzed range; cursors in the spectrum read frequency and amplitude; returning to the waveform keeps zoom, cursors and selection; too few samples shows an explanation

### Implementation

- [X] T081 [US8] Implement `crates/rigelspice-core/src/spectrum.rs`: linear resampling to N points ("the next power of two at or above the sample count (limits 1 024 and 2^20)"), Hann or rectangular window, zero padding to 4 N, in-house radix-2 FFT, amplitude `2·|X| / Σw` (DC without the factor 2); if T079 fails, reduce padding for the largest size while T078 still passes and record it in `research.md`
- [X] T082 [US8] In `src/ui/plot_pane/view.rs` add `mode: Mode { Waveform (default), Spectrum }` and `spectrum_view { window function, log frequency, own X and Y cursors }`, with results cached by results, signal, window and window function; the analyzed window is `measurement_window` of the waveform state
- [X] T083 [US8] Create `src/ui/plot_pane/spectrum_view.rs`: header controls, one trace per displayed signal in dB re one unit of the signal (axis label `dB re 1 V` and so on), reduced with `decimate`, frequency and amplitude cursor readouts, resolution and maximum, and the too-few-samples message; wire the **Spectrum** toggle in `mod.rs`; confirm T078 to T080 pass and run the gates

**Checkpoint**: Story 8 complete.

---

## Phase 12: User Story 9 - Export data and images (Priority: P4)

**Goal**: FR-033 to FR-035, with [contracts/export.md](contracts/export.md).

**Independent Test**: export both ways and compare with the screen.

### Tests

- [X] T084 [P] [US9] Create `crates/rigelspice-core/src/export.rs` (register `pub mod export`) with `write_csv(out: &mut impl io::Write, x: (&str, &[f64]), columns: &[(String, &[f64])], range: Option<(f64, f64)>) -> io::Result<()>` stubbed, and tests: header quoting of `v(a,b)`, shortest round-trip numbers, empty cells for non-finite values, original row order, range filtering without added rows, a failing writer returns its error
- [X] T085 [P] [US9] Create `crates/rigelspice-core/tests/export.rs`: write a result read from `tests/data/raw/tran_binary.raw`, parse the CSV back and compare every value bit for bit (SC-008); a descending sweep exports in simulator order
- [X] T086 [P] [US9] Add to `tests/plot_view.rs`: **Export** menu with **Data (whole result)…**, **Data (measurement window)…** and **Image…**; AC columns named `v(out) magnitude (dB)` and `v(out) phase (°)`; math signals included; success shows a status message; an unwritable path shows an error naming the file and reason; a synthetic screenshot passed to the image handler produces a PNG of exactly the plot area in physical pixels
- [X] T087 [US9] Extend the trait in `src/platform/file_dialogs.rs` with `pick_export(&mut self, suggested: &str, kind: ExportKind { Csv, Png }) -> Option<PathBuf>`, implement it for `RfdDialogs` with matching filters, and add a queue for it to `FakeDialogs` in `tests/common/mod.rs`

### Implementation

- [X] T088 [US9] Implement `crates/rigelspice-core/src/export.rs`
- [X] T089 [US9] Create `src/ui/plot_pane/export.rs`: the **Export** menu sets `PlotView::export_request`; build CSV columns from the signal data in the simulator's order (not the reversed or reduced traces); record the plot area rectangle (all stacked plots, without header and readout)
- [X] T090 [US9] In `src/app.rs` handle the data request: ask `pick_export`, add the extension if missing, write through a buffered file, report success in the status bar and failure in `Dialog::Error` with the file name and reason
- [X] T091 [US9] Add `png = "0.18"` to `[dependencies]` in `Cargo.toml` with a comment (image export, MIT OR Apache-2.0, already in the tree through `epaint`; research R9) and update `Cargo.lock`
- [X] T092 [US9] In `src/app.rs` and `src/ui/plot_pane/export.rs` handle the image request: `ctx.request_screenshot` with a callback that stores the image, then crop it to the recorded rectangle × `pixels_per_point`, encode with `png` and report as in T090; confirm T084 to T086 pass and run the gates

**Checkpoint**: all stories complete.

---

## Phase 13: Polish

- [X] T093 [P] Update the feature list in `README.md` with the cursors, measurements, stacked plots, math signals, spectrum and export
- [X] T094 [P] Compare the final controls and readout labels with `specs/003-oscilloscope-measure-tools/contracts/ui.md` and update the contract where the labels differ
- [X] T095 [P] Check that no source file under `src/ui/plot_pane/` or `crates/rigelspice-core/src/measure/` mixes two responsibilities or exceeds about 600 lines without tests, and split any that does
- [ ] T096 Run every manual case of `specs/003-oscilloscope-measure-tools/quickstart.md` in the release build and record the results in `specs/003-oscilloscope-measure-tools/checklists/quickstart-results.md`, including the SC-001 check on a real screen capture at 100 % and 200 % and one real image export
- [X] T097 Run all gates, including `cargo test --release --test plot_perf -- --include-ignored`, and add that command to the gates in `specs/003-oscilloscope-measure-tools/quickstart.md`

---

## Dependencies and Execution Order

### Phases

```text
Setup (1) → Defect fixes (2) → Preparation (3) → US1 (4) → US2 (5) → US3 (6) → US4 (7)
                                                              US3 ──→ US5 (8)
                                                              US2 ──→ US6 (9)
                                                              US3 ──→ US7 (10)
                                                              US3 ──→ US8 (11)
                                                              US3 ──→ US9 (12)
                                                              all ──→ Polish (13)
```

### Between stories

- **US1, US2**: need only Phase 3. US1's drawing fix is already in Phase 2.
- **US3**: needs Phase 3; shares the readout area with US2.
- **US4**: needs Phase 3; follows US3 because both change `view.rs` and the readout area.
- **US5**: needs US3.
- **US6**: needs US2 (cursor labels, pointer readout). T066 also needs US3.
- **US7**: needs Phase 3; its measurement test needs US3.
- **US8**: needs `measurement_window` (T019) and `decimate` (T025); its tests reuse
  `tests/plot_view.rs` from US6.
- **US9**: needs Phase 3; exports math signals when US7 is present; uses
  `tests/plot_view.rs` from US6.

### Within a story

Tests first and failing, then core, then view state, then UI, then the gates.

## Parallel Opportunities

Tasks marked [P] touch separate files. Most UI tasks share `view.rs`, `draw.rs` and `mod.rs` and
run in order.

| Phase | Parallel group |
|-------|----------------|
| 3 | T012 with T011; T015 with T012 to T014 |
| 4 | T021, T022, T023, T024 |
| 5 | T031, T032 |
| 6 | T037, T038, T039, T040, T041 |
| 7 | T048, T049 |
| 8 | T054, T055, T056, T057, T058 |
| 9 | T064, T065, T066 |
| 10 | T071, T072, T073 |
| 11 | T078, T079, T080 |
| 12 | T084, T085, T086 |
| 13 | T093, T094, T095 |

### Example: User Story 3

```text
Together: T037 (amplitude tests), T038 (timing tests), T039 (ngspice tests),
          T040 (performance test), T041 (UI tests)
Then:     T042 and T043 (separate files), T044, T045, T046, T047
```

## Implementation Strategy

### MVP

Phases 1 to 4: both defects fixed and User Story 1 complete. Stop and check quickstart cases 1
to 3 and 14. Phase 2 alone already removes the reported defect and can be released first.

### Incremental delivery

1. Phase 2: patch release with the two fixes.
2. Phases 3 and 4: clean waveform (US1).
3. Phases 5 to 7: cursors, measurements and snapping (US2 to US4), the first useful release.
4. Phases 8 and 9: advanced measurements and views (US5, US6).
5. Phases 10 to 12: math, spectrum, export (US7 to US9).
6. Phase 13: documentation and validation.

## Notes

- Render tests need a graphics adapter; a software adapter is enough.
- Do not weaken a success-criterion threshold to make a test pass; report it instead. Research R1
  found one column 1.2 px beyond the samples at 300 % screen scale, above the 1 px of SC-003; the
  tests cover 100 % to 200 %.
