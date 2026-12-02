---

description: "Task list for Operating-Point Value Labels"
---

# Tasks: Operating-Point Value Labels

**Input**: Design documents from `specs/016-op-value-labels/`

**Prerequisites**: [plan.md](plan.md), [spec.md](spec.md), [research.md](research.md),
[data-model.md](data-model.md), [contracts/ui-contract.md](contracts/ui-contract.md),
[quickstart.md](quickstart.md)

**Tests**: required by constitution Principle V; write each story's tests first and see them fail.

## Format: `[ID] [P?] [Story] Description`

- **[P]**: can run in parallel (different files, no unfinished dependency)
- **[Story]**: US1 to US3 of [spec.md](spec.md)

## Rules for every task

- English only; no `unsafe`; no new crate; public items get `///` documentation.
- Run every cargo command in a memory-capped scope (see memory note on heavy builds), long ones
  in the background, and do not edit sources while they build:
  `systemd-run --user --scope --quiet -p MemoryMax=4G -p MemorySwapMax=512M -p OOMPolicy=continue env CARGO_BUILD_JOBS=2 RUST_TEST_THREADS=4 nice -n 10 cargo …`

## Phase 1: Setup

- [X] T001 Add `assets/fonts/noto-sans/NotoSans-Bold.ttf` (the Bold face of Noto Sans, OFL, from the same release as the bundled Regular); extend `assets/fonts/noto-sans/README.md` with its source and version (the existing `OFL.txt` covers it)

## Phase 2: Foundational (blocks all stories)

- [X] T002 In `src/ui/theme.rs`, embed the bold file with `include_bytes!`, register it in `font_definitions()` as font data, and add a family `FontFamily::Name("bold".into())` with the bold face first and the proportional fallbacks after it; expose a documented `pub fn bold_family() -> FontFamily` (or const name) and add a unit test that `font_definitions()` contains the family
- [X] T003 In `src/ui/canvas/probe.rs`, add the documented enum `LabelStyle { Named(String), ValueOnly(String) }` and change `ProbeMarker.label` from `String` to `LabelStyle`; update the compile errors in `src/ui/canvas/` and `src/app/probing.rs` so existing behavior is unchanged (`Named` everywhere)

**Checkpoint**: builds; all existing tests pass unchanged except those reading `label` as a string.

## Phase 3: User Story 1 - Read op results as bare values (Priority: P1) 🎯 MVP

**Goal**: after an op run, the marker tag shows only the value and unit.

**Independent Test**: probe a node, run an op, the drawn tag reads `10 V`, with no `v(`, `i(` or `=`.

- [X] T004 [US1] Write failing unit tests beside `src/app/probing.rs`: with an op result the marker label is `LabelStyle::ValueOnly` holding exactly the value text for a voltage, a differential and a current probe; with the signal missing from the op data it is `Named(signal)`; the pending marker is `Named` (covered by the UI tests in `tests/probe_tool.rs` through `canvas.probe_markers`)
- [X] T005 [US1] Update `tests/probe_tool.rs`: the op assertion that expects `v(vin) = 10 V` (around line 529) now expects `10 V`, and add an assertion that no drawn text contains `v(vin)` or `=`; keep the zoom-scaling check working with the new string
- [X] T006 [US1] In `src/app/probing.rs`, change the `label` closure (around line 288) to return `LabelStyle::ValueOnly(value)` when `values` has the signal, else `LabelStyle::Named(signal.to_owned())`; use `Named(first.signal.clone())` for the pending marker (around line 350)
- [X] T007 [US1] In `src/ui/canvas/probe.rs`, make the `tag` closure take the label text from `LabelStyle` (either variant's string) so the pill is sized to it; run T004 and T005 until they pass
- [X] T008 [US1] Search `src/` for any other place that builds a `"{signal} = {value}"` string for canvas or export (`grep -rn '} = {' src/`); if one draws an op result on the canvas, route it through `LabelStyle`

**Checkpoint**: US1 works with regular weight; independently testable.

## Phase 4: User Story 2 - Value labels are easy to see (Priority: P2)

**Goal**: value labels are bold in both themes.

**Independent Test**: after an op run the value tag is drawn with the bold family.

- [X] T009 [US2] Add a failing UI test in `tests/probe_tool.rs`: after an op run, the shape for the value text uses the bold family (inspect the drawn galley font via the `common` helpers, extending `tests/common/` if needed), in the light and in the dark theme
- [X] T010 [US2] In `src/ui/canvas/probe.rs`, draw `ValueOnly` tags with `FontId::new(size, theme::bold_family())` and `Named` tags with the regular family; keep the zoom scaling `k`, the pill and the placement unchanged
- [ ] T011 [US2] Check overlap: in `tests/probe_tool.rs` add a test with two probes on adjacent nodes in the op scene confirming the tags' rectangles do not overlap more than the regular-weight tags did (compare against a regular-weight baseline of the same scene) (not done)

**Checkpoint**: US1 and US2 work together.

## Phase 5: User Story 3 - Other analyses keep full labels (Priority: P3)

**Goal**: nothing changes outside the op analysis.

**Independent Test**: a transient run draws `v(vin)`-style names in regular weight, as before.

- [X] T012 [US3] Add tests in `tests/probe_tool.rs`: after a transient run (and an AC run if the fixture supports it) the tag text is the signal name and the font is the regular family; the same holds for a probe whose signal is missing from the op data
- [X] T013 [US3] Fix any failure of T012 in `src/app/probing.rs` or `src/ui/canvas/probe.rs`; no change is expected because T006 only yields `ValueOnly` for op values

## Phase 6: Polish and cross-cutting

- [ ] T014 [P] Update `tests/probe_perf.rs` so its scene runs an op simulation with 20 probes, drawing bold tags; run it in release with `--include-ignored` and confirm the 95th percentile frame time is at most 16.7 ms (Principle X) (not done: not run in release)
- [X] T015 [P] Update `docs/manual/probe.md`, section "Probing an operating point": the marker says only the value, such as `5 V`, in bold; the signal is told by the marker color and the **Probed** group of the signal list; update the figure's alt text
- [ ] T016 [P] Add or adjust the op probe scene in `tests/manual_screenshots.rs` and regenerate the probe screenshot under `docs/manual/` so it shows the bare bold values (not done: the existing probe screenshots are transient scenes and still accurate; no op scene added)
- [X] T017 Record the identity review in the commit message: icon and thumbnail unchanged, nothing to report to the maintainer (Principle IX)
- [X] T018 Bump `version` in `Cargo.toml` from `0.4.8` to `0.4.9` and update `Cargo.lock` in the same change (Principle VII)
- [X] T019 Run `cargo fmt --check`, `cargo clippy --all-targets -- -D warnings` and the full `cargo test` (capped); then walk through [quickstart.md](quickstart.md) once by hand in both themes (clippy ran on lib and bins only: `tests/examples_layout.rs` already has an unused import that fails `--all-targets`)

## Dependencies and order

- Phase 1 then Phase 2 block everything.
- US1 (Phase 3) is the MVP and has no dependency on US2 or US3 beyond Phase 2.
- US2 depends on US1 (T010 edits the same draw code as T007).
- US3 depends on US1; its tests can be written alongside US2.
- T014 to T016 are parallel (different files); T017 to T019 run last.

## Parallel examples

- Phase 6: T014, T015 and T016 together.
- US1: T004 (`src/app/probing.rs`) and T005 (`tests/probe_tool.rs`) together before T006.

## Implementation strategy

1. MVP: Phases 1 to 3 give bare values in regular weight.
2. Add bold (US2), then the regression guard (US3).
3. Finish with manual, performance, version and gates.
