---
description: "Task list for the user manual and visual identity"
---

# Tasks: User Manual and Visual Identity

**Input**: Design documents from `specs/006-user-manual-identity/`

**Prerequisites**: [plan.md](plan.md), [spec.md](spec.md), [research.md](research.md),
[data-model.md](data-model.md), [contracts/](contracts/), [quickstart.md](quickstart.md)

**Tests**: included; constitution Principle V requires them. Write each story's tests first and
see them fail.

**Rules for every task**: English only; Rust only for code (no shell or Python scripts in the
repository); document every public item; no `unwrap`, `expect` or `panic!` in library code except
documented internal invariants. Increment the patch version in `Cargo.toml` in every commit.

## Phase 1: Setup

- [X] T001 In `Cargo.toml`: add `repository = "https://github.com/jgardona/rigelspice"` to `[workspace.package]` and `repository.workspace = true` to `[package]`; add dependency `webbrowser = "1.2"` (comment: MIT OR Apache-2.0, already built through egui); add dev-dependencies `resvg = { version = "0.50", default-features = false, features = ["text"] }` (comment: Apache-2.0 OR MIT) and `pulldown-cmark = { version = "0.13", default-features = false }` (comment: MIT); set the workspace version to `0.2.6`; update `Cargo.lock` with `cargo build`

---

## Phase 2: Foundational

- [X] T002 Create `tests/common/assets.rs` with `pub fn update_requested() -> bool` (true only when `RIGELSPICE_UPDATE_ASSETS=1`) and `pub fn repo_path(relative: &str) -> PathBuf` (joined to `CARGO_MANIFEST_DIR`); test binaries include it with `#[path = "common/assets.rs"] mod assets;`, so it must not depend on the rest of `tests/common`

**Checkpoint**: user stories can start.

---

## Phase 3: User Story 1 - Learn RigelSpice from an illustrated manual (Priority: P1) 🎯 MVP

**Goal**: an illustrated manual in `docs/manual/`, covering features 001–005 and the new **Help**
menu, reachable from the application and the repository.

**Independent Test**: `cargo test --all-features` passes, `F1` opens the manual address, and a new
user completes the walkthrough from the manual alone (quickstart V1–V3).

### Tests for User Story 1

- [X] T003 [US1] Add `FakeBrowser` to `tests/common/mod.rs`: implements `rigelspice::platform::web_browser::WebBrowser`, records every address in `Arc<Mutex<Vec<String>>>`, and fails with a settable reason; add it to `Fixture` as field `browser` and inject it in `build()` with `RigelApp::with_web_browser`
- [X] T004 [US1] Create `tests/help.rs` for [contracts/ui.md](contracts/ui.md): **Help → User Manual** and `F1` (also with a text field focused) each open `https://github.com/jgardona/rigelspice/blob/master/docs/manual/README.md` once; `F1` does nothing while a modal dialog is open; success puts `Opening the user manual: <address>` in `status_text()`; failure shows `Dialog::ManualAddress` with the reason and address; **Copy address** emits a copy-text output with the exact address and keeps the dialog; **OK** and Escape close it; the **Help** menu shows `RigelSpice <CARGO_PKG_VERSION>`
- [X] T005 [P] [US1] Create `tests/manual.rs` implementing rules 1–11 of [contracts/manual.md](contracts/manual.md), one `#[test]` per rule, each failure naming the file and the target: parse pages of `docs/manual/` with `pulldown-cmark`; GitHub anchors are the heading text lowercased, punctuation other than `-` and `_` removed, spaces turned into `-`, repeats suffixed `-1`, `-2`; rule 7 uses `PanelGroup::ALL`, `items()` and `PanelItem::name()`; rule 8 uses `menu::shortcut_texts()` and `PanelItem::shortcut()`; rule 10 loads each `docs/manual/examples/*.cir` with `rigelspice_core::document::io::load` and requires no warnings

### Help menu

