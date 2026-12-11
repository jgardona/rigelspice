---

description: "Task list for RSpice-style cursor appearance"
---

# Tasks: RSpice-Style Cursor Appearance

**Input**: Design documents from `/specs/027-rspice-cursor-style/`

**Prerequisites**: [plan.md](plan.md), [spec.md](spec.md), [research.md](research.md), [data-model.md](data-model.md), [contracts/cursor-marks.md](contracts/cursor-marks.md), [contracts/trace-colors.md](contracts/trace-colors.md), [quickstart.md](quickstart.md)

**Tests**: required. Constitution Principle V requires tests for every behavior change, and Principle X requires a frame-time test for every changed UI element.

**Organization**: tasks are grouped by user story so that each story can be implemented and tested on its own.

**Ground rules for every task**:
- **RSpice is used only for implementation ideas.** Never copy or translate RSpice code, comments or text into this repository; write our own (plan.md Summary, research.md R1).
- **Cap builds** at two jobs (`cargo … -j 2`); uncapped test runs have been OOM-killed.

## Format: `[ID] [P?] [Story] Description`

- **[P]**: can run in parallel (different files, no dependency on an incomplete task)
- **[Story]**: the user story the task belongs to (US1, US2, US3)

---

## Phase 1: Setup

**Purpose**: version bump required for the commit (Constitution VII)

- [X] T001 Bump `version` in the workspace `Cargo.toml` from 0.6.2 to 0.6.3, then run `cargo check -j 2` so `Cargo.lock` picks up the new version

---

## Phase 2: Foundational (blocking prerequisites)

**Purpose**: one place that paints all cursor marks, which every story then changes. After this phase the app must look and behave exactly as before, and all existing tests must pass.

- [X] T002 Add `CursorColors { first: Color32, second: Color32 }` to `src/ui/plot_pane/palette.rs`. Add `pub(super) fn cursor_colors(dark_mode: bool) -> CursorColors` and `CursorColors::of(index: usize) -> Color32` ("`first` for 0 and `second` for 1"). For now both fields return today's `cursor(dark_mode)` value, so nothing changes visually. Document both items with `///`.
- [X] T003 Create `src/ui/plot_pane/cursor_marks.rs` and declare it in `src/ui/plot_pane/mod.rs`.
  - The module doc names spec 027 and states that the design is our own, with RSpice used only for ideas.
  - Define the types from data-model.md:
    - `YMark { level: f64, label: String }`
    - `CursorMarks { x: [Option<f64>; 2], y: [Option<YMark>; 2], delta_y: Option<String>, x_tabs: bool, colors: CursorColors }`
  - Add `pub(super) fn paint_cursor_marks(ui: &Ui, transform: &PlotTransform, marks: &CursorMarks, id: Id) -> Option<(f64, f64)>`.
  - The function does what `paint_cursor_lines` and `paint_cursor_labels` in `src/ui/plot_pane/labels.rs` do today: move their code here. It drops non-finite positions and returns `None`.
- [X] T004 In `src/ui/plot_pane/draw.rs`, add `topmost: bool` to the plot frame struct (true for the first plot of a stack and for a single plot). In the cursor section, build a `CursorMarks`:
  - `x` from `view.x_positions()`
  - `y` from this plot's Y cursors, with `label` = `"Y{n}"` for now
  - `delta_y: None`
  - `x_tabs: frame.topmost`
  - `colors: palette::cursor_colors(dark_mode)`

  Then call `paint_cursor_marks` instead of the two old painters.
- [X] T005 [P] In `src/ui/plot_pane/spectrum_plot.rs`, build a `CursorMarks` the same way (`x_tabs: true`) and call `paint_cursor_marks`. Then delete `paint_cursor_lines`, `paint_cursor_labels` and their now-unused imports from `src/ui/plot_pane/labels.rs`, and update that file's module doc.
- [X] T006 Run `cargo test -j 2 --test plot_cursors --test plot_axes_and_cursors` and `cargo test -j 2 --lib plot_pane`, and confirm that nothing changed.

