---

description: "Task list for Linear Option and Compact View List for AC Results"
---

# Tasks: Linear Option and Compact View List for AC Results

**Input**: Design documents from `specs/012-ac-linear-option/`

**Prerequisites**: [plan.md](plan.md), [spec.md](spec.md), [research.md](research.md),
[data-model.md](data-model.md), [contracts/ac-views.md](contracts/ac-views.md),
[quickstart.md](quickstart.md)

**Tests**: required by constitution Principle V. Write each story's tests first and see them fail,
except where a task says the behavior already follows from earlier work.

**Organization**: tasks are grouped by user story.

## Format: `[ID] [P?] [Story] Description`

- **[P]**: can run in parallel with its neighbors (different files, no unfinished dependency)
- **[Story]**: US1 or US2 of [spec.md](spec.md)

## Rules for every task

- English only; no `unsafe`; no new dependency; public items get `///` documentation.
- Run every cargo command in a memory-capped scope (16 GB machine), long ones in the background,
  and do not edit sources while they build:
  `systemd-run --user --scope --quiet -p MemoryMax=4G -p MemorySwapMax=512M -p OOMPolicy=continue env CARGO_BUILD_JOBS=2 RUST_TEST_THREADS=4 nice -n 10 cargo …`
- Commit only when the user asks. Every commit needs its own patch version (Principle VII).

---

## Phase 1: Setup

- [X] T001 Set `version = "0.4.5"` under `[workspace.package]` in `Cargo.toml` and update the two
  workspace entries of `Cargo.lock` (run `cargo check`); if 0.4.5 is already committed, use the
  next patch number

---

## Phase 2: Foundational (blocks both stories)

**Purpose**: one place says what each AC view draws. A refactoring only: nothing visible changes,
and the existing three buttons stay.

- [X] T002 Create `src/ui/plot_pane/ac.rs` and declare `mod ac;` in `src/ui/plot_pane/mod.rs`.
  Move `AcMode` there from `view.rs` (same derives, default `MagDb`), rename the variant `Both` to
  `DbPhase`, and keep `pub use ac::AcMode;` in `mod.rs` so that the public path does not change.
  Add `pub(super) enum AcQuantity { Db, Phase }` with `ALL`, and `AcMode::quantities()` returning
  `&'static [AcQuantity]` (`MagDb`: Db; `Phase`: Phase; `DbPhase`: Db then Phase). Per quantity:
  `trace_name(signal)` (`<signal> dB`, `<signal> phase`), `unit(signal_unit)` (decibel, degree),
  `value(Complex64)` (`to_db`, `to_phase_deg` of `rigelspice_core::measure`),
  `heading(signal, signal_unit)` (`<signal> magnitude (dB)`, `<signal> phase (°)`), and
  `AcQuantity::strip(trace) -> Option<&str>`, which removes the suffix of any quantity. Unit-test
  each with `v = (0, 10)`: 20 dB and 90 degrees
- [X] T003 [P] Make the `VectorData::Complex` branch of `build_traces` in
  `src/ui/plot_pane/traces.rs` and of `export_table` (the method that builds `Table`) in
  `src/ui/plot_pane/export.rs` loop over `self.ac_mode.quantities()` and use `AcQuantity` for the
  name, unit, value and heading. Real vectors stay as they are. Update the test
  `ac_traces_use_log_axis_and_modes` to `AcMode::DbPhase`
- [X] T004 [P] Replace the written suffixes by `AcQuantity` in `PlotView::on_new_results`
  (`src/ui/plot_pane/view.rs`) and in `renamed` (`src/ui/plot_pane/math.rs`). In
  `on_new_results`, keep a measured or compared trace when its **whole name** is a signal that
  exists, or its name after `AcQuantity::strip` is (research R3). Add a failing unit test first in
  `view.rs`: a math signal named `gain dB` that is measured stays measured after
  `on_new_results`