- [X] T006 [P] [US1] Create `src/platform/web_browser.rs` and declare it in `src/platform/mod.rs`: trait `WebBrowser { fn open(&mut self, url: &str) -> Result<(), BrowserError>; }`; error type `BrowserError` holding the reason, implementing `Display` and `std::error::Error`; `SystemBrowser` calling `webbrowser::open`; `UnavailableBrowser` (default) always failing with "no web browser is available"; unit test for `UnavailableBrowser` and the error text
- [X] T007 [P] [US1] Create `src/identity.rs`, declared as `pub mod identity` in `src/lib.rs`, with `pub fn manual_url() -> String` returning `concat!(env!("CARGO_PKG_REPOSITORY"), "/blob/master/docs/manual/README.md")`, and a unit test of the exact address
- [X] T008 [P] [US1] In `src/ui/menu.rs`: add `Command::UserManual`; add `(sc(NONE, Key::F1), Command::UserManual)` to `GLOBAL`; add a **Help** menu after **Simulation** with **User Manual** (shortcut text `F1`) and a disabled text `RigelSpice <env!("CARGO_PKG_VERSION")>`; add `pub fn shortcut_texts() -> Vec<String>` formatting every `GLOBAL` and `SCHEMATIC` shortcut as the menus write them (for example `Ctrl+Shift+S`, `F5`, `Shift+F5`, `Delete`, `R`), without duplicates
- [X] T009 [US1] In `src/ui/dialogs.rs`: add `Dialog::ManualAddress { url: String, reason: String }` (area kind `manual_address`), shown with the short dialog frame of `src/ui/modal.rs` at width `SIZE`, title **Cannot open the user manual**, the reason, the address as selectable monospace text, buttons **Copy address** (`ctx.copy_text`, dialog stays) and **OK**; Escape closes it too, which this dialog handles itself (depends on T006)
- [X] T010 [US1] In `src/app.rs`: add field `web_browser: Box<dyn WebBrowser>` defaulting to `UnavailableBrowser`, builder `#[must_use] pub fn with_web_browser(..)`, and handle `Command::UserManual`: call `open(&identity::manual_url())`; on success set `status_message` to `Opening the user manual: <address>`; on failure set `dialog` to `Dialog::ManualAddress` (depends on T007–T009)
- [X] T011 [US1] In `src/lib.rs` `run()`: inject `Box::new(SystemBrowser)` with `with_web_browser`; run `cargo test --test help` and the existing UI tests until they pass (depends on T010)

### Example circuits and screenshots

- [X] T012 [US1] Create `tests/common/examples.rs` (self-contained, included with `#[path]`) that builds three documents with `rigelspice_core::schematic::edit` and saves them with `rigelspice_core::document::io::save`: `rc-lowpass.cir` (AC/sine source 1 V 1 kHz with AC magnitude 1, node `in`; R 1k; C 159n; node `out`; ground; text block `.tran 10u 5m` and `.ac dec 50 10 100k`); `rectifier.cir` (sine 10 V 50 Hz, diode, 1k load in parallel with 100u, `.tran 100u 100m`); `amplifier.cir` (ideal op-amp inverting amplifier, 1k input and 10k feedback resistors, sine 0.1 V 1 kHz, a voltage-controlled source of gain 0.5 feeding a second load from the output, `.tran 10u 5m`). Wires must connect so that `check` reports no warning
- [X] T013 [US1] Create `tests/manual_screenshots.rs` (`#![cfg(feature = "render-tests")]`) with the framework: documented setup of research R2 (1000 × 700 points, 1 pixel per point, dark theme, default text sizes, `wgpu` harness, real `NgspiceSimulator`, fake file dialogs and browser); a `Scene { name, setup, required_labels, region }` runner that waits for a simulation with a 30 s timeout, asserts the required labels, crops to `region`, asserts width ≤ 1000 and writes `docs/manual/images/<name>.png` with the `png` crate only when `update_requested()`; a test that writes the examples of T012 when update is requested and otherwise asserts the committed files equal the built ones; a test that simulates each committed example successfully and checks the RC cutoff is 1000.97 Hz within 1% (analytic: 1/(2π·1 kΩ·159 nF))
- [X] T014 [US1] Run `RIGELSPICE_UPDATE_ASSETS=1 cargo test --features render-tests --test manual_screenshots` to write `docs/manual/examples/*.cir` (depends on T012, T013)
- [X] T015 [US1] In `tests/manual_screenshots.rs` add the schematic scenes: `main-window`, `walkthrough-place`, `walkthrough-wired`, `walkthrough-values`, `editing-selection`, `editing-wire`, `component-panel`, `param-dialog`, `sources`, `semiconductors`, `controlled`, `text-block` (symbol scenes show every component of their group placed on the canvas)
- [X] T016 [US1] In `tests/manual_screenshots.rs` add the application scenes: `settings-dialog`, `help-menu`, `manual-address`, `file-menu`, `import-report` (from a netlist in `crates/rigelspice-core/tests/data/import/`), `run-warnings`, `netlist-view`, `output-log`, `simulator-missing` (settings point to a path that does not exist); no scene may show a path or user name of the machine
- [X] T017 [US1] In `tests/manual_screenshots.rs` add the plot scenes: `walkthrough-plot`, `walkthrough-measure` (cutoff frequency readout of the AC result), `plot-pane`, `signal-list`, `stacked-plots`, `ac-plot`, `cursors`, `measure-panel`, `math-dialog`, `spectrum`, `export-controls`; then run the update command of T014 and look at every image: subject visible, text legible, nothing clipped

