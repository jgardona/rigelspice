# Implementation Plan: Theme Choice

**Branch**: `feature/bring-paintings-tools` | **Date**: 2026-11-29 | **Spec**: [spec.md](spec.md)

## Summary

Add a **Theme** menu with **System**, **Dark** and **Light**. The choice is a field of the
application settings, which are already stored between sessions, and is handed to egui, which has
both appearances.

## Technical Context

**Language/Version**: Rust stable, edition 2024, `rust-version` 1.95

**Primary Dependencies**: `eframe` 0.37 (existing); new direct `zbus` 5.19 on Linux (MIT,
already built as a dependency of egui's accessibility support), with its `p2p` feature in tests

**Storage**: the application settings gain `theme`

**Testing**: `cargo test`; `egui_kittest` UI tests; screenshot scenes

## Research

- **Why the theme is always dark on Linux**: `winit` 0.30.13 returns no theme on X11
  (`platform_impl/linux/x11/window.rs`), only the one the application set on Wayland, and sends no
  theme change on either. egui then uses its fallback, dark.
- **Decision**: a `ThemeChoice` enum in `settings`, converted to egui's `ThemePreference` and
  applied on the first frame and on each choice. Settings without it load as **System**.
- **Menu**: a top-level **Theme** menu. A **View** menu was rejected, because the plot pane
  header already has a **View** button.
- **Alternatives**: relying on egui's own stored preference: rejected, it cannot be tested without
  the window system and is not visible in the application's settings. egui's ready-made theme
  buttons: rejected, their labels carry symbols that the application's fonts may lack, and the menu
  follows the application's command pattern instead.

## Following the desktop (correction of 2026-11-29)

- **Finding**: the maintainer's KDE desktop publishes `org.freedesktop.appearance color-scheme`
  through the XDG desktop portal (value 2, prefer light), which RigelSpice did not read.
- **Decision**: `platform::desktop_theme` with a `DesktopTheme` trait, injected into the
  application. `PortalTheme` reads the setting (`ReadOne`, or `Read` on older portals) and follows
  `SettingChanged` on its own thread, waking the window. The start waits at most 500 ms for the
  first answer, so that the first frame has the right theme.
- **Alternatives**: reading KDE's `kdeglobals`, as for font sizes: rejected, it serves KDE only,
  does not notify changes and requires guessing light or dark from colors. Running `gdbus`:
  rejected, an external process for what a library already built does.
- **Tests**: a stand-in portal on a private socket pair, without a message bus; UI tests with a
  fake desktop.

## Constitution Check

*GATE: constitution 2.1.0. Passes.*

| Principle | Status | How the design meets it |
|-----------|--------|-------------------------|
| I. English | Pass | all text in English |
| II. Rust | Pass | `zbus` justified above; no `unsafe` |
| III. Idiomatic | Pass | a closed enum, as for the dock side |
| IV. SOLID | Pass | the menu emits a command; the application applies it; settings only store it; the desktop is a one-method trait with real and fake implementations |
| V. Tests | Pass | settings unit tests and UI tests in `tests/theme.rs` |
| VI. Modular | Pass | application crate only |
| VII. Versioning | Pass | backward compatible before 1.0: `0.3.1` |
| VIII. Manual | Pass | see below |
| IX. Identity | Pass | see below |
| License, workflow | Pass | no new material; specification, plan and tasks precede implementation |

**Manual impact**: `docs/manual/interface.md` gains the **Theme** menu and a **Theme** section with
two new scenes (the menu, the light window); `paintings.md` links to it; every picture that shows
the menu bar is regenerated.

**Identity review**: a theme choice does not make the icon or thumbnail inaccurate: no change.
Reviewed on 2026-11-29: `assets/identity/` is unchanged.

**Found while checking the light theme** (no user could reach it before): the plot cursor lines
were white in both themes and invisible on the light plot, and the orange of warnings in the output
log was too faint on a light background. Both are fixed with regression tests
(`tests/plot_render.rs`, `ui::dialogs`).

## Files

```text
src/platform/desktop_theme.rs  # DesktopTheme, PortalTheme
src/lib.rs               # follows the portal
src/settings.rs          # ThemeChoice, Settings::theme
src/ui/menu.rs           # Theme menu, Command::Theme, MenuState::theme
src/app.rs               # applies the choice
tests/theme.rs, tests/manual_screenshots.rs
docs/manual/, README.md, specs/007-paintings-panel/quickstart.md
```