- [X] T005 Use `AcMode::DbPhase` wherever `AcMode::Both` is left: the button in
  `src/ui/plot_pane/mod.rs` (its text stays `Both` until T015), the tests of
  `src/ui/plot_pane/cursors.rs` and the AC scene of `tests/manual_screenshots.rs`. Run
  `cargo test --all-features`

**Checkpoint**: all tests pass; the application looks and behaves as before (FR-006), except that
a math signal such as `gain dB` no longer loses its measurements.

---

## Phase 3: User Story 1 - Read magnitudes on a linear scale (Priority: P1) 🎯 MVP

**Goal**: the views **Linear** and **Linear + Phase** show linear magnitudes in the unit of each
signal. In this phase the five views are chosen with buttons.

**Independent test**: simulate a circuit with a known response, choose **Linear**, and read the
expected magnitudes from the plot, the cursors and an export.

### Tests for User Story 1

- [X] T006 [P] [US1] In `src/ui/plot_pane/ac.rs`, add failing tests for the tables of
  `data-model.md`. `AcMode::ALL` is, in this order, `MagDb`, `Linear`, `Phase`, `DbPhase`,
  `LinearPhase`, with the labels `dB`, `Linear`, `Phase`, `dB + Phase`, `Linear + Phase`;
  `Linear` has the quantity Magnitude; `LinearPhase` has Magnitude then Phase. Magnitude:
  trace `<signal> mag`; unit of the signal (volt, ampere, none); value `abs(v)`: (3, 4) gives 5,
  (0, 10) gives 10, (0, 0) gives 0; heading `<signal> magnitude (V)`, and without parentheses
  `<signal> magnitude` for a signal without a unit; `strip("v(out) mag")` is `v(out)`
- [X] T007 [P] [US1] In `src/ui/plot_pane/view.rs`, add failing unit tests of `set_ac_mode`
  (`data-model.md`): a change sets `ac_mode` and `refit_y`, sets the pending X zoom to
  `last_x_range`, discards `y_request` and resets `right_view`; choosing the current view changes
  nothing; a measurement of `v(out) mag` survives `on_new_results`; renaming a math signal renames
  its measured `… mag` trace, and removing it removes the measurement
- [X] T008 [US1] In `tests/common/mod.rs`, add `pub fn choose_ac_view(f: &mut Fixture, label:
  &str)`, which clicks the control named `label` and runs four frames
- [X] T009 [P] [US1] In `tests/plot_view.rs`, add failing tests with an AC result of `v(in)` (1 at
  both points), `v(out)` (`(1, 0)` at 10 Hz, `(0, 10)` at 100 Hz) and `i(v1)`: **Linear** shows
  `v(out) mag` with the left axis in V and `i(v1) mag (right)` with `A (right axis)` (scenario 3);
  **Linear + Phase** shows magnitude and phase traces, and its export has the headings
  `v(out) magnitude (V)` and `v(out) phase (°)` (scenario 6); the export in **Linear** is
  `frequency (Hz),v(out) magnitude (V)` with rows `10,1` and `100,10` (scenario 5); a zero value
  is a drawn point at 0
- [X] T010 [US1] In `tests/plot_view.rs` (after T009, same file), add failing tests of the
  view change, in combined and in stacked layout: after the left axis is zoomed with the helpers
  `left_axis` and `scroll` and the X range with `zoom_x`, choosing another view keeps the X range,
  every plot's Y range contains all its data, and X cursor positions are unchanged; a right-axis
  zoom is reset between **dB + Phase** and **Linear + Phase**; a Y cursor placed in **dB** is gone
  in **Linear**
