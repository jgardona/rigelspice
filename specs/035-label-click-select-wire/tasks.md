---

description: "Task list for Node Label Click Selects Its Wire"
---

# Tasks: Node Label Click Selects Its Wire

**Input**: Design documents from `specs/035-label-click-select-wire/`
**Prerequisites**: plan.md, spec.md, research.md, data-model.md, quickstart.md
**Tests**: Included, because Constitution V requires tests with every behavior change.
**Build rule**: always cap cargo (`-j2`, `RUST_TEST_THREADS=2`).

## Format: `- [ ] [ID] [P?] [Story] Description with file path`

## Phase 1: Setup

- [X] T001 Bump the version 0.6.10 -> 0.6.11 in `Cargo.toml` (workspace) and update `Cargo.lock` (Constitution VII)

## Phase 2: Foundational

- [X] T002 In `src/app/probes.rs`, factor the "net of a grid point -> `(Target::Net(name), net_signal(name))`" lookup out of the `ProbeHit::Wire` branch of `probe_of` into one private helper, with no behavior change; run the existing probe tests to confirm

**Checkpoint**: existing probe behavior unchanged.

## Phase 3: User Story 1 - Click a label to probe its net (P1) 🎯 MVP

**Goal**: a click on a node label has the same effect as a click on the wire it sits on.
**Independent Test**: on a labeled net with results, click the label and compare with a wire click.

### Tests for User Story 1

- [X] T003 [P] [US1] Create `tests/label_probe.rs` (model on `tests/meters.rs` / `tests/probe_performance.rs`): a label click yields the same active target, signal and `canvas.meters.net_glows` wires as a click on its wire
- [X] T004 [P] [US1] In `tests/label_probe.rs`: a second click on the label, `Esc`, and a click on empty canvas each release the probe and the trace it added
- [X] T005 [P] [US1] In `tests/label_probe.rs`: with no results, a label click sets the same status message as a wire click and does not panic
- [X] T006 [P] [US1] In `tests/label_probe.rs`: dragging a label moves it and does not start a probe; a label overlapping a wire probes the net of the label's anchor

### Implementation for User Story 1

- [X] T007 [US1] Add `ProbeHit::Label(LabelId)` (with `///` doc) to the enum in `src/ui/canvas/interaction.rs`, and map `Some(Item::Label(id))` to it in the Select-tool click block (~l.608); import `LabelId` is already present
- [X] T008 [US1] Handle `ProbeHit::Label(id)` in `probe_of` in `src/app/probes.rs`: find the label in `schematic.labels`, take its `anchor`, and resolve through the T002 helper; return `None` if the label is gone
- [X] T009 [US1] Run `RUST_TEST_THREADS=2 cargo test -j2 --test label_probe` and fix until T003-T006 pass

**Checkpoint**: US1 works alone (labels probe, no highlight yet).

## Phase 4: User Story 2 - Label takes the glow color (P2)

**Goal**: a label on a selected net shows the glow color for text and border, with a translucent fill.
**Independent Test**: select a labeled net; the label is highlighted; release; it returns to normal.

### Tests for User Story 2

- [X] T010 [P] [US2] Unit test in `src/ui/canvas/meter.rs`: `MeterOverlay::label_color` returns the glow color only for an anchor listed in a `NetGlow`, and `None` otherwise (FR-005)
- [X] T011 [P] [US2] In `tests/label_probe.rs`: after a wire click and after a label click, the `NetGlow.anchors` contain the label's anchor; after release they are gone; a label on another net is not included
- [X] T012 [P] [US2] Unit test in `src/ui/canvas/symbols/mod.rs`: the fill color for a glow is the glow color with reduced alpha (not opaque), distinct from the border color

### Implementation for User Story 2

- [X] T013 [US2] Add `anchors: Vec<GridPoint>` (documented: label anchors lying on the net) to `NetGlow` and add `MeterOverlay::label_color(anchor) -> Option<Color32>` in `src/ui/canvas/meter.rs`
- [X] T014 [US2] Fill `anchors` where `NetGlow` values are built in `src/app/probes.rs` (the two `Target::Net` sites ~l.355 and ~l.429, active and hover): the anchors of `schematic.labels` contained in the net's `points`; keep this in `refresh`/overlay building, not per frame
- [X] T015 [US2] Change `draw_label` in `src/ui/canvas/symbols/mod.rs` to take `glow: Option<Color32>`: with a glow, use it for dot, text and border, and fill the box (drawn before the text) with `color.gamma_multiply(0.25)`; without a glow keep the current look (`palette.selected` / `palette.label`)
- [X] T016 [US2] Update the call in `src/ui/canvas/interaction.rs` (~l.865) to pass `state.meters.label_color(l.anchor)`; update any other `draw_label` callers (check `grep -rn draw_label src`)
- [X] T017 [US2] Run the capped tests for T010-T012; then launch the app on an example with an "Out" label and check text legibility in light and dark themes, adjusting the 0.25 alpha if needed

**Checkpoint**: US1 and US2 both work.

## Phase 5: Polish

- [X] T018 [P] Update `docs/manual/probes.md`: describe clicking a label and the highlighted label, with a new illustration of a highlighted label and its text alternative (Constitution VIII)
- [X] T019 Run `cargo fmt`, `cargo clippy -j2 -- -D warnings`, and the full capped `cargo test -j2`; also run the release performance tests the constitution requires before a commit (Principle X)
- [X] T020 Walk through `quickstart.md` manually and tick each scenario

## Dependencies

- T001, T002 first. US1 (T003-T009) before US2 for the shared probe path; US2 tests T010/T012 can start earlier since they touch only canvas code.
- Within a story: tests (fail first) -> implementation -> run.
- Polish after both stories.

## Parallel Opportunities

- T003-T006 are one new file but independent cases; write together.
- T010, T011, T012 touch different files.
- T018 (manual) is parallel to T019.

## Implementation Strategy

MVP = Phase 1-3 (click a label to probe). Ship US2 as the next increment; the feature already works without the highlight.
