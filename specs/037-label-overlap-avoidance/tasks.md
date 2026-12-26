# Tasks: Labels That Do Not Overlap

**Input**: Design documents in `specs/037-label-overlap-avoidance/` (plan.md, spec.md, research.md, data-model.md, contracts/, quickstart.md)

**Tests**: required by constitution Principle V. Write each story's tests first and see them fail.

**Build limit**: run cargo with `-j 4`; uncapped test runs have had the editor killed for lack of memory.

**Words**: a *label* is the designator+value block of a component, a meter's name, or a node label's name. "Grid units" are `View` grid coordinates.

## Phase 1: Setup

- [X] T001 Set `version = "0.6.13"` in the workspace `Cargo.toml` and update `Cargo.lock` with `cargo build -j 4`

## Phase 2: Foundational (blocks both stories)

**Purpose**: all label text is laid out in one place and drawn and hit-tested from that layout, with no visible change yet.

- [X] T002 Create `crates/rigelspice-core/src/schematic/label_layout.rs` and add `pub mod label_layout;` in `crates/rigelspice-core/src/schematic/mod.rs`. Public, documented types per data-model.md: `Area { min: (f32,f32), max: (f32,f32) }` in grid units; `LabelOwner::{Component(ComponentId), Node(LabelId)}` (Copy, Eq, Ord, Hash); `LabelRequest { owner, candidates: Vec<Area>, fixed: bool, symbol: Area, order_key: (i32 y, i32 x, u8 kind, String text) }`; `Obstacles { wires: Vec<Segment>, dots: Vec<GridPoint>, symbols: Vec<Area>, boxes: Vec<Area> }`; `Placement { owner, area }`; all `PartialEq + Clone + Debug`. Add `pub fn place(&[LabelRequest], &Obstacles) -> Vec<Placement>` that for now returns each request's first candidate
- [X] T003 Create `src/ui/canvas/labels.rs` (add `pub mod labels;` in `src/ui/canvas/mod.rs`) with `LabelLayout` holding a text-size cache, the last solver input and the last placements. Measure each (text, font family) once with `painter/ctx` layout at a fixed 40 pt, convert to grid units as `size / 40 * COMPONENT_TEXT` (or `LABEL_TEXT`, monospace, for node names) plus 0.05 margin; clear the cache when `pixels_per_point` changes. `update(&mut self, ctx, &Schematic)` builds one `LabelRequest` per label (none for ground) with a single candidate equal to today's place: component block right of the symbol (`center.x + half.x + 0.4`, vertically centered) or above it (`center.y - half.y - 0.3`) as `text_above` decides in `src/ui/canvas/symbols/mod.rs`; meter name centered above `meter::extent` with gap 0.2 (from `src/ui/canvas/symbols/meter.rs::name`); node name with its lower left corner at `anchor + (0.3, -0.3)`. It calls `place` only when the input differs from the last one
- [X] T004 In `src/ui/canvas/symbols/mod.rs` and `src/ui/canvas/symbols/meter.rs` remove text placement from `draw_component` and delete `meter::name`; add drawing functions that take the placed `Area` (component block: `text::draw` with `Align2::LEFT_TOP` at `area.min`, lines left aligned; meter name likewise; `draw_label` takes the area for the text and its frame, keeps the anchor dot and the glow fill). Keep colors as now (selected, palette.text, label, glow). Keep `text_above` reachable from `labels.rs`
- [X] T005 In `src/ui/canvas/interaction.rs`: add a `labels: LabelLayout` field to `CanvasState`; call `update` at the start of `show` for hit testing and again before drawing (after edits of this frame); draw component/meter labels in the component pass and node labels in the label pass from the placements. Draw nothing for the placement ghost (its text is transparent today)
- [X] T006 Change `hit_test` and `item_at` in `src/ui/canvas/interaction.rs` to take the placements. Topmost first per contracts/interaction.md: node label dot (within 0.4 of the anchor) or node label text area → `Item::Label`; component/meter text area → `Item::Component` (distinct internal result, so that `probe_click` and `meter_click` stay `None`/no probe for component text, while click selects and double-click opens parameters); then symbol box, junction, wire, text block as now. Update the unit tests in the same file
- [X] T007 Run `cargo test -j 4 --all-features` and fix regressions; node label click and probe tests in `tests/probes.rs` must pass unchanged

