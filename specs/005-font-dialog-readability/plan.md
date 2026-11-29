# Implementation Plan: Readable Fonts and Dialogs

**Branch**: `feature/enhance-font-and-dialogs-readability` | **Date**: 2026-11-29 | **Spec**: [spec.md](spec.md)

**Input**: Feature specification from `specs/005-font-dialog-readability/spec.md`

## Summary

The eleven dialogs move to one shared frame that sets their width, border, backdrop, scrolling and
button size. The application embeds Noto Sans from `assets/` and uses a larger text scale. Layout
values that assume the old text size are derived from the text instead.

Approach:

- **Dialog frame**: a new UI module draws title, scrolling body and action row for every blocking
  dialog; the node label prompt uses the same frame style and buttons.
- **Theme**: a new UI module installs the font and the text and control sizes once, for both color
  themes.
- **Layout**: readout widths, plot axis sizes, cursor label offsets and field widths follow the
  text size.

- **Desktop sizes** (added after review): on KDE the text sizes come from the desktop's font
  settings, read by a small platform adapter and injected into the application.

Decisions and their evidence are in [research.md](research.md).

## Technical Context

**Language/Version**: Rust, edition 2024, stable toolchain (MSRV 1.95)

**Primary Dependencies**: `eframe`/`egui` 0.37, `egui_plot` 0.38; no new crate. New asset: Noto
Sans Regular 2.015 (OFL-1.1, about 620 kB), embedded in the application

**Storage**: saved settings do not change; KDE's `kdeglobals` is read, never written

**Testing**: `cargo test`; app unit tests, `egui_kittest` UI tests, offscreen render tests
(feature `render-tests`), release performance tests

**Target Platform**: Linux desktop (acceptance); Windows and macOS not gated

**Project Type**: desktop application (core library crate plus app crate with a thin binary)

**Performance Goals**: no new per-frame work beyond measuring text; the existing plot performance
tests keep passing

**Constraints**: every dialog inside a 640 × 420 point window; no system font or network access; no
`unsafe`

**Scale/Scope**: 2 user stories; 11 dialogs; one font file

## Constitution Check

*GATE: Must pass before Phase 0 research. Re-check after Phase 1 design.*

| Principle | Status | Evidence |
|-----------|--------|----------|
| I. English | PASS | All artifacts, identifiers and UI text are in English. |
| II. Rust | PASS | Rust only, stable, no `unsafe`, no new dependency. |
| III. Idiomatic | PASS | A `DialogSize` enum replaces per-dialog size numbers; layout values come from the style instead of repeated constants. |
| IV. SOLID | PASS | Theme and dialog frame each have one module and one reason to change. No new trait. |
| V. Tests | PASS | Unit tests for the theme and dialog sizes; UI tests for every dialog at both window sizes; glyph coverage test; existing tests adapted, none disabled. |
| VI. Modular | PASS | The change stays in the app crate's UI layer; the core is untouched. |
| VII. SemVer | PASS | Before 1.0.0 and nothing incompatible for users' files: each commit increments the patch number from the current 0.2.5, including the commit of these documents. |
| Qucs-S reference | PASS | Not relied upon; no code or asset is taken from it. |
| License | PASS, with approval | Noto Sans is under OFL-1.1, which is not on the accepted list. See **License Approval**. |
| Workflow gates | PASS | Listed in [quickstart.md](quickstart.md). |

**Gate result**: PASS.

**Post-design re-check (after Phase 1)**: PASS. No crate, trait or dependency is added. The only
public additions are the `theme` and `modal` UI modules.

## License Approval

| Item | Value |
|------|-------|
| Asset | Noto Sans Regular 2.015, `NotoSans-Regular.ttf` |
| License | SIL Open Font License 1.1 |
| Copyright | Copyright 2022 The Noto Project Authors (<https://github.com/notofonts/latin-greek-cyrillic>) |
| Approval | Given by the project maintainer on 2026-11-29, during planning |
| Conditions | The font is distributed unmodified, with its copyright notice and license text in `assets/fonts/noto-sans/` |

## Project Structure

### Documentation (this feature)

```text
specs/005-font-dialog-readability/
├── spec.md
├── plan.md              # This file
├── research.md          # Phase 0
├── data-model.md        # Phase 1
├── quickstart.md        # Phase 1
├── contracts/           # Phase 1
│   └── ui.md
├── checklists/requirements.md
└── tasks.md             # Phase 2 (/speckit-tasks)
```

### Source Code (repository root)

`+` new, `~` changed.

```text
assets/fonts/noto-sans/
├── NotoSans-Regular.ttf  +
├── OFL.txt               +
└── README.md             + origin, version, checksum

src/
├── app.rs                ~ installs the theme before the first frame is drawn
├── lib.rs                ~ reads the desktop's sizes and injects them
├── platform/desktop_fonts.rs  + KDE font sizes
├── ui/mod.rs             ~
├── ui/theme.rs           + font, text sizes, control sizes
├── ui/modal.rs           + dialog frame, sizes, buttons
├── ui/dialogs.rs         ~ eight dialogs use the frame
├── ui/param_dialog.rs    ~ uses the frame, wider fields
├── ui/canvas/interaction.rs  ~ node label prompt; canvas hint text size
└── ui/plot_pane/
    ├── math_dialog.rs    ~ uses the frame
    ├── mod.rs            ~ readout width and height from the text
    ├── spectrum_view.rs  ~ same
    ├── draw.rs           ~ axis sizes from the text
    ├── labels.rs         ~ cursor label offsets from the text
    ├── cursor_controls.rs  ~ width from the text
    ├── measure_panel.rs  ~ rows as high as their text
    └── signal_list.rs    ~ list sizes from the text

tests/
├── desktop_fonts.rs      + reading kdeglobals, and the application at those sizes
├── theme.rs              + font, sizes, glyphs, controls reachable at 640 × 420
├── dialogs.rs            + every dialog at both window sizes
├── common/mod.rs         ~ helpers that open each dialog
└── other UI tests        ~ where positions or sizes changed
README.md                 ~ features, layout, font license
```

**Structure Decision**: the existing two-crate workspace. Only the app crate changes. The `assets/`
folder at the repository root holds files that are compiled into the application.

## Delivery Order

Each step builds, passes the gates and can ship alone.

1. **Dialog frame** with its unit tests, then move the dialogs to it one module at a time, each
   with its UI tests. This completes US1.
2. **Font**: add the assets and the theme module with the font only.
3. **Text scale**: sizes and control spacing in the theme, then the derived layout values, then the
   checks at 640 × 420 in every dock position.
4. README and the quickstart validation.

## Risks

| Risk | Handling |
|------|----------|
| A dialog does not grow, or exceeds the window, because areas keep last frame's size | Fixed rule for width and scroll height (research R4); UI tests that grow content and resize the window |
| Larger text hides plot controls in a small or side-docked pane | UI tests at 640 × 420 for each dock side; scroll the header if wrapping is not enough (research R7) |
| Existing UI and pixel tests depend on positions | Adapt them to the new layout; keep what they assert |
| Larger axis labels shift stacked plots out of line | Axis width measured from the widest label; render test |
| The first frame is drawn with the old sizes | Install before any widget is drawn; test the first frame's font (research R2) |

## Complexity Tracking

No constitution violations.