- [X] T011 [P] [US1] In `tests/plot_measure.rs`, add failing tests with `low_pass()`: in
  **Linear**, X cursor 1 at `log10(1 / (2π · 1e-4))` reads `format_engineering(1/√2, "V")` and at
  1.0 (10 Hz) reads 1 V within 0.1 % (SC-002; source: analytic first-order response); a sample of
  20 dB reads `10 V` (scenario 2, use `(0, 10)`); the math signal `v(out)/v(in)` on a result with
  both is drawn and measured without a unit (scenario 4); the measurements of `v(out) mag` offer
  Minimum, Maximum and Peak to peak and none of `RESPONSE` (FR-009); they are still shown after
  simulating again

### Implementation for User Story 1

- [X] T012 [US1] In `src/ui/plot_pane/ac.rs`, add `AcQuantity::Magnitude` (order Db, Magnitude,
  Phase), the variants `AcMode::Linear` and `AcMode::LinearPhase`, `AcMode::ALL` and
  `pub fn label(self) -> &'static str`, as T006 states. T006 passes
- [X] T013 [US1] In `src/ui/plot_pane/view.rs`, add the field `pub(super) refit_y: bool` (false by
  default) and `pub fn set_ac_mode(&mut self, mode: AcMode)`: return when `mode` is current;
  otherwise set `ac_mode`, set `zoom_request = self.last_x_range`, set `refit_y`, clear
  `y_request` and set `right_view = RightView::default()` (research R4). T007 passes
- [X] T014 [US1] In `src/ui/plot_pane/draw.rs`, take `view.refit_y` in `draw_plot`, pass it to
  every plot through `PaneFrame`, and in the closure of `draw_pane` call
  `pui.set_auto_bounds(true)` when `reset || refit_y`, **before** the X zoom and Y requests are
  applied (needs T013)
- [X] T015 [US1] In `src/ui/plot_pane/mod.rs`, replace the three `selectable_value` calls by a loop
  over `AcMode::ALL` that draws `ui.selectable_label(view.ac_mode == mode, mode.label())` and
  calls `view.set_ac_mode(mode)` on a click. The button `Both` becomes `dB + Phase`: change the
  click in `ac_data_is_exported_as_the_columns_shown` (`tests/plot_view.rs`) and in
  `a_phase_in_degrees_offers_no_frequency_response` (`tests/plot_measure.rs`) to
  `choose_ac_view` (needs T008, T012, T013)
- [X] T016 [US1] In `src/ui/plot_pane/cursors.rs`, add `(ac(), AcMode::Linear)` and
  `(ac(), AcMode::LinearPhase)` to the table of plots and modes of the test that lists them. T009,
  T010 and T011 pass

**Checkpoint**: User Story 1 works with five buttons. The header is wider than before until US2.

---

## Phase 4: User Story 2 - Choose the view from a compact list (Priority: P2)

**Goal**: one drop-down list of fixed width replaces the buttons.

**Independent test**: open the list for an AC result, choose each entry, and check the plot and the
text of the closed list.

### Tests for User Story 2

- [X] T017 [P] [US2] In `tests/plot_view.rs`, add failing tests for the contract "The AC view
  list": for an AC result there is one combo box (accessibility `Role::ComboBox`) whose value is
  `dB`, and no control labeled `Linear` or `Phase` while it is closed (scenario 1); opened, it
  offers the five entries in order with the current one marked, and choosing one closes it,
  changes the value and the traces (scenario 2); `Escape` and a click outside close it with the
  view unchanged (scenario 3); a transient result has no such list (scenario 4); the closed list
  has the same width for every entry and is narrower than 158 points (SC-003, research R5); the
  chosen view stays after simulating again (FR-007). Add one test in which the wire tool is
  active (press `W` with the pointer over the plot, as
  `keys_typed_into_the_filter_stay_there` in `tests/signal_selector.rs` does the setup), the list
  is opened and `Escape` pressed: `canvas.tool.0` is still the wire tool