### Manual pages

Each page follows [contracts/manual.md](contracts/manual.md) and uses the images listed for it in
[data-model.md](data-model.md). Verify every statement against the named source files and the
running application; do not describe behavior that is not there.

- [X] T018 [P] [US1] Write `docs/manual/README.md`: what RigelSpice is, the line `Describes RigelSpice 0.2.6` (set to the version of `Cargo.toml`), a table of contents linking all 14 topic pages, and the image `main-window`
- [X] T019 [P] [US1] Write `docs/manual/getting-started.md`: prerequisites (Rust 1.95 or later, ngspice, Linux Wayland or X11 with xdg-desktop-portal, graphics), getting the source, `cargo run --release`, `cargo install --path .`, how ngspice is found and **Simulation → Settings…**, opening the example circuits
- [X] T020 [P] [US1] Write `docs/manual/first-circuit.md`: from an empty canvas, build the RC low-pass of `examples/rc-lowpass.cir` step by step (place, wire, label `in` and `out`, set values, add the commands, run, read the plot) and measure the cutoff frequency near 1 kHz; define each SPICE term on first use; link the example file
- [X] T021 [P] [US1] Write `docs/manual/interface.md`: window areas, the four menus, the status bar, **Help → User Manual** and the failure dialog, comparing the installed version with the manual's, and text sizes (bundled Noto Sans; KDE font sizes read at start)
- [X] T022 [P] [US1] Write `docs/manual/editing.md`: selecting, rubber band, placing, dragging, wiring, node labels, rotate, mirror, delete, undo, redo, clipboard, pan, zoom, fit; source `src/ui/canvas/interaction.rs`
- [X] T023 [P] [US1] Write `docs/manual/components.md`: the component panel and its five groups, every panel item by its exact name with its ngspice parameters, the parameter popup, parameter names and `{…}` expressions, built-in and external models, the linear ideal op-amp; sources `crates/rigelspice-core/src/schematic/component/` and `src/ui/param_dialog.rs`
- [X] T024 [P] [US1] Write `docs/manual/text-blocks.md`: `.param`, `.tran`, `.ac`, `.dc`, `.op`, `.model`, `.include`, `.control` and other directives, how to create and edit a block, with one example per directive
- [X] T025 [P] [US1] Write `docs/manual/files.md`: new, open, save, save as, unsaved changes, `*@rigel` comment lines, running saved files with `ngspice -b`, importing hand-written netlists and the import report, version compatibility; source `crates/rigelspice-core/src/document/`
- [X] T026 [P] [US1] Write `docs/manual/simulation.md`: run, stop, pre-run warnings, show netlist, output log, failed runs, settings; sources `src/app.rs` and `crates/rigelspice-core/src/check.rs`
- [X] T027 [P] [US1] Write `docs/manual/plot-pane.md`: show, hide and dock, the signal list (filter, groups, **Show listed**, **Hide all**, **Only**), trace colors, AC dB and phase, one or stacked plots, zoom and pan per axis, samples and no smoothing; sources `src/ui/plot_pane/`
- [X] T028 [P] [US1] Write `docs/manual/measurements.md`: X and Y cursors, differences and slopes, snapping, pointer readout, every measurement with its definition and the range it applies to; sources `src/ui/plot_pane/cursors.rs`, `src/ui/plot_pane/measurements.rs`, `crates/rigelspice-core/src/measure/`
- [X] T029 [P] [US1] Write `docs/manual/math-and-spectrum.md`: math signal syntax (`+ - * /`, parentheses, `abs`, SPICE suffixes) with examples, spectrum, windows, dB, the resampling limit; sources `crates/rigelspice-core/src/signal/math.rs` and `crates/rigelspice-core/src/spectrum.rs`
- [X] T030 [P] [US1] Write `docs/manual/export.md`: CSV with every sample and PNG image, what each contains; source `src/ui/plot_pane/export.rs` and `src/app/export.rs`
- [X] T031 [P] [US1] Write `docs/manual/shortcuts.md`: tables of every menu shortcut, panel shortcut and pointer or keyboard gesture, including when schematic shortcuts are ignored; sources `src/ui/menu.rs`, `src/ui/canvas/interaction.rs`, `src/ui/plot_pane/gestures.rs`, `src/ui/plot_pane/cursors.rs`, `src/ui/plot_pane/spectrum_plot.rs`
- [X] T032 [P] [US1] Write `docs/manual/troubleshooting.md`: simulator not found, simulation fails (with common ngspice messages and fixes), file dialogs not opening, manual not opening, and every known limit listed in `README.md`
- [X] T033 [US1] In `README.md`: add a **User manual** section near the top linking `docs/manual/README.md`, and mention the **Help** menu (FR-008)
- [X] T034 [US1] Run `cargo test --all-features` and fix pages, images or code until `tests/manual.rs`, `tests/help.rs` and `tests/manual_screenshots.rs` pass and `git status` shows no file changed by the run

