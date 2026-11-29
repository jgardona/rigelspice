---
description: "Task list for readable fonts and dialogs"
---

# Tasks: Readable Fonts and Dialogs

**Input**: Design documents in `specs/005-font-dialog-readability/`

**Prerequisites**: [plan.md](plan.md), [spec.md](spec.md), [research.md](research.md),
[data-model.md](data-model.md), [contracts/ui.md](contracts/ui.md),
[quickstart.md](quickstart.md)

**Tests**: required. Constitution V demands automated tests with every behavior change. In each
phase, write the test tasks first and confirm they fail (a missing item that stops compilation
counts as failing).

**Organization**: tasks are grouped by user story. Setup, the foundational phase and the polish
phase carry no story label.

## Format: `[ID] [P?] [Story?] Description`

- **[P]**: touches different files from the other open tasks of its group and depends on none of them
- **[US1], [US2]**: user story from [spec.md](spec.md)

## Conventions for every task

- **Gates**, run from the repository root:
  `cargo fmt --all --check`,
  `cargo clippy --all-targets --all-features -- -D warnings`,
  `cargo test --all-features` (needs ngspice on `PATH` and a graphics adapter),
  `cargo test --release --test plot_perf -- --include-ignored`.
- **Compile checkpoints**: the workspace must build and pass the gates at each phase checkpoint.
- **Versions and commits**: commit only when the maintainer asks. Every commit increments the
  patch number of `version` under `[workspace.package]` in `Cargo.toml` (now `0.2.5`) and updates
  `Cargo.lock`.
- A task that creates a module also registers it in the parent `mod.rs`.
- Unit tests go in `#[cfg(test)]` modules beside the code.
- Public items need `///` documentation. No `unwrap`, `expect` or `panic!` on caller-triggered
  conditions in library code. No new dependency. No `unsafe`.
- All sizes are in egui points. "Window" means `ctx.content_rect()`.
- Dialog titles, texts, button labels, field order, outcomes and keyboard behavior stay as they are
  (FR-018), except where a task says to move a control.
- The core crate (`crates/rigelspice-core`) is not changed.

---

## Phase 1: Setup

**Purpose**: a known baseline

- [X] T001 Confirm the working branch is `feature/enhance-font-and-dialogs-readability`, run all gates before changing code, and record the baseline result, with any failure, in the new file `specs/005-font-dialog-readability/checklists/quickstart-results.md`

---

## Phase 2: Foundational (blocks every user story)

**Purpose**: test helpers that both stories use to look at dialogs. No application code changes.

- [X] T002 Add to `tests/common/mod.rs`, without changing existing helpers: `window_rect(f) -> Rect` (the harness content rectangle); `dialog_rect(f, id: egui::Id) -> Rect` reading `ctx.memory(|m| m.area_rect(id))` and panicking in the test with a message when the area was never shown; `assert_inside(outer: Rect, inner: Rect, what: &str)` with a 0.5 point tolerance; and `settle(f)` running 4 frames, since an egui area takes its size one frame after its content changes

**Checkpoint**: gates pass.

---

## Phase 3: User Story 1 - Read and operate dialogs comfortably (P1) 🎯 MVP

**Goal**: all eleven dialogs are wide, clearly framed, have large buttons and stay inside the window
(FR-010 to FR-018). Font and text sizes do not change in this phase.

**Independent Test**: open each dialog at 1280 × 820 and at 640 × 420 and check its size, margin,
border, backdrop, buttons and containment against [contracts/ui.md](contracts/ui.md).

### Tests (write first)