**Checkpoint**: cursor painting is in one module; behavior is unchanged.

---

## Phase 3: User Story 1 - Tell the two cursors apart at a glance (Priority: P1) 🎯 MVP

**Goal**: X1 and Y1 are drawn in the first cursor color and X2 and Y2 in the second, fully opaque and one device pixel wide. No trace color reads as a cursor.

**Independent Test**: place X1, X2, Y1 and Y2 in each theme. Check the colors in contracts/trace-colors.md, contrast ≥ 4.5 : 1, crisp one-pixel lines at 1.0, 1.5 and 2.0 points per pixel, and the new trace colors.

### Tests for User Story 1 (write first; they must fail before the implementation)

- [X] T007 [P] [US1] Unit tests in `src/ui/plot_pane/palette.rs` (`#[cfg(test)]`):
  - `cursor_colors(true)` is `#F2B824` / `#CDD4D9` and `cursor_colors(false)` is `#8F6400` / `#343C42`.
  - Each color is opaque (`a() == 255`).
  - "each has a contrast of at least 4.5 : 1 against its theme's plot background" (`gray(10)` dark, white light), using the existing `contrast` helper.
- [X] T008 [P] [US1] Unit tests in `src/ui/plot_pane/palette.rs` for the trace rules of contracts/trace-colors.md. Add a test-only sRGB → OKLab → OKLCh conversion with a doc comment citing the OKLab definition (Björn Ottosson, 2020). Assert:
  - (3) "every trace hue is ≥ 30° (OKLCh) from `first`"
  - (4) "every trace has chroma ≥ 0.06"
  - (5) dark slots 2 and 6 and light slot 2 are each "≥ 0.1 OKLab from every other slot"
  - the exact new values `#943CFC`, `#B8F800` (dark) and `#14809C` (light)

  Keep the existing 3 : 1 contrast, uniqueness and slot-0 tests. Record in the test the expected hue gaps and chroma from research.md R3 as the source of the values.
- [X] T009 [P] [US1] Integration test in `tests/plot_cursors.rs`. For dark and light themes, place X1, X2, Y1 and Y2, and collect the line shapes inside the plot frame from `f.harness.output().shapes`. Assert:
  - the vertical lines' stroke colors are `cursor_colors(..).first` for X1 and `.second` for X2, and likewise for the horizontal Y1 and Y2 lines
  - no cursor stroke color has alpha below 255

  Then switch the theme through `Settings`/the **Theme** menu, and assert that the colors follow and that the cursor positions in `f.app().plot` are unchanged (US1 scenario 5).
- [X] T010 [P] [US1] Integration test in `tests/plot_cursors.rs`: in the spectrum view with X1 and X2 placed, the line colors equal those of the oscilloscope (US1 scenario 6).
- [X] T011 [P] [US1] Render test in `tests/plot_render.rs` (wgpu, `render-tests` feature). For `with_pixels_per_point` 1.0, 1.5 and 2.0, place X1 on the `rendered_app` plot, render, and look along a row away from traces. Assert that the X1 column differs from its background in exactly one device-pixel column (neighbors within a small tolerance of the background). Keep `cursor_lines_stand_out_in_both_themes` passing.

### Implementation for User Story 1

- [X] T012 [US1] In `src/ui/plot_pane/palette.rs`:
  - Set the `CursorColors` values per contracts/trace-colors.md and delete `CURSOR_OPACITY` and `cursor()`.
  - Replace `DARK[2]` with `#943CFC`, `DARK[6]` with `#B8F800` and `LIGHT[2]` with `#14809C`.
  - Change the module doc to cite `specs/027-rspice-cursor-style/contracts/trace-colors.md` along with spec 004.