- [X] T018 [P] [US2] In `tests/desktop_fonts.rs`, add a failing test with `application(1280.0,
  820.0, TextScale::new(32.0, 32.0, 32.0))` and an AC result: the list shows every entry's text
  completely (the drawn text of the closed list lies inside its rectangle for **Linear + Phase**)
  and is narrower than the three former buttons at this size, 266 points

### Implementation for User Story 2

- [X] T019 [US2] In `src/ui/plot_pane/ac.rs`, add `pub(super) fn selector(ui: &mut Ui, view: &mut
  PlotView)`: an `egui::ComboBox::from_id_salt("ac_view")` with the selected text
  `view.ac_mode.label()`, one `selectable_label` per entry of `AcMode::ALL` that calls
  `view.set_ac_mode`, and the hover text `AC view`. Give it the same width for every entry:
  `.width(w)` with `w` = widest label in `TextStyle::Button` + `icon_spacing` + `icon_width` +
  `2 * button_padding.x`. When the list was open in this frame and `Escape` was pressed, consume
  the key, as `signal_list::button` does (research R5)
- [X] T020 [US2] In `src/ui/plot_pane/mod.rs`, call `ac::selector(ui, view)` after
  `ui.separator()` in place of the buttons of T015
- [X] T021 [US2] In `tests/common/mod.rs`, change `choose_ac_view` to open the combo box and click
  the entry `label`. T017, T018 and all earlier tests pass

**Checkpoint**: both stories work.

---

## Phase 5: Performance (Principle X, SC-005)

- [X] T022 In `tests/plot_perf.rs`, add a helper that makes an AC result of `signals` complex
  voltages of `n` samples (first-order low-pass values over 10 Hz to 10 MHz), and two tests that
  use `assert_60_fps` (95th percentile at most 16.7 ms), ignored in debug builds with the reason:
  `the_ac_view_list_keeps_60_fps` with 8 signals of 20 000 samples, all displayed: opening the
  list, hovering its entries and choosing each of the five views, at least 20 frames; and
  `a_linear_ac_plot_keeps_60_fps` with 4 signals of 100 000 samples in **Linear + Phase**:
  panning, and dragging an X cursor. Update the head comment of the file. If the first test fails,
  report the times to the maintainer instead of reducing the content (see plan, Complexity
  Tracking)

---

## Phase 6: Manual and Visual Identity (required for every feature)

- [X] T023 [P] In `docs/manual/plot-pane.md`, rewrite "AC results": the list (hover text **AC
  view**), the five entries and what each draws, the unit of linear magnitudes, ratios without a
  unit, that a view change keeps the frequency range and fits the Y axes, and that **View →
  Stacked plots** helps when currents and phases share the right axis (research R7). Add the
  picture `images/ac-view-list.png` with a text alternative
- [X] T024 [P] In `docs/manual/measurements.md`, say that linear traces (`… mag`) offer minimum,
  maximum and peak-to-peak measurements and that the frequency response needs a dB trace
- [X] T025 [P] In `docs/manual/export.md`, replace "AC signals are exported as you see them, such
  as magnitude in dB or phase." by a sentence that also names linear magnitude and the heading
  `v(out) magnitude (V)`
- [X] T026 In `tests/manual_screenshots.rs`, make the `ac-plot` scene check `dB + Phase`,
  `v(out) dB` and `v(out) phase`, and add the scene `ac-view-list` (**Linear + Phase** with the
  list open, checking the five entries). Regenerate with
  `RIGELSPICE_UPDATE_ASSETS=1 cargo test --features render-tests --test manual_screenshots`, look
  at every changed picture, and set `Describes RigelSpice 0.4.5` in `docs/manual/README.md` (use
  the version of T001; needs T023 to T025)
- [X] T027 [P] In `docs/guide/simulation-techniques.md`, change "RigelSpice shows every signal of
  an AC result in decibels or as a phase." to name linear magnitudes too, and "choose **Both** to
  see magnitude and phase" to **dB + Phase** in the **AC view** list. If a way to retake
  `images/source-ac.png`, `images/loop-gain.png`, `images/sweep-ac.png` and to print
  `simulation-techniques.pdf` is available, do so; otherwise tell the maintainer that they show the
  old buttons (research R9)
