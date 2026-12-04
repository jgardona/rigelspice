# Tasks: Bottom Panel with Simulation and Compiler Tabs

**Input**: [plan.md](plan.md), [spec.md](spec.md), [research.md](research.md), [data-model.md](data-model.md), [contracts/](contracts/), [quickstart.md](quickstart.md)

**Tests**: required by constitution Principle V. In each story, write the tests first and see them fail.

**Build memory**: run every cargo build and test with `-j 4`; uncapped runs have exhausted this machine's memory.

## Phase 1: Setup

- [X] T001 Set the workspace version to `0.5.2` in Cargo.toml and let `Cargo.lock` update

## Phase 2: Foundational (blocks all stories)

- [X] T002 [P] Add `bottom_open: bool` (default `true`) and `bottom_height: f32` (default `200.0`) to `Settings` in src/settings.rs; update the exact-text serialization tests there and test that settings saved without these fields load with the defaults
- [X] T003 [P] Create src/ui/bottom_panel.rs and export it in src/ui/mod.rs: `BottomTab { Simulation (default), Compiler }`, a `BottomPanel` state holding the selected tab, and `show(ui, &mut Settings, &mut BottomPanel, view) -> Vec<Command>` drawing an expanded panel (`Panel::bottom`, resizable, height `bottom_height`, at least 120 and at most 60% of the free height, written back each frame) with a tab strip along its bottom edge; draw nothing but the tab strip when `bottom_open` is false (separate fixed-height panel id, research R5)
- [X] T004 In src/app.rs add the `BottomPanel` field and call `bottom_panel::show` right after the status bar and before the component bar and plot pane, extending `commands` with its result
- [X] T005 In tests/common/mod.rs make the existing fixtures start with `bottom_open: false` and add `fixture_with_bottom_panel()` that starts it open; fix any other test that builds `Settings` itself and fails because the canvas shrank, without weakening assertions

**Checkpoint**: `cargo test --all-features` passes apart from the manual screenshot comparison, handled in Phase 7

## Phase 3: User Story 1 - Run a simulation and read what happened (P1, MVP)

**Goal**: Simulate button, status line and live log in the panel, replacing the log window.

**Independent test**: open an example circuit, press Simulate, read status and log in the panel.

- [X] T006 [P] [US1] In crates/rigelspice-core/src/sim/ngspice.rs add unit tests for the output splitter: `\n` and `\r\n` end a line; text ended by a lone `\r` is progress, not a line; an `Error` message after progress text is detected by `LogLine::is_error`; a final line without a newline is kept; `\r\n` split across two reads still ends one line; invalid UTF-8 is replaced
- [X] T007 [P] [US1] In crates/rigelspice-core/tests/ngspice_e2e.rs add a test that a long transient run yields lines and progress from `read_output` while still `Running`, never returns a line twice, and that the final `RunOutput::log` holds no progress text
- [X] T008 [P] [US1] Create tests/bottom_panel.rs with US1 cases: idle text "No simulation has run yet"; clicking Simulate starts exactly one run; check warnings raise the same dialog as F5; succeeded and failed status text; log lines visible, with no dialog opened on failure; netlist generation error and start error set the status to failed with the reason and show no stale log; a new run clears the old log; live lines and progress appear while running; Show Output Log and a run start open a retracted panel on Simulation; **Copy log** puts the whole log on the clipboard
- [X] T009 [US1] In crates/rigelspice-core/src/sim/mod.rs add `LogUpdate { lines: Vec<LogLine>, progress: Option<String> }` (Debug, Clone, Default, PartialEq, Eq) and `fn read_output(&mut self) -> LogUpdate` on `RunHandle` with a default returning `LogUpdate::default()`, documented per contracts/run-output.md
- [X] T010 [US1] In crates/rigelspice-core/src/sim/ngspice.rs replace the `split(b'\n')` reader with the incremental splitter of T006 (do not wait for a newline to publish progress), keep the latest progress in shared state, and implement `NgspiceRun::read_output` with a cursor into the shared log (safe after the supervisor takes the log)
- [X] T011 [US1] Extend `FakeRun`/`FakeSimulator` in tests/common/mod.rs so a test can queue `LogUpdate`s returned by `read_output`
- [X] T012 [P] [US1] In src/ui/icons.rs add painter-drawn icons: gear, square, and status marks busy, check, cross and square, taking the color from the caller (research R6)
- [X] T013 [US1] In src/app.rs: add live log and progress fields; drain `read_output` in `poll_run`; clear live log and `last_output` when a run starts or cannot start; set `RunState::Failed` also on netlist generation errors (keeping the error dialog); on run start or start failure set `bottom_open = true` and select Simulation; stop opening the log window on failure; make `Command::ShowLog` open the panel on Simulation
- [X] T014 [US1] In src/ui/bottom_panel.rs build the Simulation tab: toolbar with **Simulate** (gear icon and label, returns `Command::Run`, disabled while running); status line with mark and text per contracts/bottom-panel.md, plus progress while running; log with `ScrollArea::show_rows`, `stick_to_bottom`, selectable non-wrapping monospace rows, error lines red and bold, other stderr lines in the warning color, and a context menu **Copy log**. Show the live log while running, otherwise `last_output.log`
- [X] T015 [US1] Remove `Dialog::Log` and `output_log` from src/ui/dialogs.rs (move the line coloring to src/ui/bottom_panel.rs); update `failure_opens_the_output_log` in tests/simulate.rs to expect the panel, replace the log-dialog size test in tests/dialogs.rs with a panel log check, and drop the `Dialog::Log` entry in tests/desktop_fonts.rs

