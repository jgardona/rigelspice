---
description: "Task list for the Symbol Editor"
---

# Tasks: Symbol Editor

**Input**: Design documents in `specs/034-symbol-editor/` (spec, plan, research, data-model,
contracts, quickstart)

**Tests**: included; constitution Principle V requires them with every behavior change. Write each
story's tests first and see them fail.

**Order**: phases follow the delivery order of plan.md (US3 conversion, US2 From file, US1
editor), not the priority numbers. It tests the file format on the 1228 real symbols early and
gives the editor content to open.

## Rules for every task

- Run cargo only memory-capped with two jobs; long runs in the background, without editing sources
  meanwhile:
  `systemd-run --user --scope --quiet -p MemoryMax=4G -p MemorySwapMax=512M -p OOMPolicy=continue env CARGO_BUILD_JOBS=2 RUST_TEST_THREADS=4 nice -n 10 cargo …`
- Coordinates are `i32` symbol units: 100 per grid step, x right, y down.
- Public items have `///` comments; library code does not `unwrap`, `expect` or `panic!` on caller
  input.
- Test fixtures are written for this project; and no test may need a folder outside the repository.
- Every commit increments the version in `Cargo.toml` (from `0.6.9`) with `Cargo.lock`.

---

## Phase 1: Setup

- [X] T001 Set version `0.6.10` in `Cargo.toml`, update `Cargo.lock`
- [X] T002 Add `pub mod symbol;` to `crates/rigelspice-core/src/lib.rs` with an empty, documented
  `crates/rigelspice-core/src/symbol/mod.rs`

---

## Phase 2: Foundational (blocks all stories)

- [X] T003 In `crates/rigelspice-core/src/symbol/mod.rs` add `Symbol`, `Pin`, `Item`, `Align`
  and `SymbolError` with unit tests, per data-model.md. Limits, verbatim: name "1–100 characters,
  one line"; description "0–500 characters"; items "at most 5000"; pins "at most 64; the order is
  the pin order"; "Every coordinate is within ±100 000"; pin name "0–64 characters; duplicates
  and empty allowed"; pin position "multiples of 100; no two pins at one point"; line "a ≠ b";
  rect, ellipse, coil, zigzag "non-zero width and height"; arc "span ≠ 0", angles in sixteenths of
  a degree counter-clockwise; triangle "not on one line"; text "1–200 characters; size 25–400
  percent of the pin name size". `Align` is center, left, right, top, bottom. A pin has `name`,
  `at`, `label` (relative to `at`), `align`, `show`. Types derive `Clone, Debug, PartialEq, Eq`
- [X] T004 [P] In `crates/rigelspice-core/src/symbol/geometry.rs` turn each item into drawing
  primitives in grid units (polyline, filled convex polygon, text with anchor and alignment): arcs
  and ellipses flattened, reusing `painting::geometry::flatten_arc` or `arc_point`; coil and
  zigzag along the longer side of their box between the midpoints of the short sides, coil bumps
  on the side of research.md R1; and give the symbol's bounds including pins. Unit tests with
  exact points, including an arc from (0,200) to (0,-200) about the origin bulging to +x
- [X] T005 [P] In `crates/rigelspice-core/src/symbol/format.rs` read and write `.rsym` text per
  contracts/symbol-file.md: field order as shown, two-space indentation, final newline,
  `deny_unknown_fields`, errors for unknown item key, out-of-limit value, over 1 MiB, other
  `format`, greater `version`; all values pass through the validating constructors of T003
- [X] T006 Add `crates/rigelspice-core/tests/symbol_format.rs`: the contract's example reads;
  write → read → write gives identical bytes (SC-005); one test per error of T005
- [X] T007 [P] Add `pick_symbol(&mut self) -> Option<PathBuf>` and
  `pick_symbol_save(&mut self, suggested: &str) -> Option<PathBuf>` to `FileDialogs` in
  `src/platform/file_dialogs.rs`, filter `RigelSpice symbol` = `rsym` only; update every test fake
  in `tests/`
- [X] T008 Add `src/ui/canvas/symbols/custom.rs`: draw a `Symbol` with the `Pen` of
  `src/ui/canvas/symbols/mod.rs` from the primitives of T004, with pin leads' connection points
  and pin names (`show`, `label`, `align`), in the given stroke color, under any `Orientation`;
  texts stay upright. Extend `Pen` in `src/ui/canvas/symbols/mod.rs` if it lacks sized or aligned
  text