**Checkpoint**: the manual and **Help** menu are complete and can be accepted alone.

---

## Phase 4: User Story 2 - Recognize the application by its icon (Priority: P2)

**Goal**: an Orion and Rigel icon shown by the running application and its menu entry.

**Independent Test**: quickstart V4.

### Tests for User Story 2

- [ ] T035 [US2] Create `tests/identity.rs` (includes `common/assets.rs`): render `assets/identity/icon-small.svg` to `icons/rigelspice-16.png` and `-32.png`, and `icon.svg` to `-48`, `-128`, `-256`, `-512`, with `resvg` and only `assets/fonts/noto-sans/NotoSans-Regular.ttf` loaded; write them when `update_requested()`, otherwise compare decoded pixels with a per-channel tolerance of 2; check the star rules of [data-model.md](data-model.md) on `icon.svg` (all eight ids; `star-rigel` has the largest bounding box, is right of and below the belt; `star-betelgeuse` is left of and above it) and that `icon-small.svg` has `star-rigel`, `star-mintaka`, `star-alnilam`, `star-alnitak`; check that `assets/linux/<APP_ID>.desktop` exists with the keys of [contracts/assets.md](contracts/assets.md) and that `identity::viewport()` carries `app_id` `rigelspice` and a 256 × 256 icon

### Implementation for User Story 2

