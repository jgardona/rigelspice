---
description: "Task list for cursor toggle buttons"
---

# Tasks: Cursor Toggle Buttons

**Input**: Design documents from `specs/021-cursor-toggle-buttons/`

**Prerequisites**: plan.md, spec.md, research.md, data-model.md, contracts/ui.md, quickstart.md

**Tests**: Required by constitution Principles V and X. Write each story's tests first and see
them fail.

**Cargo**: Run every cargo command in the memory-capped scope of
[quickstart.md](quickstart.md), and do not edit sources while a build runs.

## Phase 1: Setup

No setup: no new dependency, module or file in `src/`.

## Phase 2: Foundational

- [X] T001 In `src/ui/plot_pane/cursors.rs`, add the documented helper `pub(super) fn cursor_button(ui: &mut Ui, label: &str, placed: bool, hover: &str) -> bool`, which adds `egui::Button::new(label).selected(placed)` with `.on_hover_text(hover)` and returns `.clicked()`

**Checkpoint**: Both views can draw a toggle button.

## Phase 3: User Story 1 - Add and remove one cursor with its button (P1) 🎯 MVP

**Goal**: Each of X1, X2, Y1 and Y2 adds its cursor, and removes only that one, in both views.

**Independent Test**: Place all four, move them, press one button; only its cursor is gone.

- [X] T002 [P] [US1] In `tests/plot_cursors.rs`, using `voltage_and_current()`, test for each of X1, X2, Y1, Y2: with all four placed at positions other than the default (via `f.app_mut().plot.place_x` / `place_y`), clicking its button removes only it and leaves the other three equal to before; clicking again adds it at the default position (equal to the one a first click gave). Also test that an X cursor attached to `v(out)` with `Snap::Samples` comes back with `attach == None`, and that removing X1 removes `ΔX` from the readout while the X2 values stay
- [X] T003 [P] [US1] In `tests/plot_view.rs`, using `spectrum_of_two_tones()`, test that each of the four buttons adds and then removes only its own cursor in `plot.spectrum.x_cursors` / `y_cursors`, leaving the others and the waveform cursors unchanged
- [X] T004 [US1] In `src/ui/plot_pane/mod.rs`, replace the four `ui.button(..)` calls for X1, X2, Y1, Y2 with `cursor_button`, passing `is_some()` of the cursor. On click: if placed, set `view.x_cursors[i]` / `view.y_cursors[i]` to `None` and clear `view.dragging` when it equals `CursorRef::X(i)` / `CursorRef::Y(i)`; otherwise call `view.place_x` / `view.place_y` with the present default positions (`cx ∓ w / 6.0`, `cy ∓ h / 6.0`). Leave `view.features` unchanged. Hover texts, verbatim: "Add or remove X cursor 1 (key 1 places it)", "Add or remove X cursor 2 (key 2 places it)", "Add or remove Y cursor 1 (Shift+1 places it)", "Add or remove Y cursor 2 (Shift+2 places it)"
- [X] T005 [US1] In `header` of `src/ui/plot_pane/spectrum_view.rs`, do the same for `state.x_cursors`, `state.y_cursors` and `state.dragging`, with the default positions already there (including the `10f64.powf` of a logarithmic axis) and the same four hover texts

**Checkpoint**: `cargo test --test plot_cursors --test plot_view` passes.

## Phase 4: User Story 2 - Buttons always show which cursors exist (P2)

**Goal**: The toggled state follows the cursors, however they were added or removed.

**Independent Test**: Place cursors with the keyboard, then press Clear cursors, watching the
buttons.

- [X] T006 [P] [US2] In `tests/plot_cursors.rs`, test the buttons' `accesskit_node().toggled()` (see `tests/paintings.rs`): off at first; on after placing with keys `1`, `2`, `Shift+1`, `Shift+2` over the plot; pressing a key again moves and never removes; all off after **Clear cursors**; a Y button is off after its cursor is pruned because its plot is gone (stacked layout, then hide the signal of that unit)
- [X] T007 [P] [US2] In `tests/plot_view.rs`, test that with different cursors in the waveform and spectrum views, switching with **Spectrum** shows the toggled state of the view on screen
- [X] T008 [US2] In `src/ui/plot_pane/mod.rs`, where `view.retain_y_cursors(traces)` is called after the header, call `ui.ctx().request_repaint()` when it removed a cursor (compare `view.y_cursors` before and after), so the button does not stay a frame behind

**Checkpoint**: All acceptance scenarios of spec.md pass.

## Phase 5: Performance

- [X] T009 In `tests/plot_perf.rs`, add a test, ignored in debug builds with the same `cfg_attr` reason as the others, that loads `million()` with `v(a)` and `v(b)` shown and no measurements, clicks X1, X2, Y1 and Y2 repeatedly (at least 20 timed frames, covering adding and removing, using `common::frame_time`) and checks `common::assert_60_fps`. Run it with `cargo test --release --test plot_perf -- --include-ignored`. If it fails, report the measured time to the maintainer; do not loosen the limit

## Phase 6: Manual, Version and Visual Identity

- [X] T010 [P] In `docs/manual/measurements.md`, say that each button adds its cursor, is shown as toggled while it exists and removes only that cursor when pressed again; keys place and move but never remove; **Clear cursors** removes all
- [X] T011 [P] In `docs/manual/math-and-spectrum.md`, say that the spectrum view's own cursor buttons behave the same way
- [X] T012 Bump the version 0.5.2 → 0.5.3 in `Cargo.toml` and `Cargo.lock`, and the version statement in `docs/manual/README.md`
- [X] T013 Regenerate the screenshots with `tests/manual_screenshots.rs` (set the variable named by `UPDATE_VARIABLE` in `tests/common/assets.rs` to `1`), review `docs/manual/images/cursors.png`, `spectrum.png` and every other changed image, and check that cursor buttons show as toggled
- [X] T014 [P] Review the icon and thumbnail in `assets/identity/` and record the outcome (expected: no change) in `specs/021-cursor-toggle-buttons/plan.md`

## Phase 7: Validation

- [ ] T015 Run the four gates of `specs/021-cursor-toggle-buttons/quickstart.md`; all must pass
- [X] T016 Follow the "By hand" steps of `specs/021-cursor-toggle-buttons/quickstart.md`, or ask the maintainer to

## Dependencies & Execution Order

- T001 blocks T004 and T005.
- US1: T002 and T003 first, then T004 and T005.
- US2 depends on US1: its state display comes from T004 and T005. T006 and T007, then T008.
- T009 depends on US1.
- T010 to T014 depend on US1 and US2; T013 follows T012.
- T015 and T016 are last.

## Parallel Opportunities

- T002 with T003 (different files).
- T006 with T007.
- T010, T011 and T014.

## Implementation Strategy

The MVP is T001 to T005: it already removes the need for Clear cursors. US2 then verifies the
button state, followed by performance, manual and gates. Commit only when the maintainer asks.
