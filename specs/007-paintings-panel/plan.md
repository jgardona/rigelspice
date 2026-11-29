# Implementation Plan: Paintings Panel with Transparency

**Branch**: `feature/bring-paintings-tools` | **Date**: 2026-11-29 | **Spec**: [spec.md](spec.md)

**Input**: Feature specification from `specs/007-paintings-panel/spec.md`

## Summary

Add the nine Qucs-S paintings to the right panel, each placed, selected, resized, edited, saved and
undone like other items, with an alpha setting for every color and an opacity for images. The core
crate gains a GUI-free `painting` module (model, geometry, hit testing, placement, text notation)
and stores paintings in the circuit file as annotations, format version 3. The application draws
shapes with a CPU rasterizer, which keeps each translucent layer uniform, shows pictures as
textures, and adds the property dialogs.

## Technical Context

**Language/Version**: Rust stable, edition 2024, `rust-version` 1.95

**Primary Dependencies**: `eframe` 0.37, `egui_kittest` 0.37 (existing); `resvg` 0.50 moves from
development to normal; new direct `image` 0.25 and, in the core, `base64` 0.23

**Storage**: the circuit file (`.cir`); application settings unchanged

**Testing**: `cargo test`; unit tests on pixels without a graphics adapter; `egui_kittest` UI and
offscreen render tests (`render-tests` feature); ngspice tests (`ngspice-tests` feature)

**Target Platform**: Linux desktop, Wayland and X11 (KDE in use)

**Project Type**: desktop application in a Cargo workspace

**Performance Goals**: no visible delay moving, panning and zooming with 200 paintings (SC-005);
a zoom step redraws them within one 60 Hz frame in an optimized build

**Constraints**: files remain runnable by ngspice; files without paintings stay readable by
earlier versions; pictures at most 10 MiB; picture files treated as untrusted input

**Scale/Scope**: 9 panel entries, 7 shape kinds, 5 dialog layouts, 1 new manual page

All unknowns are resolved in [research.md](research.md).

## Constitution Check

*GATE: constitution 2.1.0. Checked before research and again after design: both pass.*

| Principle | Status | How the design meets it |
|-----------|--------|-------------------------|
| I. English | Pass | all names, text and documents in English |
| II. Rust | Pass | Rust only; dependencies justified in research R12; no `unsafe` |
| III. Idiomatic | Pass | closed `Shape` enum and bounded newtypes instead of the Qucs-S class hierarchy; typed errors for pictures and file entries; no panics on file input |
| IV. SOLID | Pass | model, geometry, placement, file codec, rasterizer and dialogs are separate; `TextMetrics` is injected and has a test implementation; `FileDialogs` gains `pick_image` |
| V. Tests | Pass | unit tests beside new code; integration tests for the UI and the file format; render tests for transparency; expected pixel values from the blending formula; geometry expectations cite Qucs-S |
| VI. Modular | Pass | domain in the core crate, which gains no GUI dependency; drawing and decoding in the application library; dependencies point to the core |
| VII. Versioning | Pass | each commit increments the version; the commit introducing format 3 is `0.3.0` |
| VIII. Manual | Pass | new page and screenshots, listed below |
| IX. Identity | Pass | reviewed, listed below |
| Reference source | Pass | behavior cites Qucs-S files; only the special-character table is translated, with its GPL-2.0-or-later notice; icons and fill tiles are original |
| License | Pass | new dependencies are permissive; transitive additions verified when added |
| Workflow gates | Pass | specification and plan precede implementation |

**Manual impact**: new `docs/manual/paintings.md` (every painting, dialogs, transparency, text
notation, images); updates to `README.md` (contents, version), `editing.md`, `files.md` (format 3
needs 0.3 or later), `shortcuts.md` (double-click, `R`, `M`) and `troubleshooting.md` (refused
pictures). The manual check accepts `paintings.md` for panel entries. New screenshot scenes:
paintings on a circuit, the rectangle, arrow, text and image dialogs; existing pictures that show
the panel are regenerated, with a taller window where it no longer fits.

**Identity review**: drawing tools do not make the icon or thumbnail inaccurate or incomplete: no
change. Reviewed on 2026-11-29 against the finished feature: the files in `assets/identity/` are
unchanged, so there is no new thumbnail to publish.

No violations, so no complexity tracking.

## Project Structure

### Documentation (this feature)

```text
specs/007-paintings-panel/
├── spec.md
├── plan.md
├── research.md
├── data-model.md
├── quickstart.md
├── contracts/
│   ├── file-format.md
│   └── ui.md
└── tasks.md          # /speckit-tasks
```

### Source Code (repository root)

```text
Cargo.toml                              # dependencies, version
crates/rigelspice-core/
├── Cargo.toml                          # base64
├── src/
│   ├── painting/                       # NEW
│   │   ├── mod.rs                      # Painting, Shape, styles, bounded values
│   │   ├── geometry.rs                 # points, areas, transforms, handles, resize
│   │   ├── hit.rs                      # hit testing, bounds, TextMetrics
│   │   ├── draft.rs                    # placement state machine
│   │   └── richtext.rs                 # text notation and character table
│   ├── schematic/{mod,edit}.rs         # paintings in schematic, selection, clipboard
│   ├── document/format.rs              # version 3, content_bottom
│   └── document/painting_format.rs     # NEW: painting annotations
└── tests/{file_roundtrip,ngspice_e2e,performance}.rs
src/
├── app.rs                              # painting dialog, placing requests
├── platform/file_dialogs.rs            # pick_image
└── ui/
    ├── component_bar.rs                # Paintings group
    ├── icons.rs                        # nine icons
    ├── canvas/interaction.rs           # tool, priority, handles, bounds
    ├── canvas/painting_tools.rs        # NEW: draft and resize interaction
    └── painting/                       # NEW
        ├── mod.rs                      # draw in order, texture cache
        ├── raster.rs                   # shapes to pixels
        ├── patterns.rs                 # fill tiles, dashes
        ├── text.rs                     # layout, rotation, metrics
        ├── picture.rs                  # decode, SVG, limits
        └── dialog.rs                   # property dialogs and color control
tests/
├── common/mod.rs                       # fake image choice
├── paintings.rs                        # NEW
├── painting_render.rs                  # NEW, feature render-tests
├── painting_performance.rs             # NEW, release only
├── component_panel.rs, manual.rs, manual_screenshots.rs
docs/manual/                            # paintings.md and updates
```

**Structure Decision**: the existing workspace is kept. `painting` is a top-level core module that
`schematic` depends on, so dependencies stay acyclic. The canvas interaction module is already
large, so painting interaction and drawing get their own modules.

## Delivery Order

1. Core model, geometry, file format version 3 (`0.3.0`).
2. US1: rasterizer, panel group, placing, click and area selection, delete, drawing order,
   **Fit View**.
3. US2: dialogs, color control with alpha, fill patterns, line styles.
4. US3: move, resize handles, rotate, mirror, clipboard.
5. US4: text and elliptic arc.
6. US5: images.
7. Manual, screenshots and identity review.

The manual page grows with each story; screenshots are regenerated at the end.

## Risks

- **Rasterizing while zooming**: many large paintings are redrawn on each zoom step. The
  performance test guards SC-005; it passes since shapes are rasterized on several threads
  (research R4).
- **Panel height**: with three more rows the panel scrolls in a 1280 × 720 window (measured: the
  Controlled group ends at y = 592 of 695). The test of feature 002 that requires every entry
  without scrolling at that size keeps applying to components and tools only; all entries stay
  visible at 1280 × 820.