- [X] T036 [P] [US2] Draw `assets/identity/icon.svg` (viewBox `0 0 512 512`): rounded tile `#0B1026` with a thin light rim; the eight stars at the positions of [data-model.md](data-model.md) scaled into the tile with margin, each with its id; constellation lines drawn as circuit wires with node dots, one carrying a resistor zigzag; a waveform in `#06D264` leaving Rigel; Rigel largest, `#BFE3FF` with glow; Betelgeuse `#FFB066`; original work, SPDX comment `GPL-3.0-or-later`
- [X] T037 [P] [US2] Draw `assets/identity/icon-small.svg` (same viewBox, tile and colors): only Rigel with glow, the three belt stars with their ids, and a thick waveform, shapes large enough to read at 16 px
- [ ] T038 [US2] Run `RIGELSPICE_UPDATE_ASSETS=1 cargo test --test identity` to write the PNGs, then show them to the maintainer on light and dark backgrounds and apply the requested changes until approved (depends on T035–T037)
- [ ] T039 [US2] In `src/identity.rs`: add `pub const APP_ID: &str = "rigelspice"`; `pub fn app_icon() -> egui::IconData` decoding `include_bytes!("../assets/identity/icons/rigelspice-256.png")` with `eframe::icon_data::from_png_bytes` (`expect` documented as an internal invariant, covered by a unit test); `pub fn viewport() -> egui::ViewportBuilder` with title `RigelSpice`, app id, icon, inner size 1280 × 820 and minimum 640 × 420; use it in `run()` of `src/lib.rs`, keeping `run_native("RigelSpice", ..)` so settings stay in `~/.local/share/rigelspice` (depends on T038)
- [X] T040 [P] [US2] Create `assets/linux/rigelspice.desktop` with exactly the content in [contracts/assets.md](contracts/assets.md)
- [X] T041 [P] [US2] Write `assets/identity/README.md`: theme, colors, files, original work under GPL-3.0-or-later, star positions from catalogue coordinates, the regeneration command (FR-017, FR-018)
- [ ] T042 [US2] In `docs/manual/getting-started.md` add the icon image (`../../assets/identity/icons/rigelspice-128.png`, with alternative text) and **Add RigelSpice to the application menu** with these install commands: `cargo install --path .`; `for n in 16 32 48 128 256 512; do install -Dm644 assets/identity/icons/rigelspice-$n.png ~/.local/share/icons/hicolor/${n}x${n}/apps/rigelspice.png; done`; `install -Dm644 assets/identity/icon.svg ~/.local/share/icons/hicolor/scalable/apps/rigelspice.svg`; `mkdir -p ~/.local/share/applications`; `sed "s|^Exec=rigelspice$|Exec=$HOME/.cargo/bin/rigelspice|" assets/linux/rigelspice.desktop > ~/.local/share/applications/rigelspice.desktop`; and removal commands deleting exactly those files. State that on Wayland the taskbar icon needs this entry, and add that problem to `docs/manual/troubleshooting.md` (depends on T038, T040)

**Checkpoint**: the application shows its identity.

---

## Phase 5: User Story 4 - Keep everything current with each feature (Priority: P2)

**Goal**: a repeatable routine that later features follow.

**Independent Test**: quickstart V6.

- [X] T043 [P] [US4] Write `docs/maintaining.md`: the acceptance gate (manual updated; icon and thumbnail reviewed and changed only when inaccurate or incomplete; outcome recorded in the plan); how to add or change a page, a scene in `tests/manual_screenshots.rs` and an example; the documented screenshot setup; both regeneration commands; reviewing image diffs; updating the version statement; removing outdated text and images; publishing a changed thumbnail in **Settings → General → Social preview** and telling the maintainer
- [X] T044 [P] [US4] In `.specify/templates/tasks-template.md` add before the polish phase a section `## Manual and Visual Identity (required for every feature)` with sample tasks: update manual pages and screenshot scenes and the version statement (or record that nothing user-visible changed); review icon and thumbnail and record the outcome in `plan.md`; report a changed thumbnail to the maintainer; link `docs/maintaining.md`. State that it MUST stay in generated task lists
- [ ] T045 [US4] Verify the safeguards and restore the files afterwards: removing one component name from `docs/manual/components.md`, one shortcut from `shortcuts.md`, or one image makes `cargo test --test manual` fail with the file named; changing a color in `assets/identity/icon.svg` makes `cargo test --test identity` fail (depends on US1 and US2)

**Checkpoint**: the routine is in place.

---

## Phase 6: User Story 3 - Recognize the project on GitHub (Priority: P3)

**Goal**: a thumbnail in the icon's theme for the social preview and the repository front page.

