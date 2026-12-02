---
description: "Task list for the About dialog"
---

# Tasks: About Dialog

**Input**: Design documents in `specs/017-about-dialog/` (plan.md, spec.md, research.md,
data-model.md, contracts/ui-contract.md, quickstart.md)

**Tests**: Required by constitution Principles V and X. Write each story's tests first and see
them fail.

**Builds**: Run every cargo command in a memory-capped scope with two jobs, as in
[quickstart.md](quickstart.md). Do not edit sources while a build runs.

## Phase 1: Setup

- [X] T001 Set `version = "0.4.10"` under `[workspace.package]` in `Cargo.toml` and let cargo update `Cargo.lock`

## Phase 2: Foundational

None. The dialog frame (`src/ui/modal.rs`) and the test fixtures (`tests/common/mod.rs`) exist.

## Phase 3: User Story 1 - See who made the application (Priority: P1) 🎯 MVP

**Goal**: **Help → About RigelSpice** shows name, version, description, author and license.

**Independent Test**: `cargo test --test about` passes; the dialog opens from the menu and closes with **Close** or `Escape`.

- [X] T002 [US1] Create `tests/about.rs` (`mod common;`, style of `tests/help.rs`): clicking **Help** then **About RigelSpice** sets `Some(Dialog::About)`; the labels `RigelSpice <env!("CARGO_PKG_VERSION")>`, `A schematic editor and frontend for the ngspice circuit simulator`, `Author: Julio C. B. Gardona` and `License: GPL-3.0-or-later` are shown; the Help menu lists **User Manual**, **About RigelSpice**, then the disabled version line; **Close** closes; `Escape` closes and leaves the chosen component tool, the selection, the document and its unsaved state, and simulation results unchanged; a click and a shortcut aimed at the canvas do not edit the circuit while it is open; with a running `FakeSimulator`, the run continues and a failed run does not replace the dialog; the dialog lies inside a 640×420 window (`dialog_rect`, `assert_inside`)
- [X] T003 [US1] In `src/identity.rs` add documented public constants `AUTHOR = "Julio C. B. Gardona"`, `LICENSE = env!("CARGO_PKG_LICENSE")`, `VERSION = env!("CARGO_PKG_VERSION")`, `DESCRIPTION = env!("CARGO_PKG_DESCRIPTION")`, update the module doc comment (now also credits, feature 017), and add a unit test for the author and license values
- [X] T004 [US1] In `src/ui/dialogs.rs` add the documented variant `Dialog::About`, its `area_id` kind `"about"`, and its arm in `show`: `modal::show` with title `About RigelSpice`, `SIZE` (Short, 440), body lines 1–4 of `specs/017-about-dialog/contracts/ui-contract.md` using the T003 constants, and one `confirmed(ui, "Close")` action that also closes on `ui.input_mut(|i| i.consume_key(Modifiers::NONE, Key::Escape))`
- [X] T005 [P] [US1] In `src/ui/menu.rs` add `Command::About` (doc: `Help → About RigelSpice.`) and, in the Help menu directly after **User Manual**, `item(ui, true, "About RigelSpice", "", Command::About, &mut out)` before the separator; no shortcut
- [X] T006 [US1] In `src/app.rs` handle `Command::About => self.dialog = Some(Dialog::About)` in `execute`, and add `|| matches!(self.dialog, Some(Dialog::About))` to `self.canvas.keyboard_taken` so `Escape` does not also drop the tool; extend the comment there
- [X] T007 [US1] In `tests/theme.rs` add to the `dialogs()` table an entry with confirming button `"Close"`, opening `dialog(f, Dialog::About)`, with no other buttons

**Checkpoint**: Story 1 works on its own.

## Phase 4: User Story 2 - See which components the application uses (Priority: P2)

**Goal**: The same dialog credits ngspice, Noto Sans and every direct library, each with role and license.

**Independent Test**: The manifest test passes and every entry can be scrolled to.

