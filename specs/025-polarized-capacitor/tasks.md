# Tasks: Polarized Capacitor Symbol

**Input**: Design documents from `/specs/025-polarized-capacitor/` (plan.md, spec.md, research.md,
data-model.md, contracts/, quickstart.md)

**Tests**: required by constitution Principle V. Write each story's tests first and see them fail.

**Paths**: `core/` below means `crates/rigelspice-core/`. Run every compile and test capped, in the
background, without editing sources meanwhile (an uncapped run got the editor killed):

```sh
systemd-run --user --scope --quiet -p MemoryMax=4G -p MemorySwapMax=512M -p OOMPolicy=continue \
    env CARGO_BUILD_JOBS=2 RUST_TEST_THREADS=4 nice -n 10 cargo test --all-features
```

Every commit needs the constitution gates and the version increment (this feature ends at
`0.6.1`, see T024) with `Cargo.lock` in the same commit. `ngspice` tests use the feature
`ngspice-tests`.

## Phase 1: Setup

- [X] T001 Confirm the baseline — not run on the clean branch; the full capped suite was run on the finished change instead (1214 passed, 0 failed, 21 ignored)

## Phase 2: Foundational (blocks all stories)

**Purpose**: the new kind exists everywhere the compiler requires, with no behavior beyond a placeholder.