**Independent Test**: quickstart V5.

### Tests for User Story 3

- [ ] T046 [US3] Extend `tests/identity.rs`: render `assets/identity/thumbnail.svg` to `thumbnail.png` (write or compare as for icons); require 1280 × 640 and fewer than 1,000,000 bytes; require the group `essential` to lie within x 40–1240 and y 40–600 and to contain a text `RigelSpice`; apply the star rules of [data-model.md](data-model.md)

### Implementation for User Story 3

- [ ] T047 [US3] Draw `assets/identity/thumbnail.svg` (1280 × 640): background `#0B1026`; group `essential` holding `RigelSpice` in Noto Sans at 120 px, the line `Schematic editor and simulator frontend for ngspice` at 40 px (on two lines if needed), and the constellation with ids, wires and `#06D264` waveform in the style of `icon.svg`; original work, SPDX comment `GPL-3.0-or-later`
- [ ] T048 [US3] Run `RIGELSPICE_UPDATE_ASSETS=1 cargo test --test identity`, check the image also at 320 px wide, show both to the maintainer and apply changes until approved (depends on T046, T047)
- [ ] T049 [US3] In `README.md` show `assets/identity/thumbnail.png` below the title with alternative text, and correct the **Layout** section: `assets/` holds compiled-in files and artwork, `docs/` holds the manual and the maintenance guide (depends on T048)
- [ ] T050 [US3] Add the thumbnail files and the publishing steps of [contracts/assets.md](contracts/assets.md) to `assets/identity/README.md` (FR-016)

**Checkpoint**: all stories are complete.

---

## Phase 7: Polish & Cross-Cutting Concerns

- [ ] T051 In `README.md`: add the **Help** menu and manual to **Features**, add this feature's directory to the specification list, and note under the test commands the two `RIGELSPICE_UPDATE_ASSETS=1` commands
- [ ] T052 Remove the Sync Impact Report comment at the top of `.specify/memory/constitution.md`
- [ ] T053 Set the version statement of `docs/manual/README.md` to the version of `Cargo.toml`, then run `cargo fmt --all --check`, `cargo clippy --all-targets --all-features -- -D warnings` and `cargo test --all-features`; all pass and `git status` shows no file changed by the tests
- [ ] T054 Run the scenarios of `specs/006-user-manual-identity/quickstart.md`; report to the maintainer which passed, and hand over those that need a person or a publication (V1 with a new user, V2 on GitHub, V4 on the desktop, V5 upload of `assets/identity/thumbnail.png`)

---

## Dependencies & Execution Order

```text
T001 → T002 → US1 (MVP) → US2 → US4 → US3 → Polish
```

- **US1** needs only setup and the foundation.
- **US2** needs T001, T002 and `src/identity.rs` (T007); its manual text (T042) needs the US1 pages.
- **US4** verification (T045) needs US1 and US2; T043 and T044 can start any time.
- **US3** needs the theme and `tests/identity.rs` of US2.

Within US1: tests (T003–T005) → Help menu (T006–T011) → examples and screenshots (T012–T017) →
pages (T018–T032) → T033, T034. T003 and T004 compile only after T006 and T010.

`tests/common/examples.rs` is written before `tests/manual_screenshots.rs` can run, and the scene
tasks T015–T017 share one file, so they run in order.

## Parallel Opportunities

- US1: T005 beside T003; T006, T007, T008; the fifteen pages T018–T032 once the images exist.
- US2: T036 and T037; T040 and T041.
- US4: T043 and T044.

```text
# after T017:
Task: "Write docs/manual/components.md"      (T023)
Task: "Write docs/manual/plot-pane.md"       (T027)
Task: "Write docs/manual/measurements.md"    (T028)
```

## Implementation Strategy

1. **MVP**: Setup, Foundation and US1. Validate with quickstart V1–V3; it can be merged alone.
2. Add US2, then validate V4.
3. Add US4, then validate V6.
4. Add US3, then validate V5.
5. Polish.

Stop for the maintainer's approval at T038 and T048. Commit only when the maintainer asks.
