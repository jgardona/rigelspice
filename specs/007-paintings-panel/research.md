# Research: Paintings Panel with Transparency

Findings come from the RigelSpice sources, the locked dependencies, and Qucs-S in `../qucs_s`.

## R1. Where paintings live in the model

- **Decision**: a new core module `painting` holds a closed `Shape` enum (line, arrow, rectangle,
  ellipse, arc, text, image). `Schematic` gains `paintings: Vec<Painting>`; the vector order is the
  drawing order. `Selection`, `ClipboardContent` and `content_eq` gain paintings.
- **Rationale**: the set is closed, so an enum with exhaustive matching makes the compiler find
  every place that must handle a new shape (constitution III, IV). Connectivity, checks and the
  netlist writer never read the new field, which gives FR-024 by construction.
- **Alternatives**: one trait object per painting, as the Qucs-S `Painting` class hierarchy
  (`paintings/painting.h`): rejected as a transliteration that complicates cloning, equality and
  undo snapshots. A separate layer outside `Schematic`: rejected because undo, copy and paste
  would need a second path.

## R2. Coordinates

- **Decision**: paintings use `PaintPoint`, integers in **drawing units**, 10 per grid step.
  Placing, moving and resizing snap to whole grid steps. Line widths, arrow head sizes, text sizes
  and picture sizes are in drawing units.
- **Rationale**: Qucs-S defaults (head 20 × 8, widths 0–100, one picture pixel per unit, grid of
  10 units) carry over unchanged and scale with zoom. A newtype keeps the two coordinate systems
  from being mixed.