- [X] T013 [US1] In `src/ui/plot_pane/cursor_marks.rs`, paint each line in `marks.colors.of(index)`, with stroke width `1.0 / ui.ctx().pixels_per_point()`. Snap each line's x (or y) with `emath::GuiRounding::round_to_pixel_center(ppp)` before painting (research.md R4). Keep clipping to the frame and drawing only lines inside it.
- [X] T014 [P] [US1] Append a note at the top of `specs/004-signal-selector/contracts/trace-colors.md` saying that dark slots 2 and 6 and light slot 2 are superseded by `specs/027-rspice-cursor-style/contracts/trace-colors.md`.
- [X] T015 [US1] Run T007–T011 and `cargo test -j 2 --features render-tests --test plot_render`, and fix any failures.

**Checkpoint**: the MVP is done. The cursors are colored per pair and crisp, and the trace palette is free of cursor-like colors.

---

## Phase 4: User Story 2 - Cursor names as tabs on the plot edge (Priority: P1)

**Goal**: X cursor tabs on the top edge, "Y1 <level>" labels in the cursor color, the ΔY mark, and no translucent boxes.

**Independent Test**: place X1, X2, Y1 and Y2, and check the tabs, labels and ΔY against contracts/cursor-marks.md.

### Tests for User Story 2

- [X] T016 [P] [US2] Unit tests in `src/ui/plot_pane/cursor_marks.rs` for the layout functions:
  - `tab_layout`:
    - an in-view tab is centered on its line with its top at the frame top
    - the width is text width + 6 and at least 14, and the height is 13
    - a tab at the left or right edge is shifted inside the frame
    - when the X1 and X2 tabs would overlap, X2's tab is lowered by one tab height + 1 and stays centered on its line
  - `y_label_top`: the label's bottom is 3 above the line, or its top is 3 below the line when there is no room above.
  - Overlapping Y1 and Y2 labels: Y2's label moves right by Y1's width + 6.
- [X] T017 [P] [US2] Integration tests in `tests/plot_cursors.rs`:
  - With X1 placed, a filled rect shape of X1's color lies at the frame top around the line, and the text "X1" is drawn in `visuals.extreme_bg_color` (US2 scenario 1).
  - With X1 and X2 two pixels apart, both "X1" and "X2" texts are present and do not overlap (scenario 2).
  - A cursor at the frame's left edge keeps its whole tab inside the frame (scenario 3).
  - Y1's text starts with "Y1 " and equals the readout's Y1 value with that prefix, in Y1's color, at the left edge (scenario 4).
  - Y1 near the top puts its label below the line (scenario 5).
  - With Y1 and Y2, a "ΔY …" text equals the readout's ΔY value (scenario 6).
  - Y1 on a plot with a right axis uses the left-axis unit as the readout does (scenario 7).
  - No rect shape with the old translucent `extreme_bg_color.gamma_multiply(0.8)` fill remains inside the frame (FR-008).
- [X] T018 [P] [US2] Integration test in `tests/plot_axes_and_cursors.rs`: with a stacked plot and X1 placed, the text "X1" appears exactly once, on the topmost plot. A Y cursor placed in the lower plot has its label and ΔY there only (research.md R7).
- [X] T019 [US2] Update `cursors_are_labelled_on_the_plot_and_stay_out_of_the_legend` in `tests/plot_cursors.rs`: Y1 and Y2 are found as texts starting with "Y1 " or "Y2 " instead of being equal to "Y1"/"Y2". Keep the X1/X2 checks as they are.

### Implementation for User Story 2

- [X] T020 [US2] In `src/ui/plot_pane/cursor_marks.rs`:
  - Implement `enum TabPlacement { OnLine { index: usize, rect: Rect }, OffView { index: usize, side: Side, rect: Rect } }` (with a local `Side { Left, Right }`).
  - Implement the pure `tab_layout(frame, line_xs, off, tab_sizes)` for `OnLine` (research.md R5) and `y_label_top(line_y, label_height, frame)`.
  - Leave `OffView` placement for US3. Return no `OffView` entries yet.