**Checkpoint**: core tests pass; a symbol can be read, written and drawn.

---

## Phase 3: User Story 3 - Collected symbols converted (P3)

**Goal**: every symbol of the collection as a `.rsym` file in a folder outside the repository.

**Independent test**: the conversion report accounts for 1228 files with at least 98% converted;
`LM317-1.rsym` has pins `IN`, `ADJ`, `OUT` in that order.

- [X] T009 [US3] Write the one-time converter and its tests outside the project
- [X] T010 [US3] Read the source files
- [X] T011 [US3] Map their shapes, texts and pins to `Symbol`, dropping placeholder texts
- [X] T012 [US3] Walk the source folders, never overwrite, and write `conversion-report.txt`
- [X] T013 [US3] Convert the collection; check SC-003 and SC-004 and report to the maintainer

**Checkpoint**: converted files exist. The visual check of quickstart.md step 2 needs T019.

---

## Phase 4: User Story 2 - Use a symbol file for a part (P2)

**Goal**: **From file…** in the gallery draws a library device with a `.rsym` symbol.

**Independent test**: apply a three-pin `.rsym` to `LM317-1`, simulate: same results as with the
box; move the file away and reopen: same drawing.

- [X] T014 [P] [US2] Add `crates/rigelspice-core/tests/symbol_circuit.rs`: assignment by name and
  by position; pin-count mismatch rejected; terminals at `pin.at / 100`; save/load round trip;
  version 9 only with a file symbol; missing or invalid embedded symbol gives a warning and the
  box; netlist lines identical for box and file symbol (SC-006); another part pin count returns
  the box
- [X] T015 [P] [US2] Add `tests/symbol_from_file.rs` (`egui_kittest`): **From file…** beside
  **Close**; preassigned table; mismatch message `<name> has <n> pins and the part has <m>.`;
  unchanged OK keeps the symbol; at most 5 actions from the open gallery (SC-002)
- [X] T016 [US2] In `crates/rigelspice-core/src/schematic/component/file.rs` replace
  `symbol: Option<&'static str>` of `LibraryDevice` by `SymbolChoice { Box, Gallery(&'static
  GallerySymbol), File(Arc<Symbol>) }`; add `set_file_symbol(symbol, assignment)` with the same
  permutation check as `set_symbol`, and the default assignment, verbatim: "if the symbol pin
  names, ignoring case, are distinct and are exactly the part's pin names, match by name;
  otherwise by position". Terminal offsets `pin.at / 100`. Update callers
- [X] T017 [US2] Add `crates/rigelspice-core/src/document/symbol_format.rs` and use it in
  `crates/rigelspice-core/src/document/format.rs` per contracts/circuit-file.md: `symdef` line
  once per distinct symbol before the placements, `symfile` and `assign` on the placement,
  `FORMAT_VERSION` 9 written only for such files
- [X] T018 [US2] In `src/ui/canvas/symbols/boxed.rs` draw and bound a file symbol with
  `custom.rs`; hit testing, selection, fit view and labels use those bounds
- [X] T019 [US2] In `src/ui/symbol_gallery.rs` add **From file…** beside **Close** and a
  `Choice::FromFile`; in `src/ui/file_component_dialog.rs` pick the file with `pick_symbol`, load
  it with T005 (read at most 1 MiB), check the pin count, show the symbol's name under **Symbol**
  and the pin assignment table, keep the gallery open with the message on any error

**Checkpoint**: converted symbols can be used in circuits. Do quickstart.md steps 2 and 3, and
correct T004 or T011 where an assumption of research.md R1 is wrong (rerun T013 into an empty
folder, after confirming with the maintainer that no converted file was edited).

---

## Phase 5: User Story 1 - Symbol Editor view (P1)

**Goal**: draw, change, open and save symbols beside the schematic.

**Independent test**: draw a three-pin box, save, restart, open: identical; the schematic's
content, zoom, selection and undo history survive switching tabs.

- [X] T020 [P] [US1] Add unit tests and `crates/rigelspice-core/src/symbol/edit.rs`: add, delete,
  move, rotate, mirror, resize by handles, copy and paste items and pins, change pin order, hit
  test and area selection; save check naming pins at one point or off the grid
