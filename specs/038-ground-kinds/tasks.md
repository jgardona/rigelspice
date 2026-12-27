# Tasks: Ground Kinds

**Input**: Design documents from `specs/038-ground-kinds/`

**Prerequisites**: [plan.md](plan.md), [spec.md](spec.md), [research.md](research.md),
[data-model.md](data-model.md), [contracts/](contracts/), [quickstart.md](quickstart.md)

**Tests**: included, as constitution Principle V requires. Write each story's tests first and see
them fail.

Paths are from the repository root. `CORE` is `crates/rigelspice-core`. Cap cargo jobs on heavy
runs (`CARGO_BUILD_JOBS=4`).

## Phase 1: Setup

Nothing to set up: no new dependency, crate or module.

## Phase 2: Foundational (blocks all stories)

**Purpose**: the two kinds exist, are drawn, and behave everywhere as the ordinary ground.

- [X] T001 In `CORE/src/schematic/component/mod.rs`: add `ChassisGround` and `DigitalGround` after
  `Ground` in `ComponentKind`, `ComponentKind::ALL` (44 → 46) and `ComponentParams`; add
  `///`-documented `pub fn is_ground(self) -> bool` on `ComponentKind` (true for the three); give
  them display names "Chassis Ground" and "Digital Ground", no designator letter, the `GROUND`
  terminals, no parameters and an empty main value, in every exhaustive match; in the
  `terminal_counts` test expect 1 for all three
- [X] T002 Replace every comparison with the ordinary ground by `is_ground()`:
  `CORE/src/connectivity.rs` (net `0`), `CORE/src/check.rs` (NoGround warning),
  `CORE/src/schematic/edit.rs` (`set_label_offset` refuses any ground),
  `src/ui/canvas/labels.rs` (`component_text` is `None`), `src/ui/canvas/interaction.rs`
  (double-click opens no dialog). Then
  `grep -rn "Kind::Ground\|Params::Ground" src CORE/src` and confirm that each remaining hit is
  right: `netlist/layout.rs` keeps importing ordinary grounds, and `document/format.rs` is done in T011
- [X] T003 Add the two variants to the `Ground` arms of the exhaustive matches in
  `CORE/src/netlist/writer.rs` (no element lines) and `CORE/src/document/format.rs`
  (`placement_extras` returns nothing for them)
- [X] T004 [P] In `src/ui/canvas/symbols/passive.rs` add `chassis_ground` and `digital_ground` with
  the coordinates of `contracts/ui.md`; in `src/ui/canvas/symbols/mod.rs` draw them, give them the
  bounds of `Ground`, and in `drawn_extent` use `is_ground()` on the kind of the params with half
  `(0.7, 0.65)` and center `(0, 0.65)` for all three (digital reaches y = 1.3)
- [X] T005 [P] In `src/ui/component_bar.rs` `slot()`: Passives 4 Ground, 5 Chassis Ground, 6
  Digital Ground; renumber Transformer through TransmissionLine4 to 7–12
- [X] T006 [P] In `CORE/tests/performance.rs` subtract all three ground kinds from the expected
  element count; run `cargo test --workspace --no-run` and complete any match the compiler still
  reports

**Checkpoint**: the workspace compiles; nothing attaches the new kinds by key yet.

## Phase 3: User Story 1 - Choose a ground kind with G (P1) MVP

**Goal**: `G` cycles ground → chassis → digital → ground, and a click places the kind shown.

**Independent test**: press `G` one to four times, placing a ground after each.

- [X] T007 [US1] In `tests/part_keys.rs` add a test: four presses of `G` attach Ground,
  ChassisGround, DigitalGround, Ground; a click places the attached kind, which stays attached;
  `G` while a resistor is attached gives Ground; the status line contains "G again for the next"
- [X] T008 [US1] In `src/ui/part_keys.rs` make the family
  `(Key::G, &[Ground, ChassisGround, DigitalGround])`; in its tests keep only the Resistor line in
  `a_family_of_one_keeps_its_kind` and assert `key_of(DigitalGround) == Some((Key::G, 3))`

**Checkpoint**: story 1 works by keyboard; the status line and tooltips follow from the family.

## Phase 4: User Story 2 - Simulate and keep the circuit (P2)

**Goal**: the new grounds simulate as node `0` and survive saving.

**Independent test**: simulate, save and reopen a divider grounded with each kind.

