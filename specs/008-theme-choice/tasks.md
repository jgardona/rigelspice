# Tasks: Theme Choice

**Input**: [spec.md](spec.md), [plan.md](plan.md)

## User Story 1 - Choose the theme (P1)

- [X] T001 [US1] In `tests/theme.rs` write failing tests: the **Theme** menu offers **System**, **Dark**, **Light** with the current one marked; each choice changes the theme of the context and `settings.theme` without dirtying the document; stored settings apply on the first frame; **System** follows a reported theme and is dark without one
- [X] T002 [US1] In `src/settings.rs` add `ThemeChoice { System, Dark, Light }` (default `System`, `ALL`, `label()`, `preference()`) and `Settings::theme`; unit tests: persistence, and settings stored without a theme load as `System`
- [X] T003 [US1] In `src/ui/menu.rs` add `Command::Theme(ThemeChoice)`, `MenuState::theme` and a **Theme** menu of radio entries between **Simulation** and **Help**; in `src/app.rs` apply the choice on the first frame and on the command; set the version in `Cargo.toml` to `0.3.1`. T001 passes (depends on T002)
- [X] T004 [US1] Render the main window, dialogs and plot in the light theme and fix anything unreadable (SC-003) (depends on T003)

## Manual and Visual Identity

- [X] T005 Add the **Theme** menu and a **Theme** section to `docs/manual/interface.md` with scenes `theme-menu` and `light-theme` in `tests/manual_screenshots.rs`; link it from `docs/manual/paintings.md`; update `README.md`; in `specs/007-paintings-panel/quickstart.md` replace "Switch the desktop theme" by the **Theme** menu; regenerate and review the pictures; set the manual version to `0.3.1`
- [X] T006 Record the identity review in `plan.md` (expected: no change)
- [X] T007 Run `cargo fmt --all --check`, `cargo clippy --all-targets --all-features -- -D warnings` and `cargo test --all-features`

## Correction: System follows the desktop (reported 2026-11-29)

- [X] T008 [US1] Regression tests first in `tests/theme.rs`: with a fake desktop, **System** has its preference from the start and follows changes; a choice wins; without a preference the window system's theme applies
- [X] T009 [US1] Create `src/platform/desktop_theme.rs` (`DesktopTheme`, `NoDesktopTheme`, `PortalTheme`) with tests against a stand-in portal: first read, changes, other namespaces ignored, older portals, no bus; add `zbus` in `Cargo.toml`
- [X] T010 [US1] Apply the desktop's preference in `src/app.rs` when it or the choice changes, and follow the portal in `src/lib.rs`
- [X] T011 Update `docs/manual/interface.md`, `troubleshooting.md`, `README.md`, spec and plan; run the gates of T007