- [X] T021 [US2] In `paint_cursor_marks` (`src/ui/plot_pane/cursor_marks.rs`):
  - **Tabs** (when `marks.x_tabs`): for each `OnLine` tab, a filled rect with radius 1 in the cursor color, and its name in `FontId::monospace(9.0)` in `ui.visuals().extreme_bg_color`, centered.
  - **Y labels**: each Y label in the cursor color with the same font, at `frame.left() + 4`, with the Y2 shift on overlap.
  - **ΔY mark** (when `marks.delta_y` is `Some` and both Y levels exist): a vertical stroke at `frame.right() − 10` between the clamped levels, ±3 end ticks, width 1, color `visuals().strong_text_color()`, and the text right-aligned 5 left of the stroke.
  - Remove the translucent background boxes.
- [X] T022 [US2] In `src/ui/plot_pane/draw.rs`, fill `YMark.label` with `format!("Y{} {}", i + 1, format_engineering(c.y, c.pane.symbol()))`, the same formatting as the readout's Y lines in `cursors.rs`. Fill `delta_y` with `format!("ΔY {}", format_engineering(y2 − y1, a.pane.symbol()))` when both Y cursors belong to this plot.
- [X] T023 [P] [US2] In `src/ui/plot_pane/spectrum_plot.rs`, fill `YMark.label` and `delta_y` the same way in decibels (`Unit::Decibel` symbol, as the spectrum readout does).
- [X] T024 [US2] Run T016–T019 plus `cargo test -j 2 --test plot_cursors --test plot_axes_and_cursors --features render-tests --test plot_render`, and fix any failures.

**Checkpoint**: US1 and US2 together give the full RSpice look for cursors in view.

---

## Phase 5: User Story 3 - Find a cursor that is outside the view (Priority: P3)

**Goal**: an X cursor beyond the visible range shows an arrow tab at that side; clicking it centers the view on the cursor and keeps the width.

**Independent Test**: place X2, zoom so X2 is to the right, check the "X2›" tab and its tip, click it, and check that X2 is centered with the same window width.

### Tests for User Story 3

- [X] T025 [P] [US3] Unit tests in `src/ui/plot_pane/cursor_marks.rs`:
  - `tab_layout` with cursors off view: a cursor before the range gets an `OffView` tab at the top-left and one after it at the top-right. Two on one side sit next to each other 2 apart, in cursor order from the edge, without overlapping.
  - `centered_window(x, (lo, hi))` returns `(x − w/2, x + w/2)` with `w = hi − lo`.
  - The off-view text is "‹X1"/"X2›" when the monospace font has the glyphs, and "<X1"/"X2>" otherwise. Test with `Fonts::has_glyph` on the app's font definitions from `src/ui/theme.rs`.
- [X] T026 [P] [US3] Integration tests in `tests/plot_cursors.rs`:
  - Zoom the plot (`plot.zoom_x`) so X2 is after the window. The widget labelled "Bring X2 into view" exists, and its text "X2›" is in X2's color at the top right (US3 scenario 1).
  - With X1 and X2 both before the window, both tabs exist at the left without overlap (scenario 2).
  - Clicking "Bring X2 into view" makes the visible X range centered on X2 within one pixel, with the same width (scenario 4), and the tab becomes the in-view "X2" tab.
  - The same on a logarithmic AC plot, where the width is kept in decades.
- [X] T027 [P] [US3] Integration test in `tests/plot_cursors.rs`: in the spectrum view, zoom so X1 is off view, click "Bring X1 into view", and check that the spectrum's X range is centered on X1 with the same width.

### Implementation for User Story 3

- [X] T028 [US3] In `src/ui/plot_pane/cursor_marks.rs`, complete `tab_layout` with `OffView` placement (research.md R6) and add `centered_window`. Add a function choosing "‹X1"/"X2›" or the ASCII fallback with `ui.fonts(|f| f.has_glyph(&font_id, '‹'))`.
- [X] T029 [US3] In `paint_cursor_marks` (`src/ui/plot_pane/cursor_marks.rs`):
  - **Paint**: each `OffView` tab, with the same look as an in-view tab.
  - **Interaction**: `ui.interact(rect, id.with(("cursor-off-view", index)), Sense::click())`, with widget info `WidgetInfo::labeled(WidgetType::Button, ui.is_enabled(), "Bring X{n} into view")`.
  - **Hover**: set `CursorIcon::PointingHand` and add the hover text "X{n} is before the view: click to center on it", or "after".
  - **Click**: return `Some(centered_window(x, current_x_bounds))`.