- [X] T028 [P] Review `assets/identity/` icon and thumbnail against the finished feature; the plan
  expects **no change**. Record the outcome in `specs/012-ac-linear-option/plan.md` and, if
  `assets/identity/thumbnail.png` changed, tell the maintainer to publish it in the GitHub
  repository settings

---

## Phase 7: Polish

- [X] T029 Run the gates of the workspace (`Cargo.toml` at the repository root) and fix what
  fails: `cargo fmt --all --check`,
  `cargo clippy --all-targets --all-features -- -D warnings`, `cargo test --all-features`,
  `cargo test --release --workspace --all-features -- --include-ignored`
- [X] T030 Walk through the manual run of `specs/012-ac-linear-option/quickstart.md` with ngspice,
  including `docs/manual/examples/` and an AC example with a ratio math signal; record the result
  under this task and report any step that needs the maintainer
  - 2026-11-30: steps 3 to 11 passed, driven by a temporary test (since removed) on the
    application without a window and with ngspice-47: at X1 707 mV and −45.01°, 1 V at 10 Hz,
    the ratio 707 m without a unit, X range and cursor kept, Y axes fitted, measurement kept over a
    new run. All 18 AC results of `examples/` and `docs/manual/examples/` showed traces and finite
    axes in all five views.
  - Found: ngspice stores the values a script calculates in an AC result as complex, so **Linear**
    draws their absolute value (a negative `gain_db` reads positive; **Linear + Phase** shows
    180°). This follows the definition of a linear magnitude; the manual now says so.
  - A visual check in the window is left to the maintainer.

---

## Phase 8: Even spacing of the list (added 2026-11-30)

Requested by the maintainer after Phase 7: the list stands as far from its neighbors as the
buttons stand from each other (FR-011).

- [X] T031 Add a failing test of the gaps beside the list in `tests/plot_view.rs`, then show no
  separator beside the list of an AC result in `src/ui/plot_pane/mod.rs`
- [X] T032 Regenerate and review the screenshots of `docs/manual/`, retake the AC pictures and
  print the PDF of `docs/guide/` again, and run the four gates of T029

---

## Dependencies & Execution Order

```text
T001 → T002 → T003, T004 → T005
T005 → US1: T006, T007, T008 → T009 → T010, T011 → T012 → T013 → T014 → T015 → T016
US1  → US2: T017, T018 → T019 → T020 → T021
US2  → T022 → T023, T024, T025 → T026,  T027, T028 → T029 → T030
```

- **US1** needs the foundation only.
- **US2** needs US1: it lists the views and calls `set_ac_mode`.
- Tasks in the same file are done in order: `ac.rs` (T002, T006, T012, T019), `view.rs` (T004,
  T007, T013), `mod.rs` (T002, T005, T015, T020), `plot_view.rs` (T009, T010, T015, T017),
  `plot_measure.rs` (T011, T015), `common/mod.rs` (T008, T021).
- Rust compiles a test target as a whole: a failing test that names a new item (T006, T007) stops
  its target from building until the item exists.

## Parallel Examples

```text
Foundation:  T003 and T004
US1:         T006 and T007; then T009 and T011
US2:         T017 and T018
Manual:      T023, T024, T025, T027 and T028
```

Parallel means different files. Cargo builds still run one at a time because of the memory limit.

## Implementation Strategy

1. **MVP**: Setup, Foundation, US1. The missing linear option works; validate with quickstart steps
   2, 4, 5 and 7 to 9, choosing the views with the buttons.
2. **US2**: the list. Do not ship the MVP without it: five buttons take more room than three, and
   the request was to take less.
3. Performance tests, manual, pictures, guide, gates, quickstart.