- [X] T002 Add `ComponentKind::PolarizedCapacitor` and `ComponentParams::PolarizedCapacitor(CapacitorParams)` in `core/src/schematic/component/mod.rs`: `ALL` grows from 43 to 44 with the new kind right after `Capacitor`; `letter()` is `Some('C')`; `display_name()` is "Polarized Capacitor"; the pin table is `TWO_H` (pin 1 left, the positive pin); `meta()`, `values()`, `values_mut()` and the value label behave as `Capacitor` (fields `c` and optional `ic`, same validation, data-model.md); `defaults()`, `kind()` and every other exhaustive match in `core/src/` and `src/` get the new arm (use or-patterns with `Capacitor` where the behavior is the same); the existing test `every_kind_supports_every_edit` in `core/src/schematic/edit.rs` must pass for all 44
- [X] T003 [P] (also: panel widened from 234 to 280 points so six buttons fit per row; the 1280x720 no-scroll test needed it, maintainer's choice) Panel slot in `src/ui/component_bar.rs`: `PolarizedCapacitor => (Passives, 2)` and shift `Inductor`, `Ground`, transformers and lines up by one (Passives positions 3 to 10); update `tests/component_panel.rs` line 110 to `48` items ("44 components and 4 tools") and any test that depends on the old positions or the four-per-row wrap
- [X] T004 [P] Placeholder drawing in `src/ui/canvas/symbols/mod.rs`: draw `PolarizedCapacitor` with the plain `passive::capacitor` and give it the same extents as `Capacitor` (line 242 area); give it a panel icon in `src/ui/icons.rs` that reuses the plain capacitor's icon for now

**Checkpoint**: `cargo test --all-features` passes with the kind placeable, wirable and editable.

## Phase 3: User Story 1 - Place a Polarized Capacitor (P1) 🎯 MVP

**Goal**: place, wire, set values and simulate the polarized capacitor with the right symbol.

**Independent Test**: quickstart steps 1 and 3.

### Tests

- [X] T005 [P] [US1] Netlist and ngspice tests in `core/tests/polarized_capacitor.rs`: the netlist body of a `PolarizedCapacitor` with `c` = `1u` and `ic` = `0` is exactly `C1 a b 1u ic=0`, the line of a plain capacitor; with feature `ngspice-tests`, an RC low-pass AC run with a polarized capacitor gives the same `v(out)` as with a plain one (equal to the last printed digit; source: identical element line, so analytical equality), and a transient with `ic` set starts from that voltage across pin 1 to pin 2
- [X] T006 [P] [US1] Symbol and edit tests in `tests/polarized_capacitor.rs`: the panel offers an item named "Polarized Capacitor" under Passives with a tooltip; placing it, then rotating (4 angles) and mirroring, keeps the `+` mark at pin 1 (test the strokes the drawing emits, as `tests/painting_render.rs` does for paintings, or the drawn point nearest pin 1); copy, paste, delete, undo and redo keep the kind; the parameter popup shows **Capacitance** and **IC** and applying an invalid capacitance is blocked as for `Capacitor` (as in `invalid_values_block_apply` in `src/ui/param_dialog.rs`)

### Implementation

- [X] T007 [US1] Writer in `core/src/netlist/writer.rs`: make the `ComponentParams::Capacitor(p)` arm (line 598) also match `PolarizedCapacitor(p)` so the element line is identical (FR-004, FR-005); the unit test next to line 871 gains the polarized case
- [X] T008 [US1] Draw the symbol in `src/ui/canvas/symbols/passive.rs` as `polarized_capacitor(pen)`: lead from (-2,0) to (-0.25,0), straight plate `(-0.25,-0.8)–(-0.25,0.8)`, curved plate as a polyline arc through `(0.55,-0.8)`, `(0.25,0)`, `(0.55,0.8)`, its middle nearest the straight plate as in Qucs-S, lead from (0.25,0) to (2,0), and a `+` of two 0.4-long strokes centered at (-0.9,-0.9), clear of the lead end; dispatch it from `symbols/mod.rs` (line 394 area) replacing the T004 placeholder (R5)
- [X] T009 [US1] Panel icon in `src/ui/icons.rs`: draw the same straight plate, curved plate and `+` inside the icon rect in both themes, with the accessible name "Polarized Capacitor"

**Checkpoint**: T005 and T006 pass; the item places a polarized capacitor that simulates like a plain one.

## Phase 4: User Story 2 - Reach It With the `C` Key (P1)

**Goal**: `C` attaches a plain capacitor, a second press the polarized one, a third the plain one.

**Independent Test**: quickstart step 2.

- [X] T010 [P] [US2] Tests in `tests/part_keys.rs`: extend the table at line 67 and the cycling test (`pressing_the_key_again_cycles_and_wraps`) so `C` once attaches `Capacitor`, twice `PolarizedCapacitor`, three times `Capacitor`; a click while polarized is attached places a `PolarizedCapacitor` and keeps it attached; `Esc` returns to Select; another tool active then `C` attaches a plain `Capacitor`; `Ctrl+C` attaches nothing; with a text field focused `C` attaches nothing; line 154 (`Capacitor` expected after a sequence) is rechecked against the new cycle
- [X] T011 [US2] Family in `src/ui/part_keys.rs`: `(Key::C, &[Capacitor, PolarizedCapacitor])`; the status line text and the Edit menu entry for `C` (grep `part_keys` and `FAMILIES` users in `src/ui/menu.rs` and `src/app/`) show both, like the `D` and `Q` entries

**Checkpoint**: T010 passes.

## Phase 5: User Story 3 - Save, Reopen and Import (P2)

**Goal**: the kind survives a save and reopen; plain files are untouched; old builds refuse the new file.

**Independent Test**: quickstart steps 4 and 5.

### Tests

- [X] T012 [P] [US3] Round-trip and import tests in `core/tests/polarized_capacitor.rs`: a schematic with one plain and one polarized capacitor (with rotation, mirror and `ic`) written with `to_text` and read back keeps both kinds and all values (SC-003); the text has `"k":"polcap"` on the polarized part only, the header says `"version":8`, and ngspice reads the netlist lines; a schematic with only plain capacitors still writes its previous version (the file test in `core/tests/file_roundtrip.rs` stays green, SC-004); a netlist with a `C` line and no hint imports as `Capacitor`; with the hint `polcap` it imports as `PolarizedCapacitor`; a `polcap` hint on a resistor line is dropped with the existing warning; a version 8 file read by the version limit of 7 is refused with `UnsupportedVersion` (test via a constant or by editing the header, as the version 7 test does in `core/tests/missing_parts_roundtrip.rs`)

### Implementation

- [X] T013 [US3] File format in `core/src/document/format.rs`: add `needs_format_8()` to `ComponentKind` (true only for `PolarizedCapacitor`, in `core/src/schematic/component/mod.rs` next to `needs_format_7`), `const VERSION_WITH_POLARIZED: u64 = 8`, `FORMAT_VERSION = 8`, check it first in `to_text` (before `magnetics`), write `("k", json!("polcap"))` for the new params next to line 145, and extend `kind_fits` with `Some('C') => &["polcap"]`; update the doc comment on `FORMAT_VERSION`
- [X] T014 [US3] Import in `core/src/netlist/elements/mod.rs`: in the `'C'` arm (line 249) produce `ComponentParams::PolarizedCapacitor` with the same `CapacitorParams` when the placement hint kind is `polcap`, otherwise `Capacitor` as today (research R4); check the hint is passed to this arm as it is for `J` in `elements/device.rs`, and thread it through if it is not

**Checkpoint**: T012 passes and `cargo test --all-features` is green, including every existing file and example test.

## Phase 6: User Story 4 - Documentation (P3)

**Goal**: the manual describes the part, the key and the version.

**Independent Test**: quickstart step 7; `tests/manual.rs` passes.

- [X] T015 [P] [US4] `docs/manual/components.md`: after the **Capacitor** row (line 43) add **Polarized Capacitor** (C): same fields; "drawn with a curved plate and a `+` at pin 1; it simulates exactly like the plain capacitor, as ngspice has no polarity; model ESR or leakage with resistors and inductors"
- [X] T016 [P] [US4] `docs/manual/shortcuts.md` line 56: `| `C` | capacitor, then polarized capacitor |`
- [X] T017 [P] [US4] `docs/manual/files.md` lines 36 to 40: add "a circuit with a polarized capacitor needs version 0.6.1 or later" to the version sentence
- [X] T018 [P] [US4] Edit the `C` row of `specs/024-missing-parts/contracts/keyboard-shortcuts.md` to "attach a capacitor; again: polarized capacitor" (FR-014)
- [X] T019 [US4] Regenerate `docs/manual/images/component-panel.png` through `tests/manual_screenshots.rs` (line 445) so it shows the new icon, and update its text alternative in the page that embeds it to name the polarized capacitor; run `tests/manual.rs` for broken links or missing alternatives

## Phase 7: Polish & Cross-Cutting

- [X] T020 [P] 60 fps (Principle X): extend the frame-time tests that exercise the panel and canvas (`tests/component_panel.rs`, `tests/zoom_performance.rs`, `tests/missing_parts_performance.rs`) so they include a screenful of polarized capacitors; 95th percentile at most 16.7 ms on an optimized build; no limit is relaxed
- [X] T021 [P] Identity review (Principle IX), outcome: icon and thumbnail show no capacitor, nothing to change: compare `assets/identity/icon.svg` and `thumbnail.svg` with the feature; the expected outcome is "no change, they show no capacitor"; record the outcome in the commit message
- [X] T022 [P] Run `cargo fmt --check` and `cargo clippy --all-targets --all-features -- -D warnings`; add `///` docs to the new public items (`needs_format_8`, the new kind and variant) per Principle III
- [X] T023 Run the quickstart (`specs/025-polarized-capacitor/quickstart.md`), steps 1 to 7 including a visual check of the eight orientations (SC-005); fix what fails
- [X] T024 Bump `version` to `0.6.1` in the workspace `Cargo.toml` and update `Cargo.lock` in the same commit (Principle VII)

## Dependencies & Execution Order

- Phase 1 → Phase 2 (T002 first; T003 and T004 parallel after it) → stories.
- US1 (T005–T009) before US2 and US3 only because the symbol and writer are shared; after Phase 2,
  US2 (T010–T011) touches only `part_keys.rs` and `tests/part_keys.rs`, so it can run beside US1.
- US3 (T012–T014) needs T002 and T007 (writer) and is independent of the drawing (T008–T009).
- US4 (T015–T019): T015–T018 any time after Phase 2; T019 after T009 (icon) is final.
- Polish after the stories; T024 last, in the commit that ends the feature.
- Within a story: tests first (they fail), then implementation.

## Parallel Examples

- After T002: T003 and T004 together (different files).
- US1 tests: T005 and T006 together; US2 T010 beside US1's T007–T009.
- US4: T015, T016, T017 and T018 together (four different files).

## Implementation Strategy

- **MVP**: Phases 1 to 3 (US1): the part can be placed from the panel, drawn correctly, and simulates.
- **Next**: US2 (key) and US3 (persistence) in either order; without US3 the kind is lost on
  reopen, so do not release between them.
- **Finish**: US4 and Polish, then the version bump.
