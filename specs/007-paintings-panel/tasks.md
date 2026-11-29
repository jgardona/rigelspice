---
description: "Task list for the paintings panel with transparency"
---

# Tasks: Paintings Panel with Transparency

**Input**: Design documents from `specs/007-paintings-panel/`

**Prerequisites**: [plan.md](plan.md), [spec.md](spec.md), [research.md](research.md),
[data-model.md](data-model.md), [contracts/](contracts/), [quickstart.md](quickstart.md)

**Tests**: included; constitution Principle V requires them. Write each story's tests first and
see them fail. Unit tests go in `#[cfg(test)]` modules in the file named by the task.

**Rules for every task**: English only; Rust only for code; document every public item; no
`unwrap`, `expect` or `panic!` in library code except documented internal invariants; no `unsafe`.
Qucs-S in `../qucs_s` is read-only reference: express its behavior as Rust designs and cite the
source file in comments or tests. Every commit increments the version in `Cargo.toml` (patch,
except the one of T008, which is `0.3.0`) and includes `Cargo.lock`. Commit only when the
maintainer asks. Each phase ends with `cargo fmt --all --check`,
`cargo clippy --all-targets --all-features -- -D warnings` and `cargo test --all-features`
passing.

**Units**: paintings are measured in drawing units, 10 per grid step
([research R2](research.md#r2-coordinates)).

## Phase 1: Setup

- [X] T001 In `Cargo.toml`: move `resvg` from `[dev-dependencies]` to `[dependencies]` as `resvg = { version = "0.50", default-features = false, features = ["text", "raster-images"] }` (comment: Apache-2.0 OR MIT; SVG pictures and the `tiny-skia` rasterizer); add `image = { version = "0.25", default-features = false, features = ["bmp", "gif", "jpeg", "png"] }` (comment: MIT OR Apache-2.0, already built); set the workspace version to `0.2.7`. In `crates/rigelspice-core/Cargo.toml` add `base64 = "0.23"`. Run `cargo build`, then check with `cargo metadata` that every crate new to `Cargo.lock` is MIT, Apache-2.0, BSD, Zlib or similarly permissive; record the new crates and licenses in the R12 table of `specs/007-paintings-panel/research.md`. `tests/identity.rs` must still pass

---

## Phase 2: Foundational (blocks all user stories)

**Purpose**: the model, its geometry, its place in the schematic and its file format.

- [X] T002 Create `crates/rigelspice-core/src/painting/mod.rs` and add `pub mod painting;` to `crates/rigelspice-core/src/lib.rs`, following [data-model.md](data-model.md). Types: `pub const UNITS_PER_GRID: i32 = 10`; `PaintingId(pub u64)`; `PaintPoint { x: i32, y: i32 }` ("within ±10 000 000") with `from_grid(GridPoint)`; `Area { min, max }` ("built from any two opposite corners; always normalized"); newtypes whose constructors return `Err(PaintingError)` outside the range: `Alpha` ("0–100; default 100"), `LineWidth` ("0–100; 0 is the thinnest; default 0"), `HeadSize` ("0–100; defaults: length 20, width 8"), `TextSize` ("1–50; default 12"), `Angle` ("0–359; default 0"), `ArcStart` ("0 to < 5760" sixteenths of a degree), `ArcSpan` ("signed, ±5760 at most, never 0"); `InkColor::{Theme, Rgb(u8, u8, u8)}`; `Ink { color, alpha }`; `LineStyle::{Solid, Dash, Dot, DashDot, DashDotDot}`; `Stroke { ink, width, style }` (default theme color, 100%, width 0, solid); `FillPattern::{None, Solid, Dense1..Dense7, Horizontal, Vertical, Cross, Backward, Forward, DiagonalCross}`; `Fill { enabled, ink, pattern }` (default: disabled, `Rgb(192, 192, 192)`, 100%, solid); `HeadStyle::{TwoLines, Filled}` (default two lines); `Picture { data: Arc<[u8]> }` ("1 byte to 10 MiB", constant `MAX_PICTURE_BYTES`); enum `Shape` with the variants and fields of the data-model "Painting" table (`Image` uses `crate::geometry::Orientation`); `Painting { id, shape }`; `PaintingError` with `thiserror`; `Shape::validate()` enforcing: line and arrow `a != b`; rectangle and ellipse `min != max`; arc and image width and height above 0; image width and height 1–10 000; text not empty. Unit tests: every bound, each validation rule, `Area` normalization, defaults
- [X] T003 Create `crates/rigelspice-core/src/painting/geometry.rs` with pure functions on `Shape` (data-model "Operations"): `translated(shape, delta: PaintPoint)`; `rotated(shape)` (clockwise: for a box `w × h`, new box `h × w` with top-left moved by `(+s, −s)`, `s = ((w − h) / 20) * 10`, integer division towards zero; line and arrow ends turn inside that box; arc start − 1440 modulo 5760; text only angle + 270 modulo 360; image area and `orientation.rotated()`); `mirrored(shape)` (line and arrow swap the x of the ends; rectangle and ellipse unchanged; arc `start' = (2880 − start − span)` modulo 5760; text unchanged; image `orientation.mirrored_on_screen()`); `enum Handle { Start, End, TopLeft, TopRight, BottomRight, BottomLeft }`; `handles(shape) -> Vec<(Handle, PaintPoint)>` (two ends for line and arrow, four corners for rectangle, ellipse, arc and image, none for text); `resized(original, handle, to) -> Option<Shape>` (always computed from the shape at the start of the drag; a corner keeps the opposite corner fixed and yields the area spanned by both; with `keep_aspect`, an image takes its width from the pointer and its height from the original ratio, clamped to 1–10 000; `None` when the result would fail `validate`); `arrow_wings(a, b, head_length, head_width) -> [(f32, f32); 2]` (θ = atan2(width, length), L = hypot(width, length), wing = tip − L·(cos, sin)(shaft angle ± θ), as in `paintings/arrow.cpp`); `arc_point(area, angle)` = `(cx + rx·cos θ, cy − ry·sin θ)`. Unit tests: two turns restore every shape exactly, including boxes with an odd difference of sides; grid-aligned shapes stay grid-aligned; four turns are identity; two mirrors are identity; arc mirror and rotate with positive and negative spans; resize past the opposite corner (depends on T002)
- [X] T004 Create `crates/rigelspice-core/src/painting/hit.rs`: `trait TextMetrics { fn text_size(&self, text: &str, size: TextSize) -> (f32, f32); }` (drawing units, unrotated); `bounds(shape, &dyn TextMetrics) -> (min, max)` (line and arrow include the wing tips; text is its measured box turned counterclockwise by its angle about the anchor, `(u, v) → (u·cos a + v·sin a, −u·sin a + v·cos a)`); `hit(shape, point: (f32, f32), &dyn TextMetrics) -> bool` with tolerance 4 units plus half the line width: line near the segment; arrow near the shaft or a wing; rectangle and ellipse near the outline, and also inside when filling is enabled and the pattern is not `None`; arc near the flattened arc within its signed span (at least 64 segments per full turn); text and image anywhere inside their rotated box; alpha never affects hits. `painting_at(paintings, point, metrics) -> Option<PaintingId>` returns the topmost (last) one. Unit tests with a fixed-advance fake `TextMetrics`, including a fully transparent shape, negative arc spans and overlapping paintings (depends on T003)
- [X] T005 In `crates/rigelspice-core/src/schematic/mod.rs` add `pub paintings: Vec<Painting>` to `Schematic` (document: drawn first to last, above circuit items, never electrical) and compare shapes in order, ignoring identifiers, in `content_eq`. In `crates/rigelspice-core/src/schematic/edit.rs` add `paintings: BTreeSet<PaintingId>` to `Selection` (include it in `is_empty` and `extend`), and `add_painting(s, shape) -> Result<PaintingId, PaintingError>` (validates, uses `allocate_id`, appends) and `set_painting(s, id, shape) -> Result<bool, PaintingError>`. In `src/ui/canvas/interaction.rs` give the `Selection` built by `select_in_rect` an empty `paintings` set so that it compiles. Unit tests for both functions and `content_eq` (depends on T002)
- [X] T006 Write failing tests in `crates/rigelspice-core/tests/file_roundtrip.rs` for [contracts/file-format.md](contracts/file-format.md): a schematic with every shape kind and every property at non-default values (all line styles and fill patterns, theme and RGB inks, alpha 0, 50 and 100, a picture longer than one 4096-character chunk) satisfies `load(save(s)) == s` including order and picture bytes; each default member is omitted; a file with paintings says `"version":3`; `saving_writes_version_2` still holds without paintings; change `newer_version_is_rejected_naming_it` to version 4; each row of the contract's error table yields a warning with its line number while the rest loads; version 1 files still load; element lines, models and text blocks are identical with and without paintings (depends on T005)
- [X] T007 Create `crates/rigelspice-core/src/document/painting_format.rs` (declared in `document/mod.rs`) that encodes paintings to `*@rigel` annotation lines and decodes them, exactly as [contracts/file-format.md](contracts/file-format.md): discriminating keys `p` and `pd`; `b64` chunks of at most 4096 characters; data numbers from 1 in drawing order; members at their defaults omitted; never the keys `format`, `c`, `w`, `j`, `l`, `text_begin`, `text_end`; typed errors, no panics, every value checked through the bounded constructors and `validate`; a reader does not decode the picture (depends on T006)
- [X] T008 In `crates/rigelspice-core/src/document/format.rs`: set `FORMAT_VERSION` to 3 (highest accepted), write `"version":3` only when `s.paintings` is not empty and 2 otherwise; write painting lines after the text sections and before `.end`; read `p` and `pd` annotations through `painting_format`, turning errors into `LoadWarning`s with line numbers and assigning new ids in file order; include painting extents in `content_bottom` (text: anchor plus its line count times the text height of `size × 4/3` units). Set the workspace version in `Cargo.toml` to `0.3.0`, the version line of `docs/manual/README.md` to `Describes RigelSpice 0.3.0`, and in `docs/manual/files.md` say that circuits with paintings need version 0.3 or later while others still open in 0.2. T006 passes (depends on T007)

**Checkpoint**: paintings can be stored, transformed, hit and saved; user stories can start.

---

## Phase 3: User Story 1 - Annotate a circuit with shapes (Priority: P1) 🎯 MVP

**Goal**: a **Paintings** group with Line, Arrow, Ellipse, filled Ellipse, Rectangle and filled
Rectangle; two-click placing with preview; selecting, deleting, saving, **Fit View**.

**Independent Test**: draw one of each of the six shapes on a circuit, save, reopen and simulate;
the shapes return unchanged and the results equal those of the circuit without them.

### Tests for User Story 1

- [X] T009 [P] [US1] Create `tests/paintings.rs` (uses `tests/common`): the **Paintings** heading follows **Controlled** with the six entries in the order Line, Arrow, Ellipse, filled Ellipse, Rectangle, filled Rectangle; each is a 40 × 40 button with its name as label and tooltip and a selected state; clicking again returns to **Select**; two clicks place each shape on grid points with the defaults (filled entries have filling enabled); a single click creates nothing; two clicks on one point create nothing; the tool stays active; `Esc`, `W` and another panel entry drop an unfinished shape with no undo step; `R` and `M` change nothing while a painting tool is active; each placement is one undo step; click selects (circuit item before painting, later painting before earlier); `Shift`+click and area selection (bounds entirely inside) mix with components; `Ctrl+A` includes paintings; `Del` deletes and undo restores; save and reopen keeps them; **Fit View** includes a painting far from the circuit
- [X] T010 [P] [US1] In `crates/rigelspice-core/tests/ngspice_e2e.rs` add tests (SC-004, FR-022, FR-024): `generate` yields the same netlist and ngspice the same results for a circuit with and without paintings laid over its terminals; a saved file containing a painting with picture data runs with `ngspice -b`; and in `crates/rigelspice-core/src/check.rs` tests, a schematic with only paintings gives the same warnings as an empty one

### Implementation for User Story 1

- [X] T011 [P] [US1] Create `crates/rigelspice-core/src/painting/draft.rs` ([data-model.md](data-model.md), "Placement draft"; [research R11](research.md#r11-interaction)): `enum PaintingTool { Line, Arrow, Ellipse, FilledEllipse, Rectangle, FilledRectangle }` with `name()` returning the panel names (`Line`, `Arrow`, `Ellipse`, `filled Ellipse`, `Rectangle`, `filled Rectangle`); `Draft::new(tool)`, `tool()`, `click(at: PaintPoint, pointer: (f32, f32)) -> Step` (`at` is snapped, `pointer` is exact in units) with `enum Step { Continue, Finished(Shape) }`, and `preview(at, pointer) -> Vec<Shape>`. A click that would make an invalid shape is ignored; after finishing, the draft is idle again. Unit tests for each tool and the Qucs-S defaults of FR-014
- [X] T012 [US1] In `crates/rigelspice-core/src/schematic/edit.rs` make `select_all` include paintings and `delete_items` remove selected paintings, with unit tests
- [X] T013 [P] [US1] Create `src/ui/painting/mod.rs` (declare `pub mod painting;` in `src/ui/mod.rs`) and `src/ui/painting/raster.rs` ([research R4, R5](research.md)): `pub struct Placement { scale /* pixels per unit */, origin /* pixel of unit (0, 0) */, pixels_per_point }`, `pub fn rasterize(shape, theme_rgb, placement, clip) -> Option<Raster { x, y, pixmap }>` using `resvg::tiny_skia`, covering only the intersection of the shape (with its line width) and `clip`. Draw Line, Arrow (two lines or filled head), Rectangle and Ellipse: stroke width `max(pixels_per_point, width × scale)`, square caps, bevel joins; fill layer first (solid color with its alpha), then the stroke layer, drawn opaque into a scratch pixmap and composited once with the line alpha. Return `None` for Arc, Text and Image for now. Unit tests on pixels (no graphics adapter): a half transparent filled arrow with a wide line has no pixel above the line alpha where shaft and head meet; a rectangle's corners have the same alpha as its edges; fill and line alphas are independent; alpha 0 leaves pixels empty; the theme color is used for `InkColor::Theme`; clipping limits the pixmap size
- [X] T014 [US1] Create `src/ui/painting/text.rs`, declared in `src/ui/painting/mod.rs`, with `FontMetrics` implementing `TextMetrics` by measuring plain lines with the application's proportional font at `size × 4/3` units; unit test that longer and larger text measures larger (depends on T013)
- [X] T015 [US1] In `src/ui/painting/mod.rs` add `PaintingCache` (implements `Default` and `Debug`) and `draw(painter, cache, view, canvas_rect, paintings, theme_color)`: paintings in order, each shape's texture reused while the shape, scale, pixels per point, theme color and its position relative to the visible part are unchanged, otherwise rasterized with `raster::rasterize` for the part inside the canvas; entries of removed paintings are dropped; panning a fully visible painting reuses its texture. Shapes that `rasterize` does not draw yet appear as a crossed box. Add `highlight(painter, view, canvas_rect, shape, color, metrics)` that strokes the shape's outline opaquely (a box for text and images) (depends on T013, T014)
- [X] T016 [US1] In `src/ui/component_bar.rs`: add `PanelItem::Paint(PaintingTool)` (name and tooltip from `PaintingTool::name`, no shortcut, active when `Tool::Paint` holds that tool, choosing it again returns to Select, no drag payload) and `PanelGroup::Paintings` titled `Paintings`, last in `ALL`, with the six tools in the order Line, Arrow, Ellipse, filled Ellipse, Rectangle, filled Rectangle. In `src/ui/icons.rs` draw an original icon for each (diagonal line, arrow, ellipse, gray-filled ellipse, rectangle, gray-filled rectangle). In `tests/component_panel.rs` update the item count to 29 components, 4 tools and 6 paintings, and limit `all_items_are_visible_without_scrolling_at_1280_by_720` to the groups before Paintings, with a second test that every painting entry is reachable by scrolling the panel at that size and visible without scrolling at 1280 × 820 (depends on T011)
- [X] T017 [US1] Create `src/ui/canvas/painting_tools.rs` and in `src/ui/canvas/interaction.rs` add `Tool::Paint(Draft)`: a primary click calls `Draft::click` with the grid-snapped point times 10 and the exact pointer; a finished shape is added with `edit::add_painting` through `doc.apply` and becomes the selection; draw `Draft::preview` with the canvas renderer; hints exactly as the "Placing" table of [contracts/ui.md](contracts/ui.md); `CanvasState::rotate` and `mirror` do nothing for this tool; leaving the tool drops the draft (depends on T012, T015, T016)
- [X] T018 [US1] In `src/ui/canvas/interaction.rs`: add `Item::Painting(PaintingId)` and a `painting_cache` field to `CanvasState`; click priority is circuit items (`hit_test`), then `painting_at`; handle it in `item_selection`, `is_selected`, `prune_selection`, `select_in_rect` (bounds entirely inside) and `content_bounds`; draw paintings after labels and before previews with `painting::draw` using `palette.text` as the theme color, then `highlight` for selected ones. Make T009 and T010 pass (depends on T017)
- [X] T019 [US1] Create `docs/manual/paintings.md` describing the **Paintings** group, the six shapes by their exact bold names, placing, selecting, deleting, saving, drawing order and that paintings never affect the simulation; link it from `docs/manual/README.md` under "Drawing the circuit" and link back. In `tests/manual.rs` rule 7 also accept `paintings.md`. In `tests/manual_screenshots.rs` add scene `paintings` (the six shapes annotating the example filter, requiring `Paintings`), run `RIGELSPICE_UPDATE_ASSETS=1 cargo test --features render-tests --test manual_screenshots`, use `images/paintings.png` in the page with a text alternative, and look at every changed picture (depends on T018)

**Checkpoint**: US1 works on its own and is a usable minimum release.

---

## Phase 4: User Story 2 - Change the appearance, including transparency (Priority: P1)

**Goal**: double-click dialogs for line, arrow, rectangle and ellipse with line and fill
settings, alpha for every color, all line styles and fill patterns.

**Independent Test**: put a filled rectangle over a resistor, set the fill to 50% alpha, and see
the resistor through it on screen and after reopening.

### Tests for User Story 2

- [X] T020 [P] [US2] In `tests/paintings.rs` add tests for [contracts/ui.md](contracts/ui.md), "Dialogs": double-click opens **Edit Line Properties**, **Edit Rectangle Properties**, **Edit Ellipse Properties** or **Edit Arrow Properties** with the listed controls and current values; fill color and style are disabled while **enable filling** is off; alpha sliders run 0%–100%; **Default color** clears when a color is chosen; numbers are limited to 0–100; **Cancel** and `Esc` change nothing; **OK** applies all changes as one undo step and unchanged values record none; shortcuts are ignored while the dialog is open; opening or creating a document closes it; a shape with transparent line and fill is still selected and editable; changed properties survive save and reopen
- [X] T021 [P] [US2] Create `tests/painting_render.rs` (`#![cfg(feature = "render-tests")]`, wgpu harness as in `tests/plot_render.rs`): on the rendered canvas, a rectangle filled at 50% alpha shows `src·a + background·(1 − a)` per channel within 2 (formula recorded in the test); a component below stays visible; in a 50% crossed-lines fill the crossings equal the single lines; the head joint of a translucent arrow equals its shaft; a default-color line contrasts with the background in the dark and light themes; the same pixels after save and reopen

### Implementation for User Story 2

- [X] T022 [P] [US2] Create `src/ui/painting/patterns.rs`: dash arrays in multiples of the stroke width (dash `4 2`, dot `1 2`, dash dot `4 2 1 2`, dash dot dot `4 2 1 2 1 2`) and the 13 original 8 × 8 point fill tiles of [research R5](research.md): ordered dither covering 60, 56, 40, 32, 24, 8 and 4 of 64 cells for dense 1–7, horizontal, vertical, cross, backward (`/`), forward (`\`) and diagonal cross, scaled by pixels per point. Compare backward and forward with `paintings/filldialog.cpp` and Qt's names, and record the result in research R5. Unit tests of each tile's coverage and direction
- [X] T023 [US2] In `src/ui/painting/raster.rs` apply dashes to the stroke layer (all subpaths, including arrow heads) and fill patterns in a single pass with a repeating pattern shader in the fill color and alpha, anchored to the shape; pattern `None` draws no fill. Add pixel tests: crossed and diagonal-crossed fills never exceed the fill alpha; dashed lines have gaps; patterns do not move relative to the shape when it is panned (depends on T022)
- [X] T024 [US2] Create `src/ui/painting/dialog.rs` using `crate::ui::modal` (short dialog frame): `PaintingDialog { target, shape }`, `PaintingDialog::open(schematic, id)`, `show(ctx, dialog, doc) -> PaintingOutcome { Open, Applied, Cancelled }`; a color control (egui color button without alpha, `Alpha` slider 0–100%, **Default color** check box for line colors; fill colors have no check box); a preview drawn with `raster::rasterize` over a checkerboard, updating live; the line, rectangle, ellipse and arrow layouts and labels of [contracts/ui.md](contracts/ui.md), with line styles named `solid line`, `dash line`, `dot line`, `dash dot line`, `dash dot dot line`, fill styles `no filling`, `solid`, `dense 1 (densest)`, `dense 2` … `dense 6`, `dense 7 (least dense)`, `horizontal line`, `vertical line`, `crossed lines`, `hatched backwards`, `hatched forwards`, `diagonal crossed`, and arrow heads `two lines`, `filled` (as `paintings/filldialog.cpp` and `arrowdialog.cpp`); **OK** writes through `doc.apply(set_painting)` (depends on T023)
- [X] T025 [US2] Wire the dialog: add `open_painting: Option<PaintingId>` to `CanvasOutput` set on a double-click that hits a painting (circuit items keep priority) in `src/ui/canvas/interaction.rs`; in `src/app.rs` add `pub painting_dialog: Option<PaintingDialog>`, include it in `modal_open`, show it after the parameter popup and clear it in `replace_document`. Make T020 and T021 pass (depends on T024)
- [X] T026 [US2] In `docs/manual/paintings.md` describe each dialog, line and fill styles, alpha, **Default color** and a highlighting example; add scenes `painting-fill-dialog`, `painting-arrow-dialog` and `painting-transparency` to `tests/manual_screenshots.rs`, regenerate, review and use them with text alternatives; mention double-click on a painting in `docs/manual/shortcuts.md` and `docs/manual/editing.md` (depends on T025)

**Checkpoint**: US1 and US2 deliver the requested transparency.

---

## Phase 5: User Story 3 - Move, resize and rearrange paintings (Priority: P2)

**Goal**: move, resize by handles, rotate, mirror, cut, copy and paste, alone or mixed with
circuit items.

**Independent Test**: select a mix of paintings and components; move, rotate, mirror, copy,
paste, delete and undo them.

### Tests for User Story 3

- [X] T027 [P] [US3] In `tests/paintings.rs` add: dragging a line or arrow end moves only that end; dragging a corner keeps the opposite corner; dragging past it gives the spanned area; a drag that would make an invalid shape keeps the last valid one; one undo step per drag; a handle of a selected painting wins over a component under it; handles are shown for transparent shapes; an outline shape is not selected by a click inside it while a filled one is; moving a mixed selection moves everything together with wires still attached to components; `R`, `Ctrl+R` and `M` act on paintings and mixed selections; cut, copy and paste keep properties and order, offset by 2 grid steps per paste; a painting dragged over terminals changes no connection

### Implementation for User Story 3

- [X] T028 [US3] In `crates/rigelspice-core/src/schematic/edit.rs`: `move_items` translates selected paintings by `delta × 10` units; `rotate_items` and `mirror_items` apply `geometry::rotated` and `mirrored`; add `paintings: Vec<Painting>` to `ClipboardContent` (with `is_empty`), copy in drawing order, and `paste` appends them on top with new ids, offset by `offset × 10`, and selects them. Unit tests for each
- [X] T029 [US3] In `src/ui/canvas/interaction.rs`: make `CanvasState::rotate` and `mirror` act when components or paintings are selected. In `src/ui/canvas/painting_tools.rs` add handle hit testing (6 points) before everything else in the Select tool, a `Drag::Resize { id, handle, original, before }` that applies `geometry::resized(original, handle, snapped pointer)` live and commits one undo step with `doc.commit_snapshot`; draw 8 point square handles in the selection color for every selected painting, after the highlights. Make T027 pass (depends on T028)
- [X] T030 [US3] In `docs/manual/paintings.md` describe moving, handles, rotating, mirroring and the clipboard; update the selecting table of `docs/manual/editing.md` and `docs/manual/shortcuts.md` where `R` and `M` now also apply to paintings (depends on T029)

**Checkpoint**: shapes behave like other items.

---

## Phase 6: User Story 4 - Add text and elliptic arcs (Priority: P2)

**Goal**: the **Text** and **Elliptic Arc** tools with their dialogs and Qucs-S text notation.

**Independent Test**: place a rotated text with a Greek letter and a subscript, and an arc; save
and reopen.

### Tests for User Story 4

- [X] T031 [P] [US4] In `tests/paintings.rs` add: the group reads Line, Arrow, **Text**, Ellipse, filled Ellipse, Rectangle, filled Rectangle, **Elliptic Arc** (update the counts in `tests/component_panel.rs`); one click with **Text** opens **Edit Text Properties**; **OK** with empty text shows `The text must not be empty!` and places nothing; **Cancel** places nothing; **OK** places one text at the clicked point as one undo step; size is limited to 1–50 and angle to 0–359; double-click edits it; a click inside a rotated text selects it; four clicks place an arc with previews after the first three; `Esc` after any step drops it; a bounds click with no width or height is ignored; the arc is selected near its drawn part only and edited with **Edit Arc Properties**; `R` turns both; save and reopen keeps them

### Implementation for User Story 4

- [X] T032 [P] [US4] Create `crates/rigelspice-core/src/painting/richtext.rs`: the special-character table of `qucs/mnemo.cpp` in its original order, in a file that keeps its notice (`Copyright (C) 2005 Michael Margraf`, GPL-2.0-or-later) and cites it; `expand(text)` replaces `\name` by the first table entry whose name prefixes the rest, leaving unknown backslashes; `parse(text) -> Vec<Line<Vec<Run { text, kind: Normal | Subscript | Superscript }>>>` as `misc::draw_richtext`: `_` or `^` takes `{…}` or one character, an unterminated brace takes the rest of the line, a final marker is dropped, newlines split lines. Unit tests including `\tau`, `\int`, `\infty`, `\in`, `R_{out}`, `x^2`
- [X] T033 [US4] In `crates/rigelspice-core/src/painting/draft.rs` add `Text` (name `Text`) and `Arc` (name `Elliptic Arc`) to `PaintingTool`; `Step::OpenDialog(PaintPoint)` for a one-click tool; the arc stages "idle → corner → area → start angle → finished": angles are the exact pointer's angle about the center, `atan2(−dy, dx)` in sixteenths of a degree, span = end − start, signed, a zero span is ignored (`paintings/ellipsearc.cpp`); the third preview shows the full ellipse and a mark at the start point. Add the `match` arms that `src/ui/` needs to keep compiling; T037 completes them. Unit tests
- [X] T034 [P] [US4] In `src/ui/painting/raster.rs` draw arcs (flattened with at least 64 segments per turn, line style and alpha applied) with pixel tests for positive and negative spans
- [X] T035 [US4] In `src/ui/painting/text.rs` lay out the parsed runs: height `size × 4/3` units; subscripts and superscripts at 80% size shifted down by 0.6 and up by 0.3 of the small size; each line starts below the previous one; rotate counterclockwise about the anchor with `TextShape` angle `−angle`; glyphs laid out at no more than 96 points and the shape scaled beyond that; ink color with alpha. `FontMetrics` returns the size of this layout. In `src/ui/painting/mod.rs` draw texts in order with the other paintings. Add a test that the application fonts of `theme::font_definitions` have a glyph for every table character; record any missing one in research R7 and add a fallback (depends on T032)
- [X] T036 [US4] In `src/ui/painting/dialog.rs` add **Edit Text Properties** (the note `Use LaTeX style for special characters, e.g. \tau` and `Use _{..} and ^{..} for sub- and super-positions.`, multi-line text field focused on opening, Text Color with alpha and **Default color**, Text Size 1–50, Rotation Angle 0–359, preview, empty-text error) and **Edit Arc Properties** (the line layout); support a target that is a new painting at a point, added with `add_painting` and selected on **OK** (depends on T035)
- [X] T037 [US4] Add `new_painting: Option<(PaintingTool, PaintPoint)>` to `CanvasOutput` and handle `Step::OpenDialog` in `src/ui/canvas/painting_tools.rs`; open the dialog in `src/app.rs`; add the **Elliptic Arc** and **Text** hints; extend `src/ui/component_bar.rs` to the order of T031 and `src/ui/icons.rs` with a letter A and an open elliptic arc. Make T031 pass (depends on T033, T034, T036)
- [X] T038 [US4] In `docs/manual/paintings.md` describe **Text** with the notation, a table of the special names, how it differs from the **Text Block**, and **Elliptic Arc** with its four clicks; add scenes `painting-text-dialog` and `painting-text-arc` to `tests/manual_screenshots.rs`, regenerate, review and use them (depends on T037)

**Checkpoint**: eight of the nine paintings work.

---

## Phase 7: User Story 5 - Place images (Priority: P3)

**Goal**: the **Image** tool: BMP, GIF, JPEG, PNG and SVG pictures embedded in the circuit, with
size, aspect and opacity.

**Independent Test**: insert a picture, save, move the original file away and reopen the circuit.

### Tests for User Story 5

- [X] T039 [US5] Add `pick_image(&mut self) -> Option<PathBuf>` to the `FileDialogs` trait in `src/platform/file_dialogs.rs` (`RfdDialogs`: filter `Images (*.bmp *.gif *.jpg *.jpeg *.png *.svg)`) and an `image` queue to `FakeDialogs` in `tests/common/mod.rs`
- [X] T040 [US5] In `tests/paintings.rs` add (pictures are written to a temporary folder by the test): the group has all nine entries in the order of FR-001 (update `tests/component_panel.rs` to 29 components, 4 tools, 9 paintings); one click with **Image** opens **Image Properties**; **Browse…** loads each of the five formats and sets width and height to the original size; **OK** without a picture shows `Choose a picture first.`; a text file named `.png` shows `This is not a picture RigelSpice can read.`; a file over 10 MiB shows `The picture is larger than 10 MB.`; a missing file shows `Cannot read the file: …`; each leaves the circuit unchanged; **Keep aspect ratio** locks height to width; **Reset to original dimensions** restores it; opacity 0–100; corner drag keeps the ratio when set; rotate and mirror; after deleting the source file a reopened circuit still shows the picture; undecodable stored bytes show a crossed box (depends on T039)
- [X] T041 [P] [US5] In `tests/painting_render.rs` add: a picture at 50% opacity blends uniformly as `src·a + background·(1 − a)`; its own transparent pixels stay transparent; a rotated and mirrored picture shows its corners in the expected places

### Implementation for User Story 5

- [X] T042 [US5] Create `src/ui/painting/picture.rs` ([research R8](research.md)): `load(path) -> Result<(Picture, natural size), PictureError>` refusing files over `MAX_PICTURE_BYTES` from their metadata before reading, with `thiserror` messages exactly as T040; `decode` raster formats with `image::ImageReader` and limits of 16384 pixels a side and 256 MiB (first GIF frame); recognize SVG by content and render it with `usvg`/`resvg` using options whose external string resolver returns `None`, no resources directory and a font database holding only the bundled `assets/fonts/noto-sans/NotoSans-Regular.ttf`; natural size is the pixel or SVG size, one per unit, scaled proportionally to at most 10 000; textures at most 4096 pixels a side, SVG at the next power of two of its screen size. Unit tests, including an SVG that references a local file (nothing from it is drawn), an oversized-dimension header and truncated data
- [X] T043 [US5] In `src/ui/painting/mod.rs` draw images as textured quads in drawing order: texture cached per painting and picture data, corners mapped by `orientation`, tinted with the opacity as `Color32::from_white_alpha`; a crossed box when decoding fails (decode failure is cached) (depends on T042)
- [X] T044 [US5] In `src/ui/painting/dialog.rs` add **Image Properties** as [contracts/ui.md](contracts/ui.md): Image file with **Browse…** (uses `FileDialogs::pick_image`; pass it into `show`), status line (`No image loaded` or `Image embedded in schematic`), Width and Height 1–10 000, Opacity, **Keep aspect ratio** (default on; height follows width and is disabled), **Reset to original dimensions** (turned when the orientation swaps sides), preview with opacity, errors shown in the dialog which stays open. (depends on T043)
- [X] T045 [US5] In `crates/rigelspice-core/src/painting/draft.rs` add the one-click `Image` tool (name `Image`, `Step::OpenDialog`). Add **Image** last in the **Paintings** group (`src/ui/component_bar.rs`), its original icon (sun and two hills) in `src/ui/icons.rs`, its hint and dialog opening in `src/ui/canvas/painting_tools.rs` and `src/app.rs`. Make T040 and T041 pass (depends on T044)
- [X] T046 [US5] In `docs/manual/paintings.md` describe **Image** (formats, embedding, size, ratio, opacity) and in `docs/manual/troubleshooting.md` the refused-picture messages and that SVG files cannot load other files; add scene `painting-image-dialog` to `tests/manual_screenshots.rs` using a picture generated by the scene, with no machine path visible; regenerate, review and use it (depends on T045)

**Checkpoint**: all nine paintings work.

---

## Phase 8: Manual and Visual Identity (required for every feature)

- [X] T047 Read `docs/manual/` against the finished application: correct every statement and picture made wrong by this feature (`README.md` contents and version, `interface.md`, `editing.md`, `components.md`, `files.md`, `shortcuts.md`), extend the scene `paintings` in `tests/manual_screenshots.rs` to show all nine paintings, regenerate all pictures with `RIGELSPICE_UPDATE_ASSETS=1 cargo test --features render-tests --test manual_screenshots`, review each changed one in `git diff`, and set the version line to the version of `Cargo.toml`
- [X] T048 [P] Review `assets/identity/` icon and thumbnail against the feature (expected: no change, [research R13](research.md)) and record the outcome in `specs/007-paintings-panel/plan.md`; if `assets/identity/thumbnail.png` changed, tell the maintainer to publish it in the GitHub repository settings

---

## Phase 9: Polish & Cross-Cutting Concerns

- [X] T049 [P] Create `tests/painting_performance.rs` (every test ignored in debug builds, as `crates/rigelspice-core/tests/performance.rs`): rasterizing 200 mixed shape paintings on a 1280 × 820 canvas after a zoom step takes under 16 ms (SC-005). If it fails, scale the previous textures while the zoom changes and rasterize once it settles, in `src/ui/painting/mod.rs`, and test that instead; record the result in research R4
- [X] T050 [P] In `README.md` add paintings to **Features** and this feature's directory to the specification list
- [X] T051 Review the feature's code: no duplicated geometry between `crates/rigelspice-core/src/painting/` and `src/ui/painting/`, private items where no other module needs them, no unexplained `allow`
- [X] T052 Run every command of `specs/007-paintings-panel/quickstart.md`, including both release performance tests; all pass and `git status` shows no file changed by the tests
- [ ] T053 Run the manual scenarios 1–7 of `specs/007-paintings-panel/quickstart.md` with `cargo run --release`; report to the maintainer which passed and which need a person (theme switch, comparison with Qucs-S, feel of zooming)

---

## Dependencies & Execution Order

### Phases

- **Setup (T001)** → **Foundational (T002–T008)** → user stories → **Manual and identity** →
  **Polish**.

### User stories

| Story | Needs | Why |
|-------|-------|-----|
| US1 (P1) | Foundational | creates the panel group, renderer and canvas integration |
| US2 (P1) | US1 | edits and restyles what US1 draws |
| US3 (P2) | US1 | acts on placed and selected paintings; independent of US2 |
| US4 (P2) | US2 | reuses the dialog frame and color control |
| US5 (P3) | US2; US3 for corner dragging | reuses the dialog; resizes with handles |

US3 can be done before or after US2. US4 and US5 are independent of each other.

### Within a story

Tests first and failing, then core, then drawing and dialogs, then wiring, then the manual. Tasks
that touch the same file run one after another, most often `src/ui/canvas/interaction.rs`,
`src/ui/painting/mod.rs`, `src/ui/painting/dialog.rs` and `tests/paintings.rs`.

---

## Parallel Examples

| Story | Can run together |
|-------|------------------|
| US1 | T009, T010, T011, T013 |
| US2 | T020, T021, T022 |
| US3 | T027 beside T028 |
| US4 | T031, T032, T034 |
| US5 | T041 beside T039–T040 |
| End | T048, T049, T050 |

---

## Implementation Strategy

### MVP

1. T001–T008, then US1 (T009–T019).
2. Stop and validate: six shapes are placed, selected, deleted, saved and leave results unchanged.

Because the request is about bringing the panel **with transparency**, the first release worth
showing is US1 plus US2.

### Incremental delivery

US1 → US2 → US3 → US4 → US5, each ending with its manual text and passing gates, then Phases 8
and 9. The feature is accepted, and may be merged into `master`, only after Phase 8.