- [X] T003 [US1] Create `src/ui/modal.rs`, register `pub mod modal;` in `src/ui/mod.rs`, and write failing unit tests for the names that T008 implements. With `PAD = 17.5` (16 margin plus 1.5 border) and `GAP = 8` to each window edge: `DialogSize::Short { width: 440.0 }.content_width(1280.0)` is 440; `Short { width: 200.0 }` gives 420; `Short { width: 520.0 }.content_width(500.0)` is `500 - 2*GAP - 2*PAD`; `DialogSize::Reading.content_width(1280.0)` is `0.7*1280 - 2*PAD`; `Reading.content_width(500.0)` is `420 - 2*PAD`; `Reading.content_width(300.0)` is `300 - 2*GAP - 2*PAD`; `max_height(420.0)` is `420 - 2*GAP` for `Short` and `0.7*420` for `Reading`. For `frame()` with the dark and with the light default style: inner margin 16, border width 1.5, WCAG contrast of the border color against `visuals.panel_fill` at least 3:1. `BACKDROP` is `Color32::from_black_alpha(140)`
- [X] T004 [US1] Create `tests/dialogs.rs` with failing tests for the six short dialogs drawn by `src/ui/dialogs.rs` except the two reading ones: set `f.app_mut().dialog` to `Dialog::Error`, `Dialog::ImportReport`, `Dialog::LoadWarnings`, `Dialog::Warnings`, `Dialog::Unsaved(PendingAction::New)` and `Dialog::Settings`, each at `fixture()` and `fixture_with_size(640.0, 420.0)`. Assert: the dialog rectangle (`dialog_rect` with `dialog.area_id()`) lies inside the window and is at least 420 wide; the title's left edge is at least 16 inside it; each action button listed in the table "Dialogs" of contracts/ui.md has a rectangle of at least 88 × 32, lies inside the dialog and is at least 8 from its neighbors; every other button of the settings dialog (`Browse…`, `Use PATH`) meets the same size. Also: with 60 warnings, an error message of 3 000 characters without spaces, and a settings path of 500 characters, the dialog stays inside the window and its title and action buttons stay inside the dialog; opening a second dialog variant right after a first one gives it its own size
- [X] T005 [US1] Add to `tests/dialogs.rs` failing tests for the reading dialogs: `Dialog::Netlist` with 300 lines of 200 characters, and `Dialog::Log` with `f.app_mut().last_output` holding 300 log lines (and once with no output). At 1280 × 820 and 640 × 420 the width and height are each at least 60% of the window, the dialog lies inside it, and `Copy` and `Close` (netlist) or `Close` (log) are at least 88 × 32 and inside the dialog; after `f.harness.set_size(vec2(1600.0, 1000.0))` and `settle` the dialog is larger than before, and after shrinking back it fits again
- [X] T006 [US1] Add to `tests/dialogs.rs` failing tests for the parameter dialog (`ParamDialog::open`, area id `egui::Id::unique("param_dialog")`) and the math dialog (set `f.app_mut().plot.math_dialog` after `simulate`, area id `egui::Id::unique("math_dialog")`): at both window sizes each lies inside the window, is at least 420 wide, and `OK`/`Cancel` or `Add`/`Close` are at least 88 × 32 and inside the dialog; also check `Remove point 1`, `Add point`, `Pick source`, `+ v(out)`, `Edit <name>` and `Remove <name>`. Cases: a MOSFET; a piecewise-linear source with 20 points; a current-controlled switch; entering an invalid value makes the error text appear fully visible and the dialog grows or scrolls without leaving the window; 12 math signals scroll while `Add` and `Close` stay in view; at 640 × 420, moving keyboard focus with `Tab` through the MOSFET dialog keeps the focused field inside the dialog's visible area
- [X] T007 [US1] Add to `tests/dialogs.rs` failing tests for the node label prompt (press `L`, then click the canvas near each of its four corners; area id `egui::Id::unique("node_label_prompt")`): at both window sizes the prompt is at least 280 wide and inside the window, `OK` and `Cancel` are at least 88 × 32; an invalid name shows its error inside the prompt; `Enter` commits a valid name and `Escape` cancels, as today

### Implementation