**Checkpoint**: the drawing looks as before; labels are clickable where drawn.

## Phase 3: User Story 1 - Labels find a free place by themselves (P1) 🎯 MVP

**Goal**: no label covers a wire, junction dot, symbol, text block or other label while a free place exists.

**Independent Test**: the circuit of the reported image shows `AM1` clear of the wire and no other overlap.

### Tests

- [X] T008 [P] [US1] Unit tests in `crates/rigelspice-core/src/schematic/label_layout.rs` for contracts/label-placement.md: first free candidate wins; touching edges is free; wire, dot, symbol, box and other label each block; a label whose first candidate is free keeps it even when a displaced one wants that place; a non-first candidate nearer another symbol than its own is rejected; no free candidate → least area over labels, then over obstacles, then earliest; shuffled input lists give equal output; every request gets a placement
- [X] T009 [P] [US1] Create `tests/labels.rs` (use `tests/common`): the image circuit (upright ammeter with wires above and below, horizontal resistor on top, upright resistor at right, ground) has no label overlapping a wire, symbol or label (this is the regression test for the report); drawing a wire through `R2`'s label moves it and undo returns it; two close parts get readable labels nearer their own part; a node label on a corner stays on its anchor with an unchanged netlist; zoom, pan, selection and theme leave placements unchanged; a circuit with no overlap keeps today's places

### Implementation

- [X] T010 [US1] Implement `place` in `crates/rigelspice-core/src/schematic/label_layout.rs` exactly as contracts/label-placement.md (fixed first; then free defaults; then the rest sorted by `order_key`; fallback by least overlap). Wires are blocked areas inflated by 0.1, dots by 0.3; overlap must exceed 0.02 on both axes. Index obstacles in a uniform bucket grid (cell 8 units) so each candidate is tested only against neighbors. No `HashMap` iteration order may affect results
- [X] T011 [US1] In `src/ui/canvas/labels.rs` generate the candidate lists of contracts/label-placement.md (each list repeated 1 and 2 grid units farther out; component side gaps 0.4, above/below gaps 0.3, meter gap 0.2, node gap 0.3)
- [X] T012 [US1] In `src/ui/canvas/labels.rs` fill `Obstacles`: all wire segments; explicit and implicit junction dots (make `implicit_junctions` in `interaction.rs` `pub(crate)`); node label anchors as dots; every component's symbol box including ground (`symbol_half_extent`/`symbol_center`, expose what is needed), a meter as two boxes (body and `value_area`, so values appearing after a run move nothing); text blocks via `text_block_size`. Paintings are not obstacles
- [X] T013 [US1] In the node label drawing (`src/ui/canvas/symbols/mod.rs`) draw a thin line from the anchor dot to the frame when the gap exceeds 1 grid unit (research R5)
- [X] T014 [US1] Extend `tests/examples_layout.rs`: for every file under `examples/`, compute the label placements and fail on any label overlapping a wire, symbol, text block or label, unless none of its candidates was free (SC-002). Fix the solver or candidates for failures; do not edit examples to hide solver defects

**Checkpoint**: story 1 works and can ship alone.

## Phase 4: User Story 2 - The designer puts a label where they want it (P2)

**Goal**: drag a label; it stays, follows its owner, is saved; undo and redo work. There is no reset command.

**Independent Test**: drag a component's label, move and rotate the part, save, reopen, drag again, undo and redo.

### Tests

- [X] T015 [P] [US2] In `crates/rigelspice-core/tests/file_roundtrip.rs`: a component and a node label with offsets round-trip (`content_eq`) and write `"version":10` and `"lb":[x,y]`; a file without offsets has the same text and version as before; a malformed `lb` or one beyond ±2000 tenths gives a load warning and the item loads
- [X] T016 [P] [US2] In `tests/labels.rs`: dragging component text moves only the text (positions and netlist unchanged); moving keeps the offset and rotating turns it; dragging node label text keeps the anchor, dragging its dot moves the anchor; one undo returns the label (to automatic if it was), redo restores it; a drag ending where it began adds no undo step; copy and paste keep the offset; a later wire through a hand-placed label does not move it