- **Alternatives**: whole grid steps (a picture's own size could not be kept); floating point
  (loses exact equality, which undo and round-trip tests rely on).

## R3. Rotation and mirroring

- **Decision**: the existing commands apply to each selected painting about its own box, as they
  do to components. For a box of size `w × h`, a clockwise quarter turn gives `h × w` with the
  top-left moved by `(+s, −s)`, where `s = ((w − h) / 20) * 10` (integer division towards zero).
  Mirror is the horizontal screen mirror. Text changes only its angle on rotation (it turns about
  its anchor) and ignores mirror, as in Qucs-S. Images store an `Orientation`, so the picture
  turns and mirrors with its box.
- **Rationale**: the formula keeps grid-aligned shapes on the grid, and two turns restore the
  original exactly, so repeated rotation never drifts.
- **Deviations from Qucs-S**: rotation is clockwise (spec assumption). Qucs-S swaps only the box
  of an image and leaves the picture upright (`paintings/imagepainting.cpp`), which distorts it.

## R4. Drawing shapes and keeping transparency uniform

- **Decision**: line, arrow, rectangle, ellipse and arc are rasterized on the CPU with
  `tiny-skia` (re-exported by `resvg`) into one texture per painting, composited by egui in
  drawing order. Each painting is drawn as two layers: the fill, then the stroke. The stroke layer
  (shaft, head, dashes) is drawn opaque into a scratch surface and composited once with the line
  alpha.
- **Rationale**: FR-017 requires no darker spots where parts of a line meet. The rasterizer paints
  each pixel of a single path wider than a pixel once; other lines (arrows and hairlines) are
  composited as a whole layer. Both include antialiasing, dashes and joins. The pixels are plain
  data, so the guarantee is unit-testable without a graphics adapter.
- **Alternatives**: egui vector shapes draw each segment on its own, so a translucent arrow head
  and shaft overlap, and crossed hatching doubles at crossings; egui also fills only convex paths.
  Tessellating unions with `lyon` solves overlap but loses egui's antialiasing and adds a
  dependency. `vello_cpu` is already built but is a young API used only internally by egui.
- **Caching**: a texture is reused while the painting, zoom, scale factor, theme color and its
  visible part are unchanged. Only the part inside the canvas is rasterized, so no texture exceeds
  the canvas size. Panning a fully visible painting reuses its texture.
- **Measured** (2026-11-29, 16 threads, optimized build): a zoom step with 200 shapes on a
  1280 × 820 canvas took 27 ms at first, 16.5 ms after compositing line layers by hand and only
  where parts can overlap (arrows and hairlines), and about 3.5 ms once stale shapes are
  rasterized on up to 8 threads. On a single core it takes about 19 ms. Scaling old textures
  during a zoom, the planned fallback, was not needed.

## R5. Line styles and fill styles

- **Decision**: stroke width in pixels is `max(1, width × zoom / 10)` points, with square caps and
  bevel joins (the Qt pen defaults); rectangles have square corners, so that a translucent corner
  is as opaque as the edges. Dash arrays, in multiples of the stroke width: dash `4 2`,
  dot `1 2`, dash dot `4 2 1 2`, dash dot dot `4 2 1 2 1 2`.
- **Decision**: the 13 patterned fills are 8 × 8 tiles repeated at a fixed screen size and
  anchored to the painting. Dense 1–7 cover 60, 56, 40, 32, 24, 8 and 4 of the 64 pixels with an
  ordered dither. Horizontal, vertical, crossed, backward (`/`), forward (`\`) and diagonal
  crossed tiles complete the list of `paintings/filldialog.cpp`.
- **Rationale**: a pattern is filled in one pass, so it is uniform by construction and stays
  legible at any zoom. The tiles are original drawings.
- **Confirmed** (2026-11-29): a probe compiled against Qt 6.11 shows that `Qt::BDiagPattern`
  (hatched backwards) rises to the right (`/`) and `Qt::FDiagPattern` (hatched forwards) falls
  (`\`).

## R6. Transparency model and color

- **Decision**: `Ink { color: InkColor, alpha: Alpha }`, where `InkColor` is `Theme` or `Rgb`, and
  `Alpha` is a whole percentage from 0 to 100. Line and text default to `Theme`, fill to light
  gray (192, 192, 192), all at 100%. Images have an `Alpha` opacity.
- **Rationale**: `Theme` satisfies FR-014 in both themes while alpha stays adjustable. Percent
  values are what the user sees and round-trip exactly.
- **Dialog**: egui's color button without alpha, a `0–100 %` slider, a **Default color** check box
  for line and text, and a preview drawn by the canvas renderer.

## R7. Text

- **Decision**: the core parses the Qucs-S notation into lines of runs (normal, subscript,
  superscript); the UI lays out each run with egui fonts and rotates it about the anchor. Subscript
  and superscript use 80% size, shifted by +0.6 and −0.3 of the small size (`misc.cpp`,
  `draw_richtext`). A size of `n` is `n × 4/3` drawing units; the default is 12 (`main.cpp`).
  The text is stored as typed, with `\tau` unexpanded.
- **Large zoom**: glyphs are laid out at no more than 96 points and the shape is scaled, which
  bounds the font atlas.
- **Special characters**: the name table is taken from `qucs/mnemo.cpp` (GPL-2.0-or-later,
  © 2005 Michael Margraf), kept in the same order because the first prefix match wins. The new
  file carries that notice and cites the source.
- **Confirmed** (2026-11-29): the application fonts have a glyph for every table entry
  (`ui::painting::text` test).
- **Alternative**: store expanded characters as Qucs-S does: rejected, since it needs the reverse
  mapping in the dialog and cannot tell a typed `τ` from `\tau`.

## R8. Pictures

- **Decision**: `image` (features `bmp`, `gif`, `jpeg`, `png`) decodes raster pictures; `resvg`
  renders SVG. A raster picture becomes one texture drawn as a rotated quad tinted by its opacity.
  SVG is rendered at a power-of-two size near its screen size. Textures are at most 4096 pixels on
  a side. An animated GIF shows its first frame.
- **Safety**: files above 10 MiB are refused before reading. Decoding is limited to 16384 pixels a
  side and 256 MiB. The SVG resolver for external references is replaced by one that returns
  nothing, because the default reads any local file named by the picture; only embedded `data:`
  references work. SVG text uses only the bundled Noto Sans.
- **Failure**: bytes that cannot be decoded show a crossed box (Qucs-S draws a rectangle).
- **Original size**: raster pixels or the SVG size, one per drawing unit, scaled down
  proportionally to at most 10000.

## R9. File format

- **Decision**: one `*@rigel {"p":…}` annotation per painting, written after the text sections and
  before `.end`. Picture bytes follow as base64 in `{"pd":n,"b64":…}` lines of at most 4096
  characters. The version written is 3 when the circuit has paintings and 2 otherwise. Details in
  [contracts/file-format.md](contracts/file-format.md).
- **Rationale**: older versions ignore unknown annotations, so they would open a version 2 file and
  silently lose the paintings on save; version 3 makes them refuse instead. Files without paintings
  stay readable by them. A trial with ngspice 47 ran a 14 MB file, both as one line and as 4 KiB
  lines, and gave the correct operating point; short lines are kept for text editors.

## R10. Undo and memory

- **Decision**: picture bytes are held as `Arc<[u8]>`.
- **Rationale**: history keeps up to 200 whole-schematic snapshots; copying a 10 MiB picture into
  each would use 2 GiB. `Arc` equality returns at once for shared data, so comparing snapshots
  stays cheap.

## R11. Interaction

- **Decision**: placement is a pure state machine in the core (`Draft`): each click advances it and
  the pointer position gives a preview. Text and image drafts finish on one click and ask the
  application to open a dialog.
- **Click priority**: handles of selected paintings, then circuit items, then paintings from top to
  bottom. Qucs-S also tests components first and paintings last
  (`schematic_element.cpp`, lines 890 and 1047), so a translucent area never blocks the part below.
- **Text bounds**: hit testing takes a `TextMetrics` trait; the UI measures with egui fonts and
  tests use fixed metrics.
- **Arc angles**: the pointer's angle about the center is used as the ellipse parameter, and the
  span is end minus start, signed, as in `paintings/ellipsearc.cpp`. Selection tests the span
  correctly for negative spans, which the Qucs-S test does not.
- **Dragging from the panel**: not offered for paintings, which need their own clicks.

## R12. Dependencies

| Crate | Change | License | Why |
|-------|--------|---------|-----|
| `resvg` 0.50 (`text`, `raster-images`) | dev → normal, app | Apache-2.0 OR MIT | SVG pictures and `tiny-skia` |
| `tiny-skia` 0.12 | through `resvg` | BSD-3-Clause | shape rasterizing |
| `image` 0.25 (`bmp`, `gif`, `jpeg`, `png`) | new direct, app; already built | MIT OR Apache-2.0 | raster pictures |
| `base64` 0.23 | new direct, core; already locked | MIT OR Apache-2.0 | pictures in the file |

Crates new to `Cargo.lock`, checked on 2026-11-29: `gif` 0.14.2 (MIT OR Apache-2.0),
`color_quant` 1.1.0 (MIT) and `image-webp` 0.2.4 (MIT OR Apache-2.0).

## R13. Version and visual identity

- **Version**: commits increment the patch; the commit that starts writing format 3 makes the
  version `0.3.0`, since older versions cannot read those files.
- **Identity review**: the icon and thumbnail show Orion, Rigel and circuit imagery; drawing tools
  do not make them inaccurate or incomplete. Expected outcome: no change.
- **Export**: RigelSpice exports plots only; there is no picture export of the schematic, so none
  is affected. The specification was corrected accordingly.

## R14. Memory used by builds

- **Finding** (2026-11-29): `cargo test --all-features` exhausted a 16 GiB machine, and the kernel
  killed the editor. The kernel log showed 15 linkers holding 5.2 GiB; no test was running. Each
  test program was about 430 MiB, mostly debug information, and one link peaked at 2.0 GiB.
- **Decision**: `[profile.dev] debug = "line-tables-only"` and no debug information for
  dependencies.
- **Result**: a test program is 88 MiB, one link peaks at 0.8 GiB, and relinking every test with
  16 jobs peaks at 4.9 GiB.
- **Alternative**: limiting build jobs in `.cargo/config.toml`: rejected, since it slows every
  machine and leaves the programs large.