- [X] T009 [P] [US2] In `CORE/tests/file_roundtrip.rs`: exclude the new kinds from
  `full_schematic` as the meters are excluded, and add tests from `contracts/circuit-file.md`:
  all three kinds keep kind, position, rotation and mirroring; the version is 11 with a new kind
  and unchanged without; a ground without `k` loads as ordinary; an unknown `k` loads as ordinary
  with a warning; version 12 is refused
- [X] T010 [P] [US2] In `CORE/tests/ngspice_e2e.rs`: skip `is_ground()` kinds in the
  `every_kind_circuit` loop and place one chassis and one digital ground on node `0` there; add a
  test that a resistor divider grounded with each kind gives the same operating point (tolerance
  1e-9 V; expected value analytical)
- [X] T011 [US2] In `CORE/src/document/format.rs`: set `FORMAT_VERSION` to 11 and add
  `VERSION_WITH_GROUND_KINDS = 11`, chosen before the other versions when such a ground exists;
  write `"k":"chassis"` or `"k":"digital"` on the `#gndN` line (collect grounds with
  `is_ground()`; ordinary ones get no `k`); on reading, pick the kind from the placement's
  `hint.kind`, warning on an unknown value
- [X] T012 [US2] In `CORE/src/schematic/edit.rs` tests: copy, paste and undo keep each ground
  kind, and `set_label_offset` refuses all three

**Checkpoint**: stories 1 and 2 work.

## Phase 5: User Story 3 - Find the grounds without the keyboard (P3)

**Goal**: each kind is in the panel with its own icon and tooltip, and in the manual.

**Independent test**: place each from the panel and read its tooltip and manual entry.

- [X] T013 [US3] In `tests/component_panel.rs` add a test: the panel holds Ground, Chassis Ground,
  Digital Ground in that order, with the tooltips of `contracts/ui.md`, and clicking each attaches
  its kind (tooltips and icons come from T001, T005, T008)
- [X] T014 [P] [US3] In `docs/manual/components.md` describe **Chassis Ground** and
  **Digital Ground** beside **Ground**, stating that all three are node `0`; in
  `docs/manual/shortcuts.md` change the `G` row to "ground; again: chassis, digital"; check the
  ground sentences in `docs/manual/first-circuit.md`

**Checkpoint**: all stories work.

## Phase 6: Performance

- [X] T015 Add `tests/ground_kinds_performance.rs`, following
  `tests/model_library_performance.rs` (ignored in debug builds, with the reason): on a circuit of
  several hundred parts, press `G` repeatedly while moving the pointer and assert a 95th
  percentile frame time under 16.7 ms

## Phase 7: Manual and Visual Identity

- [X] T016 In `tests/manual_screenshots.rs` add a scene of the three placed grounds, referenced
  with a text alternative from `docs/manual/components.md`; regenerate with
  `RIGELSPICE_UPDATE_ASSETS=1 cargo test --features render-tests --test manual_screenshots`,
  review the changed images (component panel included) and set the version statement in
  `docs/manual/README.md`
- [X] T017 Review `assets/identity/` icon and thumbnail and record the outcome in
  `specs/038-ground-kinds/plan.md` (expected: no change; if the thumbnail changes, tell the
  maintainer to publish it)

## Phase 8: Polish

- [X] T018 Set the version in `Cargo.toml` to the next patch (0.6.14 if unchanged) and update
  `Cargo.lock`
- [X] T019 Run the four gates and the by-hand checks of `specs/038-ground-kinds/quickstart.md`
  (2026-12-27: by hand confirmed by the maintainer. One release test outside this feature,
  `measuring_a_million_points_is_fast`, fails: about 42 ms against 30 ms here, and about 38 ms on
  the commit before this feature. All other gate checks pass.)

## Dependencies and Execution Order

- Phase 2 blocks everything: T001 first, then T002–T005, then T006.
- US1 needs only Phase 2. US2 needs only Phase 2 and can run before or beside US1. US3's test
  (T013) needs T008.
- T015 and T016 follow the stories; T018 before T019. T016 reads the version set in T018.

## Parallel Opportunities

- Phase 2: T004, T005 (separate files, after T001)
- US2: T009 and T010, then T011
- Across stories: US1 (`part_keys`) and US2 (core) share no file

## Implementation Strategy

MVP is Phase 2 and US1: the grounds can be chosen, placed and simulated, because Phase 2 already
makes them node `0`. Do not release before US2, since without it saving a circuit loses the new
grounds. Then add US3 and the closing phases.