### Implementation

- [X] T017 [US2] In `crates/rigelspice-core/src/schematic/mod.rs` add `LabelOffset { x: i32, y: i32 }` (center of the text block from the owner, tenths of a grid unit, each limited to ±2000), `Component::label_offset: Option<LabelOffset>` (stored before orientation so it turns with the part; always `None` for ground) and `NodeLabel::text_offset: Option<LabelOffset>` (from the anchor); include both in `content_eq`. Add `label_offset: None` / `text_offset: None` at every construction site (`schematic/edit.rs`, `netlist/layout.rs`, `document/format.rs`, `schematic/mod.rs` tests, `src/ui/canvas/interaction.rs` ghost)
- [X] T018 [US2] In `crates/rigelspice-core/src/schematic/edit.rs` add `set_label_offset(&mut Schematic, LabelOwner, LabelOffset) -> bool` that clamps to the limit, with unit tests
- [X] T019 [US2] In `crates/rigelspice-core/src/document/format.rs` write and read `"lb":[x,y]` on component and node label annotations per contracts/file-format.md; set `FORMAT_VERSION = 10`, written only when some item has an offset
- [X] T020 [US2] In `src/ui/canvas/labels.rs` make a request with an offset `fixed: true` with the one candidate centered at owner + offset (apply `Orientation::apply` semantics to component offsets, in f32)
- [X] T021 [US2] In `src/ui/canvas/interaction.rs` add `Drag::MoveText { owner, start_center, grab, before }`: a Select drag starting on label text (not a node dot, and after the terminal and painting handle checks) selects the owner and moves only the text, snapping to tenths of a grid unit and converting back to symbol-local coordinates for components; on release call `doc.commit_snapshot` only if the schematic changed. Dragging a node dot keeps the current `Drag::Move`. Make sure Undo and Redo (menu and shortcuts) restore offsets

**Checkpoint**: both stories work.

## Phase 5: Manual and Visual Identity

- [X] T022 Add a "Labels" section to `docs/manual/editing.md` (automatic placement, dragging text vs the node label dot, undo/redo, no reset command, older versions cannot open files with hand-placed labels), update `docs/manual/meters.md` where it says where the name is written, add scenes with text alternatives to `tests/manual_screenshots.rs`, run `RIGELSPICE_UPDATE_ASSETS=1 cargo test -j 4 --features render-tests --test manual_screenshots`, review the changed images, and set the version statement in `docs/manual/README.md`
- [X] T023 Confirm the plan's Principle IX review in `specs/037-label-overlap-avoidance/plan.md` still holds (no icon or thumbnail change in `assets/identity/`)

## Phase 6: Polish

- [X] T024 Create `tests/label_performance.rs` like `tests/meter_performance.rs` (ignored in debug with the reason): 200 components with wires and node labels; time frames while placing, dragging a part, dragging a label, panning and zooming; p95 ≤ 16.7 ms (`assert_60_fps` in `tests/common/mod.rs`)
- [X] T025 Run the gates: `cargo fmt --all --check`, `cargo clippy -j 4 --all-targets --all-features -- -D warnings`, `cargo test -j 4 --all-features`, `cargo test -j 4 --release --workspace --all-features -- --include-ignored`
- [X] T026 Walk through `specs/037-label-overlap-avoidance/quickstart.md` by hand or with `tests/labels.rs` and render tests, and report which steps were not checked by hand

## Dependencies

T001 → T002 → T003 → T004 → T005 → T006 → T007 → US1 (T008, T009 → T010 → T011 → T012 → T013 → T014) → US2 (T015, T016 → T017 → T018, T019 → T020 → T021) → T022–T026.

US2 builds on US1's layout and is done after it.

## Parallel opportunities

- US1: T008 and T009 (different files).
- US2: T015 and T016; after T017, T018 and T019.

## Strategy

MVP is Phases 1–3: it fixes the reported defect with no file format change. Validate it, then add dragging. Commits are made only when the maintainer asks.
