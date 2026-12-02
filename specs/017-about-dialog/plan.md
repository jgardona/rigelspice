# Implementation Plan: About Dialog

**Branch**: `feature/create-about-dialog` | **Date**: 2026-12-02 | **Spec**: [spec.md](spec.md)

**Input**: Feature specification from `/specs/017-about-dialog/spec.md`

## Summary

Add **Help → About RigelSpice**, a blocking dialog that shows the name, description, version,
author, license and a list of credited third-party components. The credits are constant data in
the application, shown with the shared dialog frame. A test compares them with the direct
dependencies in both manifests.

## Technical Context

**Language/Version**: Rust, edition 2024, stable

**Primary Dependencies**: eframe/egui 0.37 (existing). No new dependency.

**Storage**: N/A

**Testing**: `cargo test`, `egui_kittest`, release frame time test

**Target Platform**: Linux and the other desktop targets of the application

**Project Type**: Desktop application (Cargo workspace: GUI-free core and egui application)

**Performance Goals**: 95th percentile frame time at most 16.7 ms while opening, scrolling and closing

**Constraints**: Works offline; no mention of Qucs-S in the dialog

**Scale/Scope**: One menu entry, one dialog, about 13 credited components

## Constitution Check

| Principle | Result |
|-----------|--------|
| I. English | Pass. |
| II. Rust | Pass. No new dependency, no `unsafe`. |
| III. Idiomatic code | Pass. Static typed data; no fallible paths. |
| IV. SOLID | Pass. Credit data (`identity`) is separate from drawing (`ui::dialogs`). |
| V. Tests | Pass. Unit, integration, manifest and frame time tests. |
| VI. Modular | Pass with note: credits describe the application crate and its identity, so they belong in `src/identity.rs`, not in the core. |
| VII. Versioning | Pass. Bump `0.4.9` to `0.4.10` (PATCH, pre-1.0) and update `Cargo.lock`. |
| VIII. Manual | Pass. Update `docs/manual/interface.md` (Help), new scene `about-dialog`, regenerate `help-menu`, set the described version to 0.4.10. |
| IX. Visual identity | Pass. Reviewed: an About dialog makes neither icon nor thumbnail inaccurate or incomplete. No change. |
| X. Responsive UI | Pass. `tests/about_performance.rs` checks 16.7 ms at the 95th percentile. |
| License | Pass. No new dependency. Existing notices of origin are not changed. |

Re-check after Phase 1 design: unchanged, all pass.

## Project Structure

### Documentation (this feature)

```text
specs/017-about-dialog/
├── plan.md
├── research.md
├── data-model.md
├── quickstart.md
├── contracts/ui-contract.md
└── tasks.md             # created by /speckit-tasks
```

### Source Code (repository root)

```text
src/identity.rs               # CHANGED: author, license, description, credited components
src/ui/dialogs.rs             # CHANGED: Dialog::About and its body
src/ui/menu.rs                # CHANGED: Command::About, Help menu entry
src/app.rs                    # CHANGED: open the dialog; keep its Escape from the canvas
tests/about.rs                # NEW: behavior and manifest check
tests/about_performance.rs    # NEW: frame times
tests/theme.rs                # CHANGED: About joins the dialog table
tests/manual_screenshots.rs   # CHANGED: about-dialog scene
docs/manual/                  # CHANGED: interface.md, README.md, images
Cargo.toml / Cargo.lock       # CHANGED: version 0.4.10
```

**Structure Decision**: Extend the existing modules; no new module or crate.

## Complexity Tracking

No violations.