- [X] T030 [US3] In `src/ui/plot_pane/draw.rs`, apply a returned window with `view.zoom_x(lo, hi)`. The existing `keep_log_range` still limits log axes.
- [X] T031 [US3] Add `pub(super) zoom_request: Option<(f64, f64)>` to `SpectrumView` in `src/ui/plot_pane/spectrum_view.rs` (document it: "X window to apply on the next draw; taken when applied"). In `src/ui/plot_pane/spectrum_plot.rs`, store a returned window there, then `take()` it inside the plot closure and apply it with `pui.set_plot_bounds_x(lo..=hi)` and a repaint request.
- [X] T032 [US3] Run T025–T027 and `cargo test -j 2 --test plot_cursors`, and fix any failures.

**Checkpoint**: all three stories work together and on their own.

---

## Phase 6: Performance (Constitution X)

- [X] T033 Add `cursor_marks_keep_60_fps` to `tests/plot_perf.rs` (ignored in debug builds with the reason stated, like its neighbors):
  - With `million()`, place X1, X2, Y1 and Y2, and zoom with `plot.zoom_x` so X2 is off view (an off-view tab is drawn).
  - Measure the frames of a drag of X1 with `drag_times`, and of scroll-zooming with `scroll`.
  - Assert `assert_60_fps` for both: 95th percentile ≤ 16.7 ms.

---

## Phase 5b: Pointer value box (FR-016, added after review)

- [X] T042 [US2] Replace the bottom-left coordinates readout with a box beside the pointer in `src/ui/plot_pane/labels.rs` (`ReadoutRow`, `pointer_box_rect`, `paint_pointer_box`, unit tests for placement and flipping), called from `src/ui/plot_pane/draw.rs` (X, Y axes and each signal of the plot at the pointer's X) and `src/ui/plot_pane/spectrum_plot.rs` (frequency, level, each spectrum's level)
- [X] T043 [US2] Tests: `the_pointer_readout_gives_both_axes_and_follows_the_pointer` in `tests/plot_cursors.rs` (box beside the pointer, signal rows, flip near the bottom) and `the_spectrum_reads_the_pointer_in_a_box_beside_it` in `tests/plot_view.rs`; describe the box in `docs/manual/plot-pane.md`

---

## Manual and Visual Identity (required for every feature)

**Purpose**: keep the user manual, icon and thumbnail current before the feature is accepted.

- [X] T034 Update the Cursors section of `docs/manual/measurements.md`:
  - X1/Y1 are amber (gold in the light theme) and X2/Y2 grey (slate).
  - X cursor tabs on the top edge; with stacked plots, only on the top plot.
  - Y labels show the level, and the ΔY mark appears when both Y cursors are on one plot.
  - Off-view tabs and click to center.

  Mention in `docs/manual/plot-pane.md` that trace colors were chosen so that none looks like a cursor.
- [X] T035 In `tests/manual_screenshots.rs` `measurement_scenes`, add Y2 to the `cursors` scene (so the ΔY mark shows) and update its expected texts. Add a scene `cursor-off-view` that zooms so X2 is off view and captures the plot showing "X2›". Reference the new image in `measurements.md` with a text alternative.
- [X] T036 Regenerate every screenshot with `RIGELSPICE_UPDATE_ASSETS=1 cargo test -j 2 --features render-tests --test manual_screenshots`. Review every changed image in `docs/manual/images/`; plot scenes change because of the trace colors. Update the text alternatives that name colors, and set the version statement in `docs/manual/README.md` to 0.6.3.
- [X] T037 Review `assets/identity/` (icon and thumbnail) against this feature. Expected: no change, since they show neither plot cursors nor this trace palette. Record the outcome under "Constitution Check → IX Identity" in `specs/027-rspice-cursor-style/plan.md`.
- [X] T038 If `assets/identity/thumbnail.png` changed, tell the maintainer to publish it in the GitHub repository settings (otherwise note "not changed" in plan.md).