- [X] T008 [US1] Implement `src/ui/modal.rs` (research R4 to R6). Constants: margin 16, border 1.5, window gap 8, least short width 420, reading fraction 0.7, button minimum `vec2(88.0, 32.0)`, button gap 8, `BACKDROP` black alpha 140. `pub enum DialogSize { Short { width: f32 }, Reading }` with "`Short { width }`: preferred content width, never below 420; height follows content" and "`Reading`: 70% of the window in both directions, width never below 420"; methods `content_width(window_width)` and `max_height(window_height)`; "The window limits every size: the dialog never extends past it". `pub fn frame(style: &Style) -> Frame`: window fill, popup shadow, window corner radius, margin 16, stroke 1.5 in `visuals.widgets.noninteractive.fg_stroke.color` (choose another theme color only if T003's contrast test needs it). `pub fn button(label) -> egui::Button<'static>` with the minimum size, so that callers can use it with `ui.add`, `ui.add_enabled` and `egui::containers::menu::MenuButton`. `pub fn show<S>(ctx, id, title, size, state: &mut S, body: impl FnOnce(&mut Ui, &mut S), actions: impl FnOnce(&mut Ui, &mut S))`, using `egui::Modal` with that frame and backdrop: set the content width with `ui.set_width`; draw the heading; draw the body in a `ScrollArea` (vertical for `Short`, both directions for `Reading`) whose `max_height` and `min_scrolled_height` are both the room left after margins, heading, gaps and the action row (at least 40), with `auto_shrink([false, true])` for `Short` and `[false, false]` for `Reading`; in a body `Ui` set `spacing.interact_size.y = 32`; draw the actions in a wrapped row with `item_spacing.x = 8` below the body. Sizes are recomputed every frame. After the body, when the focused widget changed since the last frame (remember its id in `ui.data_mut`) and its response from `ctx.read_response` lies in this body, call `ui.scroll_to_rect(rect, None)`. Makes T003 pass
- [X] T009 [US1] In `src/ui/dialogs.rs` add `impl Dialog { pub fn area_id(&self) -> egui::Id }`, a different id for each variant, and draw `Error`, `ImportReport`, `LoadWarnings`, `Warnings` and `Unsaved` with `modal::show`, `DialogSize::Short { width: 440.0 }` and `modal::button`; delete `buttons_close`; texts wrap in the body
- [X] T010 [US1] In `src/ui/dialogs.rs` draw `Netlist` and `Log` with `DialogSize::Reading`, removing their own scroll areas and the 420 and 600 point limits: the netlist is a code editor with `desired_width(ui.available_width())` and `desired_rows` filling the body height; log lines keep their colors and do not wrap. Actions: `Copy`, `Close` and `Close`. Makes T005 pass
- [X] T011 [US1] In `src/ui/dialogs.rs` draw `Settings` with `DialogSize::Short { width: 520.0 }`: label `ngspice path`, then the path field on its own row over the whole width (keep `labelled_by`), then `Browse…` and `Use PATH` in a row below, then the resolved path or `ngspice: not found`; actions `OK`, `Cancel`. Makes T004 pass
- [X] T012 [P] [US1] In `src/ui/param_dialog.rs` draw the popup with `modal::show`, `DialogSize::Short { width: 440.0 }`, id `egui::Id::unique("param_dialog")`: grid and points table in the body, `OK` (disabled while there are errors) and `Cancel` as actions; all buttons, including `Remove`, `Add point` and `Pick source`, use `modal::button`; error texts wrap within the room of their column (`ui.set_max_width` before the colored label) so that a long error never widens the dialog past the window; keep the points table's own vertical scroll area, the `widget_info` names and the `Escape` handling
- [X] T013 [P] [US1] In `src/ui/plot_pane/math_dialog.rs` draw the dialog with `modal::show`, `DialogSize::Short { width: 520.0 }`, id `egui::Id::unique("math_dialog")`: remove `WIDTH`, `FRAME` and the inner scroll area; actions `Add` or `Apply`, and `Close`; `Edit <name>`, `Remove <name>` and `+ <signal>` use `modal::button`. If the two closures need the same values, put the dialog, view and chosen action in one state struct passed as `state`. Makes T006 pass together with T012
- [X] T014 [P] [US1] In `show_label_prompt` of `src/ui/canvas/interaction.rs`: give the window `modal::frame`, a content width of at least 280 and `constrain_to(ui.ctx().content_rect())`, keep its position beside the clicked point, wrap the error text, and use `modal::button` for `OK` and `Cancel` with 8 between them. It stays non-blocking, without backdrop. Makes T007 pass
- [X] T015 [US1] Run `cargo test --all-features` and adapt tests in `tests/` that fail because of the new dialog layout (for example `tests/menus.rs`, `tests/param_dialog.rs`, `tests/simulate.rs`, `tests/plot_view.rs`) without changing what they check; no test may be disabled

**Checkpoint**: gates pass; the dialogs are readable. Quickstart scenarios 2 to 10, and 12 for dialogs.

---

## Phase 4: User Story 2 - Read the whole application in a clearer, larger font (P2)

**Goal**: Noto Sans from `assets/` for all proportional text, a larger text scale, and layouts that
fit it (FR-001 to FR-009).

**Independent Test**: start the application and check typeface and sizes in menus, panels, plot
pane, dialogs and schematic; at 640 × 420 every control stays reachable.

### Font

- [X] T016 [P] [US2] Create `assets/fonts/noto-sans/`: copy `/usr/share/fonts/google-noto/NotoSans-Regular.ttf` unchanged ("The file is not modified (license condition)") and confirm SHA-256 `478c558ea716033cd60c03438f628dfa75694dcf6b5f6d505a2f05fd2b4f3823`, stopping to ask the maintainer if it differs or the file is absent; create `OFL.txt` with the line `Copyright 2022 The Noto Project Authors (https://github.com/notofonts/latin-greek-cyrillic)` followed by the SIL Open Font License 1.1 body taken from `fonts/OFL.txt` of the `epaint_default_fonts-0.37.0` crate in the cargo registry (replace its copyright header, then compare the body with <https://openfontlicense.org>; if the page cannot be reached, record that the comparison is pending in `checklists/quickstart-results.md`); create `README.md` there with name, version 2.015, origin (Fedora package `google-noto-sans-fonts` 20260601-3.fc45), checksum, license and the maintainer's approval of 2026-11-29. Check that `git check-ignore` does not ignore these files
- [X] T017 [US2] Create `tests/theme.rs` with failing tests of the font: `theme::font_definitions()` lists `NotoSans-Regular` first in `FontFamily::Proportional`, followed by exactly the proportional list of `FontDefinitions::default()`; the monospace list equals the default one; the bytes of `NotoSans-Regular` equal `include_bytes!("../assets/fonts/noto-sans/NotoSans-Regular.ttf")`; after `fixture()` the context reports glyphs in the proportional family for `µ μ Ω ° — • … → ² Δ −`; the definitions in use by the running app are those of `font_definitions()`
- [X] T018 [US2] Create `src/ui/theme.rs` and register `pub mod theme;` in `src/ui/mod.rs`: `pub const NOTO_SANS: &str = "NotoSans-Regular"`; `pub fn font_definitions() -> FontDefinitions` ("first in the proportional family; all default fonts follow"; "the monospace family is not changed"), with `FontData::from_static(include_bytes!("../../assets/fonts/noto-sans/NotoSans-Regular.ttf"))`; `pub fn install(ctx: &egui::Context)` calling `set_fonts`
- [X] T019 [US2] In `src/app.rs` add a private flag `theme_installed` to `RigelApp` and call `theme::install` once at the start of `show`, before anything is drawn. Makes T017 pass

### Text scale

- [X] T020 [US2] Add to `tests/theme.rs` failing tests: in both `Theme::Dark` and `Theme::Light` styles the text sizes are Small 13, Body 15, Button 15, Monospace 15, Heading 20 (lowered from 16 and 22 after review), and none is below 13; spacing is `item_spacing (8, 4)`, `button_padding (8, 4)`, `interact_size (44, 24)`, `icon_width 18`, `icon_width_inner 10`, `icon_spacing 6`; and, with a plain `egui::Context` running one pass that calls `RigelApp::show` (built with the fakes of `tests/common/mod.rs`), the text `File` of that first frame is already laid out at 15. If that last assertion cannot pass otherwise, `show` calls `ctx.request_discard` in the pass that installs the theme and the test checks the final output of the first run
- [X] T021 [US2] Extend `install` in `src/ui/theme.rs` with `ctx.all_styles_mut` setting the text styles and spacing of T020. Makes T020 pass
- [X] T022 [US2] Create failing tests in `tests/theme.rs` for FR-007 and FR-008: at `fixture_with_size(640.0, 420.0)` with `tran_results()` shown and for each `DockSide`, the menu titles, the component panel items (after scrolling its panel when needed), and the plot header controls `Signals`, `Math…`, `Spectrum`, `Reset view`, `Clear cursors`, `X1`, `X2`, `Y1`, `Y2`, `View`, `Measure` and the export menu each have a rectangle that is, or can be scrolled, inside both the window and the plot pane and does not overlap another of them; the signal list opens inside the window; every entry of each menu is inside the window. At 1280 × 820 the header controls and status bar do not overlap, and the headings and group names of the component panel are not wider than the panel
- [X] T023 [US2] In `src/ui/plot_pane/mod.rs` derive the readout sizes from the text (research R7): `readout_width` takes the width of a monospace digit (`ctx.fonts_mut(|f| f.glyph_width(&font, '0'))`) instead of `CHAR_WIDTH`, with limits 200 to 560; the area below the plot uses the monospace row height plus `item_spacing.y` instead of `18.0` per line. Update the unit test `readout_column_fits_its_longest_line` to pass a character width and to expect at least 21 times that width
- [X] T024 [US2] After T023, in `src/ui/plot_pane/spectrum_view.rs` use the same row height instead of `18.0`, and make the readout width the larger of 345 and the width that `readout_width` (made `pub(super)`) gives for its lines
- [X] T025 [P] [US2] In `src/ui/plot_pane/draw.rs` derive from the text instead of the constants: the Y axis width of stacked plots from the laid out width of `-999.9 µ` in the body font plus the axis title row and padding (today 76); the least thickness of the right axis likewise (today 72); the X axis height as two body rows (today 34). Check that stacked plot areas still line up (existing test in `tests/plot_view.rs`)
- [X] T026 [P] [US2] In `src/ui/plot_pane/labels.rs` place the second cursor name of each pair one galley height plus 2 below the first for X cursors (today 16) and one galley width plus 6 to the right for Y cursors (today 24), so that `X1`/`X2` and `Y1`/`Y2` never overlap; add a unit or UI test with two coincident cursors
- [X] T027 [P] [US2] In `src/ui/plot_pane/cursor_controls.rs` set `WIDTH` to 300; in `src/ui/plot_pane/signal_list.rs` set `MIN_WIDTH` to 300, `MAX_HEIGHT` to 480 and `SWATCH` to 12, keeping the list inside the window
- [X] T028 [P] [US2] In `src/ui/param_dialog.rs` widen the fields (FR-015): 160 to 200, 300 to 360, 100 to 130 and 70 to 90; in `src/ui/dialogs.rs` and `src/ui/plot_pane/math_dialog.rs` confirm that fields fill their row; at 640 × 420 the parameter dialog tests of `tests/dialogs.rs` still pass
- [X] T029 [P] [US2] In `src/ui/canvas/interaction.rs` draw the tool hint with `TextStyle::Body.resolve(ui.style())` instead of `FontId::proportional(13.0)`. Leave the zoom dependent fonts of `src/ui/canvas/symbols/mod.rs` unchanged (FR-009), and check by a UI test in `tests/theme.rs` that a component's designator text grows when the zoom grows
- [X] T030 [US2] Make T022 pass. Where a control is unreachable: in `src/ui/plot_pane/mod.rs` put the header in a vertical `ScrollArea` limited to half of the pane height (research R7), keeping the popups and menus of its controls working; in `src/ui/component_bar.rs` or `src/app.rs` widen the panel only if a group name or the heading does not fit. `all_items_are_visible_without_scrolling_at_1280_by_720` in `tests/component_panel.rs` must keep passing; if the larger text breaks it, reduce the vertical gaps between panel groups, not the text size
- [X] T031 [US2] Run `cargo test --all-features` and adapt tests in `tests/` whose positions or sizes changed with the text (for example `tests/signal_selector.rs`, `tests/plot_view.rs`, `tests/plot_cursors.rs`, `tests/plot_measure.rs`, `tests/dock_and_plot.rs`, `tests/plot_render.rs`) without changing what they check; no test may be disabled

**Checkpoint**: gates pass; quickstart scenarios 1 and 11 to 15.

---

## Phase 5: Polish

- [X] T032 [P] Update `README.md`: mention Noto Sans and its license (`assets/fonts/noto-sans/OFL.txt`) in **License**, add `assets/` to **Layout**, and link `specs/005-font-dialog-readability/` where the other specifications are listed
- [X] T033 Run every manual scenario of `specs/005-font-dialog-readability/quickstart.md`, including the font checksum, and record each result in `specs/005-font-dialog-readability/checklists/quickstart-results.md`; list scenarios that need a person at the screen, and the maintainer review (SC-006), as not run if they cannot be performed
- [X] T034 Run all gates, check the code against `specs/005-font-dialog-readability/contracts/ui.md` and `data-model.md`, and record the final result in `specs/005-font-dialog-readability/checklists/quickstart-results.md`

## Phase 6: Follow KDE's font sizes (US2, added after review)

**Goal**: on KDE the text sizes follow the desktop's font settings (FR-019).

**Independent Test**: start the application on KDE, change the general font size, start it again.

- [X] T035 [US2] Create `tests/desktop_fonts.rs` with failing integration tests of `platform::desktop_fonts::kde_font_sizes_with(env, read)`, using real files in a temporary directory, and add failing unit tests of `ui::theme::TextScale`: no result on other desktops; `XDG_CURRENT_DESKTOP` values `KDE` and `X-Foo:KDE`; the user file wins over system directories key by key; a missing key takes 10, 10 and 8 pt; point size times 4/3; pixel size when the point size is -1; malformed values ignored; `[$i]` markers; keys of other groups ignored; `TextScale` limits to 8..=32, derives the title as 4/3 of body and defaults to 13, 15, 15, 20
- [X] T036 [US2] Add to `tests/desktop_fonts.rs` failing tests of the application with an injected scale: the styles carry it; at 8 and at 32 points every dialog of `src/ui/dialogs.rs` stays inside 1280 × 820 and 640 × 420 with its action buttons inside it
- [X] T037 [US2] Create `src/platform/desktop_fonts.rs` (register it in `src/platform/mod.rs`) as research R9 describes, without `unwrap` and without a new dependency
- [X] T038 [US2] Add `TextScale` to `src/ui/theme.rs` and make `install` take it; add `RigelApp::with_text_scale` in `src/app.rs`; in `run` of `src/lib.rs` build the scale from `kde_font_sizes()`, else the default; in `src/ui/modal.rs` leave the action row room that follows the button text size. Makes T035 and T036 pass
- [X] T039 [US2] Update `README.md`: text sizes follow KDE's font settings
- [X] T040 [US2] Run all gates, check the sizes read on this machine and record the result in `specs/005-font-dialog-readability/checklists/quickstart-results.md`

---

## Dependencies & Execution Order

```text
Setup (T001)
  └─ Foundational (T002)
       └─ US1 (T003–T015)  ← MVP
            └─ US2 (T016–T031)
                 └─ Polish (T032–T034)
```

- **US1** depends only on the foundational phase.
- **US2** can be built without US1, but its checks in dialogs (T028) and the shared files
  (`dialogs.rs`, `param_dialog.rs`, `math_dialog.rs`, `interaction.rs`) make the order above the
  practical one.

### Within US1

- Tests: T003 beside T004; T004 → T005 → T006 → T007 (one test file).
- T008 first, then T009 → T010 → T011 (one file); T012, T013 and T014 beside them.
- T015 last.

### Within US2

- T016 → T017 → T018 → T019 → T020 → T021 → T022.
- Then T023 → T024, and beside them T025 to T029.
- T030 → T031.
- T023 comes before T030, as both change `src/ui/plot_pane/mod.rs`.

## Parallel Examples

```text
US1: T012 (parameter dialog), T013 (math dialog) and T014 (label prompt) after T008.
US2: T025 (plot axes), T026 (cursor labels), T027 (list sizes), T028 (fields), T029 (canvas hint).
US2: T016 (font files) can start while US1 is being finished.
Polish: T032 (README) beside T033.
```

## Implementation Strategy

1. **MVP**: Setup, Foundational and US1 (T001 to T015). Stop, run the gates and open each dialog.
2. Add the font (T016 to T019) and look at it before changing sizes.
3. Add the text scale and layout work (T020 to T031).
4. Finish with documentation and the manual scenarios.

Each checkpoint builds, passes the gates and can ship alone.
