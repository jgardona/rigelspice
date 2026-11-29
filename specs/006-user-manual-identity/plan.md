# Implementation Plan: User Manual and Visual Identity

**Branch**: `feature/documentation` | **Date**: 2026-11-29 | **Spec**: [spec.md](spec.md)

**Input**: Feature specification from `specs/006-user-manual-identity/spec.md`

## Summary

Deliver an illustrated Markdown manual in `docs/manual/`, an application icon and a GitHub
thumbnail themed on Orion, Rigel and circuit simulation, and a **Help** menu entry that opens the
online manual. Screenshots are rendered by the application's own test harness and artwork is
rendered from SVG sources by a Rust test, so each can be regenerated with one command. Tests fail
when links break, images are missing, artwork drifts from its source, or a new component or
shortcut is not in the manual.

## Technical Context

**Language/Version**: Rust stable, edition 2024, `rust-version` 1.95

**Primary Dependencies**: `eframe` 0.37, `egui_kittest` 0.37 (existing); new direct `webbrowser`
1.2 (already locked); new dev-only `resvg` 0.50 and `pulldown-cmark` 0.13

**Storage**: repository files only; application settings unchanged

**Testing**: `cargo test`; `egui_kittest` UI and offscreen rendering tests (`render-tests`
feature); ngspice for simulation scenes

**Target Platform**: Linux desktop, Wayland and X11 (KDE in use)

**Project Type**: desktop application in a Cargo workspace

**Performance Goals**: no change to frame rate or start-up behavior beyond decoding one 256 px
icon

**Constraints**: manual readable on GitHub and offline; thumbnail 1280 × 640 under 1 MB; icon
legible from 16 px; tests write into the repository only on request

**Scale/Scope**: 15 manual pages, about 35 screenshots, 3 example circuits, 6 icon sizes, 1
thumbnail, 1 menu entry

All unknowns are resolved in [research.md](research.md).

## Constitution Check

*GATE: constitution 2.1.0. Checked before research and again after design: both pass.*

| Principle | Status | How the design meets it |
|-----------|--------|-------------------------|
| I. English | Pass | manual, artwork text, interface and documents in English |
| II. Rust | Pass | renderers and checks are Rust tests; no scripts; SVG, Markdown and `.desktop` are data. Dependencies justified in research R3, R6, R7; no `unsafe` |
| III. Idiomatic | Pass | `BrowserError` as a typed error; `expect` only when decoding the embedded icon (documented invariant, covered by a test) |
| IV. SOLID | Pass | `WebBrowser` is a one-method trait, injected, with a real second implementation for tests |
| V. Tests | Pass | `tests/help.rs`, `tests/identity.rs`, `tests/manual.rs`, `tests/manual_screenshots.rs`; unit tests beside new code |
| VI. Modular | Pass | all code in the library crate; the core crate is untouched; the binary stays thin |
| VII. Versioning | Pass | backward compatible before 1.0: each commit increments the patch (first 0.2.6) |
| VIII. Manual | Pass | this feature creates it; **Help** menu is documented and illustrated |
| IX. Identity | Pass | this feature creates icon and thumbnail with sources in the repository, original work |
| License | Pass | new dependencies are permissive; artwork GPL-3.0-or-later; font already OFL |
| Workflow gates | Pass | specification, plan and tasks precede implementation |

**Manual impact**: creates all pages. **Identity review**: creates the identity.

No violations, so no complexity tracking.

## Project Structure

### Documentation (this feature)

```text
specs/006-user-manual-identity/
├── spec.md
├── plan.md
├── research.md
├── data-model.md
├── quickstart.md
├── contracts/
│   ├── ui.md
│   ├── manual.md
│   └── assets.md
└── tasks.md          # /speckit-tasks
```

### Source Code (repository root)

```text
Cargo.toml                         # repository field, dependencies, version
README.md                          # thumbnail, manual link
assets/
├── identity/                      # NEW: SVG sources, PNG outputs, README.md
└── linux/rigelspice.desktop       # NEW
docs/
├── manual/                        # NEW: pages, images/, examples/
└── maintaining.md                 # NEW
src/
├── identity.rs                    # NEW: application identifier, icon, viewport, manual address
├── lib.rs                         # use identity::viewport(), inject SystemBrowser
├── app.rs                         # with_web_browser, open the manual
├── platform/
│   ├── mod.rs
│   └── web_browser.rs             # NEW: trait, SystemBrowser, UnavailableBrowser
└── ui/
    ├── menu.rs                    # Help menu, Command::UserManual, F1, public shortcut list
    └── dialogs.rs                 # Dialog::ManualAddress
tests/
├── common/mod.rs                  # FakeBrowser
├── help.rs                        # NEW
├── identity.rs                    # NEW
├── manual.rs                      # NEW
└── manual_screenshots.rs          # NEW, feature render-tests
.specify/templates/tasks-template.md   # manual and identity part
```

**Structure Decision**: the existing workspace is kept. Only the application crate changes;
`src/identity.rs` gathers what identifies the application, so `run()` stays small and the values
are testable without opening a window.

## Delivery Order

1. **Help** menu (FR-009), example circuits, screenshot generator, manual pages and checks (US1).
2. Identity artwork and its test, window icon and menu entry, then their manual text (US2).
3. `docs/maintaining.md` and the tasks template (US4).
4. Thumbnail and repository `README.md` (US3).

The order follows the specification's priorities: the manual is the minimum useful result and can
ship without the artwork.

## Risks

- **Wayland icon**: the taskbar icon appears only after the menu entry is installed (research R4);
  the manual and troubleshooting page say so.
- **Online manual address**: it resolves only after the branch is merged into `master` and pushed.
- **Artwork judgment**: legibility and appearance need the maintainer's approval of the rendered
  icon and thumbnail. No screenshot contains either, so the manual does not wait for it.
- **Constitution not versioned**: `.gitignore` excludes `.specify/`, so the amendment stays local
  unless the maintainer decides otherwise.