**Checkpoint**: US1 works on its own

## Phase 4: User Story 2 - Stop a running simulation (P2)

**Goal**: Stop button.

**Independent test**: start a long run, press Stop, then start another.

- [X] T016 [US2] Add to tests/bottom_panel.rs: Simulate enabled and Stop disabled when idle, the reverse while running; clicking Stop cancels, shows "Simulation stopped", keeps the lines already received and the last successful results; a run that finishes as Stop is pressed shows one final state
- [X] T017 [US2] In src/ui/bottom_panel.rs add **Stop** (square icon and label, returns `Command::Stop`, enabled only while running)
- [X] T018 [US2] In src/app.rs keep the already received lines visible when a stopped run's `RunOutput::log` is shorter than the live log (drain `read_output` before dropping the handle). Done by the port contract instead: `RunOutput::log` is always complete, so no app change was needed; the fake simulator follows it

## Phase 5: User Story 3 - Retract and restore the panel (P3)

**Goal**: collapse, expand, resize, remember.

**Independent test**: retract, expand, resize, restart.

- [X] T019 [US3] Add to tests/bottom_panel.rs: chevron and a click on the selected tab retract; retracted shows only the tab strip and the canvas grows; a tab click expands on that tab at the previous height; dragging the upper edge changes `bottom_height`; the 120 and 60% limits hold; settings round-trip restores state; in a 640×480 window with the plot docked at the bottom, panel, plot and canvas do not overlap and the panel can be retracted
- [X] T020 [US3] In src/ui/bottom_panel.rs add the chevron button at the right of the tab strip (with an accessible label), the tab click behavior of contracts/bottom-panel.md, and a chevron icon in src/ui/icons.rs

## Phase 6: User Story 4 - Compiler tab (P4)

**Goal**: placeholder tab.

**Independent test**: switch to Compiler and back.

- [X] T021 [US4] Add to tests/bottom_panel.rs: Compiler shows "The compiler is not available yet." and no Simulate or Stop; returning shows the same status and log; starting a run with F5 switches back to Simulation
- [X] T022 [US4] In src/ui/bottom_panel.rs draw the Compiler tab content

## Phase 7: Manual and Visual Identity

- [X] T023 Update docs/manual/simulation.md (panel, buttons, live log, progress, Copy log, retracting; replace "The output log" text but keep the `#the-output-log` anchor, which docs/manual/troubleshooting.md links to), docs/manual/interface.md (window layout) and docs/manual/getting-started.md, and set the version statement in docs/manual/README.md to 0.5.2
- [X] T024 In tests/manual_screenshots.rs replace the `output-log` dialog scene with a panel scene, add a retracted/Compiler illustration if the text needs it, regenerate with `RIGELSPICE_UPDATE_ASSETS=1 cargo test -j 4 --features render-tests --test manual_screenshots`, and review every changed image in docs/manual/images/
- [X] T025 [P] Review assets/identity/ icon and thumbnail against the feature and record the outcome in specs/020-bottom-panel/plan.md (expected: no change; if the thumbnail does change, tell the maintainer)

## Phase 8: Polish

- [X] T026 [P] Create tests/bottom_panel_performance.rs, following tests/about_performance.rs (`assert_60_fps`, ignored in debug with the reason): scroll, resize, switch tabs and append live lines with a 100,000-line log including very long lines
- [ ] T027 Run `cargo fmt --all --check`, `cargo clippy -j 4 --all-targets --all-features -- -D warnings`, `cargo test -j 4 --all-features` and `cargo test -j 4 --release --workspace --all-features -- --include-ignored`; fix failures. Open: fmt, clippy and debug tests pass; in release only `measuring_a_million_points_is_fast` fails (about 40 ms against 30 ms), as it does without this feature
- [ ] T028 Run the manual checks in specs/020-bottom-panel/quickstart.md and report which were verified. Open: not run by hand

## Dependencies

Setup → Foundational → US1 → US2, US3, US4 → Manual/Identity → Polish.

US2, US3 and US4 are independent of each other but all edit src/ui/bottom_panel.rs and
tests/bottom_panel.rs, so do them one at a time.

## Parallel Opportunities

- T002 and T003
- T006, T007, T008 and T012 (different files)
- T025 and T026

## Implementation Strategy

MVP is Phases 1–3: the panel with Simulate, status and live log. Stop stays available from the
menu until US2. Then add US2, US3 and US4 in order, and finish with the manual and gates. Commit
only when asked, and only with all gates passing.