- [X] T008 [US2] In `tests/about.rs` add: (a) a test that line-scans `Cargo.toml` and `crates/rigelspice-core/Cargo.toml` (read via `env!("CARGO_MANIFEST_DIR")`), collects the keys of `[dependencies]`, `[target.*.dependencies]` and names from `[dependencies.<name>]` / `[target.*.dependencies.<name>]` tables, ignores dev and build dependencies and `rigelspice-core`, asserts the set is not empty and equals the names of `CREDITS` with kind `Library`; (b) names are unique and name, role and license are not empty; (c) the open dialog shows the heading `Components` and, for each credit in order, name with license and role, including ngspice and Noto Sans; (d) in a 640×420 window the last entry can be scrolled into view while **Close** stays inside the window; (e) no drawn text or credit field contains "qucs", compared case-insensitively; (f) the dialog stays inside the window in the light and dark themes and with enlarged text sizes
- [X] T009 [US2] In `src/identity.rs` add documented `pub enum CreditKind { Program, Font, Library }`, `pub struct Credit { name, role, license, kind }` (all `&'static str` but `kind`) and `pub const CREDITS: &[Credit]` with exactly the 15 rows of the "Entries" table in `specs/017-about-dialog/data-model.md`, same order, texts verbatim. Constraints: `name` "Not empty, unique"; `role` "Not empty"; `license` "Not empty"; "`Library` entries equal the direct dependencies". All entries are shown on every platform
- [X] T010 [US2] In the `Dialog::About` body in `src/ui/dialogs.rs` add a separator, the strong heading `Components`, and for each of `identity::CREDITS` a line `<name> — <license>` and below it the role; rely on the scrolling of `modal::show`
- [X] T011 [P] [US2] Create `tests/about_performance.rs` in the style of `tests/zoom_performance.rs`: in a small window, repeatedly open the dialog, scroll its body down and up with mouse wheel events, and close it; collect `common::frame_time` for each frame and call `common::assert_60_fps("about dialog", times)`; mark with `#[cfg_attr(debug_assertions, ignore = "timing thresholds apply to optimized builds; run with cargo test --release --test about_performance")]`

**Checkpoint**: Both stories work.

## Phase 5: Manual and Visual Identity

- [X] T012 In `tests/manual_screenshots.rs` add the scene `about-dialog` after `manual-address` (open with `Command::About`, region `app_dialog`, required texts `About RigelSpice`, `Julio C. B. Gardona`, `Components`, `Close`), and add `About RigelSpice` to the required texts of `help-menu`
- [X] T013 In `docs/manual/interface.md`, section **Help**, describe **Help → About RigelSpice** (what it shows, **Close** and `Escape`) with `![…](images/about-dialog.png)` and a text alternative; update the `help-menu.png` alternative to name the new entry; in `docs/manual/README.md` set `Describes RigelSpice 0.4.10`. Do not mention Qucs-S
- [X] T014 Run `RIGELSPICE_UPDATE_ASSETS=1 cargo test --features render-tests --test manual_screenshots` (needs a graphics adapter and ngspice); view `docs/manual/images/about-dialog.png` and `help-menu.png`, and revert any unrelated image changes
- [X] T015 Confirm the artwork review recorded in `specs/017-about-dialog/plan.md` (Principle IX: icon and thumbnail unchanged) still holds for the built dialog

## Phase 6: Polish

- [X] T016 Run the gates: `cargo fmt --all --check`; `cargo clippy --all-targets --all-features -- -D warnings`; `cargo test --all-features`; `cargo test --release --workspace --all-features -- --include-ignored`
- [ ] T017 Do the manual checks of `specs/017-about-dialog/quickstart.md` with `cargo run`, and report any that could not be done

## Dependencies & Execution Order

- T001 first.
- US1: T002 → T003 → T004, T005 → T006 → T007. The code compiles once T004–T006 are all in.
- US2 depends on US1 (it fills the same dialog): T008 → T009 → T010; T011 after T010.
- T012 → T013 → T014 → T015, after both stories. T016 → T017 last.

## Parallel Opportunities

Few: the stories share files. T005 can be written alongside T004, and T011 alongside T012.
Build and test runs stay sequential.

## Implementation Strategy

MVP is User Story 1 (T001–T007): a working About dialog with credit to the author. Then add the
component credits (US2), then the manual and gates. Commit only when asked.
