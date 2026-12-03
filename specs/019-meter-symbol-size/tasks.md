# Tasks: Meter Symbols Sized Like Sources

**Input**: [plan.md](plan.md), [spec.md](spec.md), [research.md](research.md),
[data-model.md](data-model.md), [contracts/ui.md](contracts/ui.md), [quickstart.md](quickstart.md)

**Tests**: included, as constitution principle V requires them for every behavior change.

Paths are relative to the repository root. Geometry is in grid units, in the default orientation.
Limit cargo to `-j 4` so that builds do not exhaust memory.

## Phase 1: Setup

No setup is needed: no new dependency, file or module.

## Phase 2: Foundational

- [X] T001 In `src/ui/canvas/symbols/mod.rs` add `const CIRCLE_RADIUS: f32 = 0.9;` with a doc comment saying that sources and meters share it, and use it in `body` of `src/ui/canvas/symbols/source.rs`: circle radius `CIRCLE_RADIUS`, leads from (0, ±2) to (0, ±`CIRCLE_RADIUS`). Sources must look unchanged

## Phase 3: User Story 1 - Meters in proportion on the drawing (P1) 🎯 MVP

**Goal**: meter circles match source circles; pins and value text unchanged.

**Independent test**: place a source, a Voltmeter and an Ammeter and compare the circles at several
zoom levels and orientations.

- [X] T002 [US1] Add a `#[cfg(test)] mod tests` to `src/ui/canvas/symbols/meter.rs` that fails today: (a) the meter radius equals `super::CIRCLE_RADIUS`; (b) for all four rotations, mirrored and not, `value_box(o)` is 4 × 1.1 and the distance from the origin to its nearest edge is the radius plus 0.2 (tolerance 1e-4); (c) in every orientation `extent(o)` contains the `+` center `orient(o, (-1.6, -0.6))`, the pins `orient(o, (±2, 0))` and `value_box(o)`; (d) the `+` center is farther than the radius from the origin and outside `value_box(o)`
- [X] T003 [US1] In `src/ui/canvas/symbols/meter.rs`: set the radius to `CIRCLE_RADIUS` (from 1.2), so the leads run from (±2, 0) to the circle; draw the letter with size 1.15 (from 1.5); move the `+` to (-1.6, -0.6) (from (-1.7, -0.7)), keeping size 0.9; set the body half height used by `extent` to 1.05 (from the radius), half width 2; keep `BOX_HALF` (2.0, 0.55) and `GAP` 0.2
- [X] T004 [US1] In `bounds` of `src/ui/canvas/symbols/mod.rs` change the meter entry to `(vec2(2.0, 1.05), Vec2::ZERO)`, taking the half height from the same constant as `extent` in `meter.rs`
- [X] T005 [US1] Run `cargo test -j 4 --all-features`; `tests/meters.rs` and `tests/examples_layout.rs` must pass without changes to pin positions or example files

## Phase 4: User Story 2 - Meter buttons in the component panel (P2)

**Goal**: meter buttons show the same circle size as source buttons.

**Independent test**: compare the buttons in the component panel.

- [X] T006 [US2] In the tests of `src/ui/icons.rs` add a test that `fit` gives the same scale (tolerance 1e-4) for `ComponentKind::Voltmeter`, `ComponentKind::Ammeter` and `ComponentKind::DcVoltageSource` in a 40 × 40 rect; `every_symbol_fits_its_button` must still pass. No production change is expected in `icons.rs`

## Phase 5: Polish

- [X] T007 Regenerate the manual images with `RIGELSPICE_UPDATE_ASSETS=1 cargo test -j 4 --features render-tests --test manual_screenshots`; look at `docs/manual/images/meter-values.png`, `meter-selected.png` and `component-panel.png`, check [contracts/ui.md](contracts/ui.md) item 3, and revert images in `docs/manual/images/` that did not visibly change. Then run `cargo test -j 4 --test manual` and confirm the text of `docs/manual/meters.md` is still accurate
- [X] T008 [P] Review `assets/identity/` against the feature (principle IX) and record the outcome in a new "Implementation outcome" section of `specs/019-meter-symbol-size/plan.md`; report to the maintainer if the thumbnail changes
- [X] T009 [P] Set `version = "0.5.1"` under the workspace package in `Cargo.toml` and update `Cargo.lock`
- [ ] T010 Run the gates from the repository root: `cargo fmt --all --check`; `cargo clippy -j 4 --all-targets --all-features -- -D warnings`; `cargo test -j 4 --all-features`; `cargo test -j 4 --release --workspace --all-features -- --include-ignored`. `specs/018-meter-probes/plan.md` records `the_signal_list_keeps_60_fps_with_1000_signals` as flaky; report any failure with its output
- [ ] T011 Walk through the manual steps of `specs/019-meter-symbol-size/quickstart.md` with `cargo run`, including opening a circuit with meters saved before the change

## Dependencies

T001 → T002 → T003 → T004 → T005 → T006 → T007 → T010 → T011. T008 and T009 can run any time after
T005, and T009 before T010.

US2 depends on US1, because both use the same drawing.

## Parallel opportunities

Only T008 and T009; the rest share files or depend on each other.

## Implementation strategy

The MVP is T001 to T005. T006 protects the panel, and T007 to T011 make the feature acceptable
under the constitution.
