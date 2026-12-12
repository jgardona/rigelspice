---

description: "Task list for meters without the value box"
---

# Tasks: Meters Without the Value Box

**Input**: Design documents from `/specs/032-meter-no-value-box/`

**Prerequisites**: [plan.md](plan.md), [spec.md](spec.md), [research.md](research.md), [data-model.md](data-model.md), [contracts/ui.md](contracts/ui.md), [quickstart.md](quickstart.md)

**Tests**: required. Constitution Principle V (tests for every behavior change) and X (performance test of changed UI stays green).

**Organization**: by user story. US1 (no rectangle on the canvas) and US2 (value stays) are P1 and are done together in one function; US3 (palette) is P2.

**Ground rules for every task**:
- **Cap builds and tests**: `systemd-run --user --scope -p MemoryMax=4G -p MemorySwapMax=512M -p OOMPolicy=continue env CARGO_BUILD_JOBS=2 RUST_TEST_THREADS=2 nice -n 10 cargo …` (memory `cap-heavy-cargo-builds`).
- Do not edit sources while a build or test run is in progress.
- Every public item gets a `///` comment; no `unwrap` outside tests; no new dependency.

## Format: `[ID] [P?] [Story] Description`

---

## Phase 1: Setup

- [X] T001 Confirm `.specify/feature.json` points at `specs/032-meter-no-value-box`.
- [X] T002 Bump `version` in the workspace `Cargo.toml` from 0.6.7 to 0.6.8 and run `cargo check` so `Cargo.lock` follows (Constitution VII).

---

## Phase 2: Foundational

- [X] T003 In `src/ui/canvas/symbols/meter.rs`, rename `value_box` to `value_area` (same body, doc comment: "where the value is written; not drawn") and update its re-export in `src/ui/canvas/symbols/mod.rs` and the use in `src/ui/canvas/meter.rs` (`draw_values`). Behavior unchanged; `cargo check` must pass.

---

## Phase 3: User Story 1 - A clean meter on the drawing (P1)

**Goal**: no rectangle is drawn for a meter in any orientation or state.

**Independent Test**: place a Voltmeter and an Ammeter, rotate and mirror them: no rectangle.

- [X] T004 [US1] In `src/ui/canvas/symbols/meter.rs` `draw`, remove the `value_area` rect computation and the `pen.painter.rect_stroke(..)` call, and remove imports and `Pen` fields that become unused (`CornerRadius`, `StrokeKind`, and any dead `pub(super)` access added only for it). Keep circle, leads, letter, `+`.
- [X] T005 [US1] In the `tests` module of `src/ui/canvas/symbols/meter.rs`, add a test that draws each meter in all 8 orientations into an `egui` painter and asserts that no `Shape::Rect` is produced (circle, lines and text only). Keep `the_value_box_keeps_its_size_and_gap` (renamed `the_value_area_keeps_its_size_and_gap`) and `the_extent_holds_the_whole_symbol` passing: the canvas `extent` still holds the value area (research R2).

---

## Phase 4: User Story 2 - The value stays, without the box (P1)

**Goal**: values appear exactly as today after `.op`.

**Independent Test**: run `.op` on the meter circuit: same text, position and size as before.

- [X] T006 [US2] In `tests/meters.rs`, reword the test names and comments that say "value boxes" (`an_operating_point_fills_the_value_boxes`, `other_analyses_leave_the_boxes_empty_and_the_meter_signals_unchecked`, `a_failed_run_empties_the_value_boxes`) to "values"; the assertions stay as they are and must still pass (FR-003, FR-005).
- [ ] T007 [P] [US2] In `src/ui/canvas/meter.rs`, add a unit test (or extend an existing one) that `draw_values` centers the text in `value_area(orientation)` translated to the component position and still shrinks a long value to 94 % of the area width, for the four rotations (FR-003, FR-004).
- [ ] T008 [P] [US2] In `tests/meters.rs`, add a test that a click on the value text position selects the meter after an `.op` run (FR-007).

---

## Phase 5: User Story 3 - Centered icons in the component panel (P2)

**Goal**: the meter buttons show the symbol with no rectangle, centered, with the scale of the source buttons.

**Independent Test**: open the component panel; check the two meter icons.

- [X] T009 [US3] In `src/ui/canvas/symbols/meter.rs`, add `pub(super) fn body_extent(o: Orientation) -> Rect` (the body only: `-2.0..2.0` by `±BODY_HALF_HEIGHT`, oriented, without the value area) and use it inside `extent` as the body part.
- [X] T010 [US3] In `src/ui/canvas/symbols/mod.rs`, add `pub fn icon_half_extent(params, o) -> Vec2` and `pub fn icon_center(params, o) -> Vec2`: for meters they use `meter::body_extent`; for every other part they return `symbol_half_extent` and `symbol_center`. Document both.
- [X] T011 [US3] In `src/ui/icons.rs` `fit`, call `icon_half_extent` and `icon_center` instead of `symbol_half_extent` and `symbol_center` (update the import). Do not change `MARGIN`.
- [X] T012 [US3] In the `tests` module of `src/ui/icons.rs`, keep `meter_buttons_have_the_scale_of_the_source_buttons` and `every_symbol_fits_its_button` passing, and add a test that for both meters the symbol body is centered in the button (`center - rect.center()` below 0.01) and that the icon draws no `Shape::Rect` (FR-006).
- [ ] T013 [P] [US3] In `tests/component_panel.rs`, add or adjust a test that the Voltmeter and Ammeter buttons still exist with their tooltips and can be clicked to place a part.

---

## Phase 6: Polish and cross-cutting

- [X] T014 [P] In `docs/manual/meters.md` (line 36, "Reading an operating point"), replace "in the box under it. The boxes are empty for other analyses" with text saying the value is written under the meter and that nothing is written for other analyses; fix any other mention of the box in `docs/manual/` (search for "box" near "meter").
- [X] T015 Regenerate the manual screenshots `meter-values`, `meter-selected` and the palette image through `tests/manual_screenshots.rs` (capped run, ignored-test flag as that file documents); check each image shows no rectangle and that every image keeps its text alternative (Constitution VIII).
- [ ] T016 [P] Review the application icon and the thumbnail: they do not show a meter, so expect no change; record the outcome in `specs/032-meter-no-value-box/plan.md` under a "Visual identity review" line (Constitution IX).
- [ ] T017 Run the full capped checks: `cargo fmt --check`, `cargo clippy --all-targets -- -D warnings`, `cargo test` (including `tests/meter_performance.rs` and the release performance tests required before commit, Constitution X).
- [ ] T018 Walk through [quickstart.md](quickstart.md) by hand, including opening a document saved by the previous version (FR-008), and tick the tasks.

---

## Dependencies and order

- T001-T002 first; T003 before everything else (rename touches three files).
- US1 (T004-T005) and US2 (T006-T008) depend on T003. T004 changes drawing only, so US2 tests can run against it.
- US3 (T009-T013) depends on T003; T009 -> T010 -> T011 -> T012. It is independent of US1/US2 behavior.
- Polish (T014-T018) after all stories; T015 needs T004 and T011.

## Parallel opportunities

- T007 and T008 (different files) after T004.
- T013 in parallel with T012.
- T014 and T016 in parallel with the code tasks of any story.

## Implementation strategy

- **MVP**: Phases 1-4 (canvas without the rectangle, values unchanged). It is shippable alone; the palette still shows the old rectangle only if T004 is not shared, but both use `draw`, so the rectangle is gone from the palette at T004 too and US3 then only centers the icon.
- Then US3 for the centering, then Polish.