- [X] T021 [P] [US1] Make `History` in `crates/rigelspice-core/src/history.rs` generic,
  `History<T = Schematic>`, keeping `HISTORY_CAP` 200; add a test with `Symbol`
- [X] T022 [P] [US1] Add `tests/symbol_editor.rs` (`egui_kittest`): the acceptance scenarios of
  User Story 1 and contracts/user-interface.md (tabs, `Ctrl+1`/`Ctrl+2`, routing of menu entries,
  `W` and `L` doing nothing, unsaved prompts on New, Open and Exit, both themes, accessible names,
  dialogs confirmed with `Enter` and cancelled with `Esc`, an unreadable file keeping the open
  symbol)
- [X] T023 [US1] Add `src/app/symbols.rs`: editor document (symbol, path, saved content, history,
  selection, view) with new, open, save, save as and dirty state
- [X] T024 [US1] Add `src/ui/view_tabs.rs` (**Schematics** | **Symbol Editor**, styled as
  `tab_strip` of `src/ui/bottom_panel.rs`) and in `src/app.rs` the active view (start on
  Schematics), the tabs above the central canvas, window title per shown document, routing of
  `Command`s and shortcuts in `src/ui/menu.rs` by view, and the quit guard for both documents;
  plot pane, bottom panel and a running simulation are unaffected
- [X] T025 [US1] Add `src/ui/symbol_editor/canvas.rs` and `src/ui/symbol_editor/mod.rs`: grid as
  the schematic's (reuse `View` of `src/ui/canvas/mod.rs`), origin mark, pin connection dots,
  snap 100 for pins and 10 for others, selection, area selection, drag, handles, arrow keys,
  wheel zoom, pan, fit view, drawing through `custom.rs`
- [X] T026 [US1] Add `src/ui/symbol_editor/tools.rs`: the **Symbol tools** panel replacing the
  component panel, with the 13 tools and **Symbol properties…** of contracts/user-interface.md,
  icons in `src/ui/icons.rs`, hints `<tool> — <what to click>, Esc to stop`, and the click
  sequences listed there
- [X] T027 [US1] Add `src/ui/symbol_editor/dialogs.rs`: **Pin**, **Text**, **Symbol Properties**
  and the save-problem message, using `src/ui/modal.rs`

**Checkpoint**: all three stories work; quickstart.md step 4.

---

## Phase 6: Performance

- [X] T028 Add `tests/symbol_editor_performance.rs`, ignored in debug builds with the reason in a
  comment: 500 items and 64 pins; drawing, dragging, zooming, switching tabs, choosing a symbol
  from a file, and a schematic with that symbol applied; 95th percentile at most 16.7 ms with
  `assert_60_fps` of `tests/common`; fix what fails

---

## Phase 7: Manual and Visual Identity (required)

- [X] T029 Write `docs/manual/symbol-editor.md` (illustrated, with text alternatives); update
  `docs/manual/README.md` (contents and version statement), `interface.md` (tabs),
  `file-components.md` (**From file…**), `shortcuts.md`, `files.md` (`.rsym` and circuit format);
  add scenes to `tests/manual_screenshots.rs`, retake all window screenshots and look at each
- [X] T030 Review `assets/identity/` icon and thumbnail against the feature, change them only if
  now inaccurate, and record the outcome in `specs/034-symbol-editor/plan.md`; if
  `assets/identity/thumbnail.png` changed, tell the maintainer to publish it on GitHub

---

## Phase 8: Polish

- [X] T031 Run the four gates of quickstart.md step 1 and all its remaining steps; report every
  failure with its output
- [X] T032 Check the spec's edge cases and SC-001 to SC-007 one by one against tests; add the
  missing tests

---

## Dependencies

Phase 1 → Phase 2 → US3 (T009–T013) → US2 (T014–T019) → US1 (T020–T027) → 28 → 29, 30 → 31, 32.

- US2 and US1 do not need US3's output to pass their tests; they use their own fixtures.
- US1 does not depend on US2.
- Within a story: tests, then core, then interface.

## Parallel opportunities

- Phase 2: T004, T005, T007 after T003.
- US2: T014 and T015.
- US1: T020, T021 and T022.

## Implementation strategy

First increment: Phases 1–4. The converted symbols work in circuits, without an editor.
Second: Phase 5. Then performance, manual and gates; the feature is accepted only after those.