---

## Phase 7: Polish & Cross-Cutting Concerns

- [X] T039 Check `src/ui/plot_pane/cursor_marks.rs`, `palette.rs` and the touched callers against Constitution III:
  - `///` docs on every new item
  - no `unwrap` on caller-reachable paths
  - no dead code left from the old painters
- [X] T040 Run the quality gates from the repository root:
  - `cargo fmt --all --check`
  - `cargo clippy -j 2 --all-targets --all-features -- -D warnings`
  - `cargo test -j 2 --all-features`
  - `cargo test -j 2 --release --workspace --all-features -- --include-ignored`
- [ ] T041 Walk through the Manual section of `specs/027-rspice-cursor-style/quickstart.md` (steps 1–9) in the running app, and note any difference from contracts/cursor-marks.md in a follow-up task.

---

## Dependencies & Execution Order

### Phase dependencies

- **Setup (T001)**: none.
- **Foundational (T002–T006)**: after Setup. **It blocks all stories.**
- **US1 (T007–T015)**: after Foundational.
- **US2 (T016–T024)**: after Foundational. Its paint tasks touch `cursor_marks.rs` as US1's do, so if they are done by one person, do US1 first. Its tests do not depend on US1's colors except through `CursorColors::of`, which already exists.
- **US3 (T025–T032)**: after US2's T020 (`TabPlacement`, `tab_layout`) and T021 (tab painting).
- **Performance (T033)**: after the stories that are delivered.
- **Manual and identity (T034–T038)**: after all stories.
- **Polish (T039–T041)**: last.

### Within each story

Tests come first and must fail, then the layout and data, then painting, then the callers, then the test run.

### Parallel opportunities

- **Foundational**: T005 runs alongside T004 (different files).
- **US1**: T007, T008 (same file but independent test functions; do them in one sitting if one agent), T009 + T010 (same file; one agent) and T011 run in parallel. T014 runs alongside T012/T013.
- **US2**: T016, T017 and T018 run in parallel. T023 runs alongside T022.
- **US3**: T025, T026 and T027 run in parallel (T026/T027 share a file).

---

## Parallel Example: User Story 1

```text
Task: "T007 cursor color unit tests in src/ui/plot_pane/palette.rs"
Task: "T009 cursor color integration tests in tests/plot_cursors.rs"
Task: "T011 one-pixel line render test in tests/plot_render.rs"
Task: "T014 supersession note in specs/004-signal-selector/contracts/trace-colors.md"
```

## Parallel Example: User Story 2

```text
Task: "T016 layout unit tests in src/ui/plot_pane/cursor_marks.rs"
Task: "T017 tab, label and ΔY integration tests in tests/plot_cursors.rs"
Task: "T018 stacked-plot tab test in tests/plot_axes_and_cursors.rs"
```

---

## Implementation Strategy

### MVP first (User Story 1)

1. T001 (Setup), then T002–T006 (Foundational).
2. T007–T015 (US1).
3. **Stop and validate**: the cursor pairs have distinct, contrasting, crisp lines, and the traces are recolored.

### Incremental delivery

1. Foundation, then US1 (colors): demo.
2. Add US2 (tabs, labels, ΔY): the full RSpice look for cursors in view; demo.
3. Add US3 (off-view tabs).
4. Performance, manual and identity, polish; then commit with version 0.6.3.

---

## Notes

- [P] tasks touch different files and depend on no incomplete task.
- Every task keeps the app building and the existing tests passing.
- Commit only after the quality gates (T040) pass, with `Cargo.lock` updated (T001).
