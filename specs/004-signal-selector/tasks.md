---

description: "Task list for the plot pane signal selector"
---

# Tasks: Plot Pane Signal Selector

**Input**: Design documents in `specs/004-signal-selector/`

**Prerequisites**: [plan.md](plan.md), [spec.md](spec.md), [research.md](research.md),
[data-model.md](data-model.md), [contracts/ui.md](contracts/ui.md),
[contracts/trace-colors.md](contracts/trace-colors.md), [quickstart.md](quickstart.md)

**Tests**: required. Constitution V demands automated tests with every behavior change, and a
failing regression test for every bug fix. In each phase, write the test tasks first and confirm
they fail (a missing item that stops compilation counts as failing).

**Organization**: tasks are grouped by user story. Setup, the foundational phase and the polish
phase carry no story label.

## Format: `[ID] [P?] [Story?] Description`

- **[P]**: touches different files from the other open tasks of its group and depends on none of them
- **[US1]–[US3]**: user story from [spec.md](spec.md)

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
- Signal names are compared ignoring ASCII case everywhere.

---

## Phase 1: Setup

**Purpose**: a known baseline

- [X] T001 Confirm the working branch is `feature/use_list_for_nodes`, run all gates before changing code, and record the baseline result, with any failure, in the new file `specs/004-signal-selector/checklists/quickstart-results.md`

---

## Phase 2: Foundational (blocks every user story)

**Purpose**: the displayed signals and their color slots live in one core type
(research R4, R5; data-model "Core: `signal/selection.rs`"). The header keeps its check boxes in
this phase and nothing changes for the user.

- [X] T002 Create `crates/rigelspice-core/src/signal/selection.rs` with failing tests and register `pub mod selection;` in `crates/rigelspice-core/src/signal/mod.rs`. Cover: `show` gives slots 0, 1, 2 …; `show` of a present name (also in another case) changes nothing; `hide` frees the slot and the next `show` takes the lowest free one; the others keep their slots after any `hide`, `show`, `rename` and `retain`; the 11th entry gets slot 0, the 12th slot 1; after hiding the only user of slot 4 among more than 10 entries the next entry gets slot 4 (fewest users, lowest among equals); `show_all` assigns in the given order; `only` keeps the slot of a displayed signal and gives a hidden one slot 0; `clear`; `retain`; `rename` keeps the slot and does nothing for an absent name; a fixed sequence of at least 200 show and hide steps over 20 names with never more than 10 displayed never repeats a slot (SC-006); `names()` yields display order; collecting from an iterator behaves as `show_all`
- [X] T003 Implement in `crates/rigelspice-core/src/signal/selection.rs`: `ColorSlot` ("An index into a trace palette. Value: `0..ColorSlot::COUNT`, with `COUNT = 10`. No other value can be built."; with `index()`), and `Selection` (private list of name and `ColorSlot`, "one per displayed signal", `Clone`, `Debug`, `Default`, `PartialEq`, `Eq`, `FromIterator<S: Into<String>>`) with `contains`, `slot`, `names`, `len`, `is_empty`, `show`, `show_all`, `hide`, `only`, `clear`, `retain`, `rename`. Invariants: "No two entries have names that are equal ignoring ASCII case"; "a new entry takes the slot with the fewest users, the lowest among equals"; "An entry's slot never changes while the entry exists". Makes T002 pass
- [X] T004 Replace `PlotView::selected: Vec<String>` by `Selection` in `src/ui/plot_pane/view.rs` (`on_new_results` uses `retain`, then `show`s the first voltage, or the first vector, when empty), `src/ui/plot_pane/mod.rs` (check boxes use `contains`, `show`, `hide`), `src/ui/plot_pane/traces.rs` (`TraceKey` holds a `Selection`), `src/ui/plot_pane/export.rs` (`contains`) and `src/ui/plot_pane/math.rs` (`save_math` shows, `remove_math` hides, `rename_signal` calls `rename` with the bare old and new names). Update the unit tests that use the field in those files and in `src/ui/plot_pane/fixtures.rs`, `src/ui/plot_pane/axes.rs` (rebuild from reversed names where it calls `reverse()`) and `src/ui/plot_pane/measurements.rs`; compare with `selected.names().collect::<Vec<_>>()`
- [X] T005 Adapt the integration tests to the new type without changing what they check: `tests/dock_and_plot.rs` (comparisons use `names()`), `tests/plot_view.rs` (assignments collect an array into a `Selection`, `iter().any` becomes `contains`) and `tests/plot_perf.rs`

**Checkpoint**: gates pass; the application behaves as before.

---

## Phase 3: User Story 1 - Choose signals from a list instead of the header (P1) 🎯 MVP

**Goal**: one **Signals** button with a scrollable list replaces the check boxes; traces use the new
palettes (FR-001 to FR-005, FR-013 to FR-019).

**Independent Test**: simulate 7 and 100 signals: same header height; show and hide signals in the
list; displayed signals have distinct colors.

### Tests (write first)

- [X] T006 [US1] Add to `tests/common/mod.rs`: `open_signals(f)`, which clicks the node whose label starts with `Signals ` and runs 3 frames; and `signal_row(f, name)`, the `CheckBox` labeled `name` under the button in the accessibility tree (the plot legend uses the same names); and `toggle_signal(f, name)`, which opens the list, activates that check box and presses `Escape`. The module already allows dead code, as test files share it
- [X] T007 [US1] Create `tests/signal_selector.rs` with failing tests for spec US1 scenarios 1 to 7: the header has the button `Signals 1/3` for `tran_results()` and no check box `i(v1)` while the list is closed; opening lists every result and math signal with matching check states, `<name> (unavailable)` for a math signal without its sources; checking two entries in a row adds traces and leaves the list open; outside click, `Escape` and the button each close it and keep the choice; `Escape` returns focus to the button; keyboard only (focus the button, activate, move with `Tab`, toggle with `Space`, `Escape`) changes the selection; choices survive a new run; no button for an operating-point result; the button reads `Signals 0/3` with nothing displayed; the spectrum view has the same button
- [X] T008 [US1] Add to `tests/signal_selector.rs` failing tests for layout and colors: with `fixture()` (1280 points) the top of the plot frame is equal for 5 and for 500 signals (SC-001); with 100 signals the list lies inside the window for each dock side and in `fixture_with_size(640.0, 420.0)` (FR-005); a row far down the list that receives keyboard focus is inside the visible list; 10 displayed signals have 10 different slots; hiding one and showing another leaves the other slots unchanged (US1 scenarios 8 and 9); the slot of a signal is the same after a new run and in the spectrum view (FR-018, FR-019)
- [X] T009 [US1] Add to `tests/signal_selector.rs` the failing regression tests of research R3: with a component selected and the list open, `Delete` removes nothing and `W` leaves the tool unchanged; `Escape` closes the list and leaves an active place tool and the selection unchanged; after the list closes `W` selects the wire tool again; `F5` still runs with the list open and the list then shows the new signals
- [X] T010 [P] [US1] Create `src/ui/plot_pane/palette.rs` with failing unit tests and register the module in `src/ui/plot_pane/mod.rs`: for both themes the 10 colors differ and each has a WCAG contrast of at least 3:1 against the plot background (`Color32::from_gray(10)` dark, white light; source contracts/trace-colors.md); dark slot 0 is `#06d264`

### Implementation

- [X] T011 [US1] Implement `color(slot: ColorSlot, dark_mode: bool) -> Color32` in `src/ui/plot_pane/palette.rs` with exactly these values, slots 0 to 9. Dark: `#06d264 #1294f9 #c98a0e #f704df #ea072f #38f5ff #f0e314 #d99eee #158b5a #975b99`. Light: `#1ca36b #1315fd #d3791c #e13fd1 #cb0546 #4783f7 #276203 #8314c4 #0d4f88 #691936`
- [X] T012 [US1] Give traces their color slot: in `src/ui/plot_pane/traces.rs` replace `Trace::signal: usize` by `color: ColorSlot` taken from the selection (dB and phase traces of a signal share it); in `src/ui/plot_pane/draw.rs` use `palette::color(t.color, ui.visuals().dark_mode)` and delete `COLORS`; in `src/ui/plot_pane/spectrum_view.rs` keep the slot in the shown signal and resolve it with the theme where `src/ui/plot_pane/spectrum_plot.rs` draws; change the header check boxes in `src/ui/plot_pane/mod.rs` to the slot color of displayed signals; in the test of `src/ui/plot_pane/math.rs` expect the color slot and add that editing and renaming a math signal keeps it. Makes T010 and the color tests of T008 pass
- [X] T013 [US1] In `tests/plot_render.rs` set `FULL_COVERAGE` to `204.0` and update its comment: the first trace is green (6, 210, 100), so green minus red is 204; run `cargo test --features render-tests --test plot_render` after T012
- [X] T014 [US1] Add `pub signal_list_open: bool` to `PlotView` in `src/ui/plot_pane/view.rs` and create `src/ui/plot_pane/signal_list.rs` with the button and popup of contracts/ui.md: button text `Signals <displayed>/<available>` where "available: result signals of the shown plot plus all math signals" and "displayed: those among them that the selection contains, available or not"; `egui::Popup::menu` with `PopupCloseBehavior::CloseOnClickOutside`; set `signal_list_open` while shown; on closing with `Escape` consume the key (`input_mut`, `consume_key`) after the popup has handled it and request focus on the button
- [X] T015 [US1] Add the rows to `src/ui/plot_pane/signal_list.rs`, results first and then math signals: a color square in the trace color when displayed, otherwise empty space of the same width; a check box labeled `<name>` or `<name> (unavailable)` in the normal text color (weak when unavailable), cut with `…` and shown in full as a tooltip when it does not fit; changing it calls `show` or `hide` and sets `view.reset`. Width at least 240 points, growing with the longest name, at most the window width; height at most 400 points and never beyond the window, with a vertical `ScrollArea` that lays out every row; call `scroll_to_me(None)` on a row that gains focus; focus the first row when the list opens
- [X] T016 [US1] In `src/ui/plot_pane/mod.rs` replace both check box loops of the header by `signal_list::button(ui, view, plot)` after the plot selector, keeping the early return for operating-point results; remove imports that became unused. Makes T007 and T008 pass
- [X] T017 [US1] Keyboard ownership (research R3): add `pub keyboard_taken: bool` to `CanvasState` and include `!state.keyboard_taken` in `keyboard_free` in `src/ui/canvas/interaction.rs`; in `RigelApp::show` in `src/app.rs` read `self.plot.signal_list_open`, then set it to false, before `menu::shortcuts` and add the read value to `text_focus`; after the plot pane is drawn set `self.canvas.keyboard_taken = self.plot.signal_list_open`. Application shortcuts stay active. Makes T009 pass
- [X] T018 [US1] Move the existing tests that clicked header check boxes to the list, using `toggle_signal` from `tests/common/mod.rs`: `tests/dock_and_plot.rs` (also expect the button `Signals 1/3` instead of the signal checklist), `tests/plot_view.rs` (`voltage_and_current`, the stacked-axes test and the test that hides `i(v1)` to drop its Y cursor), `tests/plot_cursors.rs` (`voltage_and_current` and the test that hides an attached signal) and `tests/plot_measure.rs` (`v(gone)` and `v(b)`)

**Checkpoint**: gates pass; the reported problem is solved. Quickstart scenarios 1, 2 and 6 to 13.

---

## Phase 4: User Story 2 - Find a signal by typing part of its name (P2)

**Goal**: a filter field narrows the list (FR-006 to FR-008).

**Independent Test**: in 200 signals, type part of one name and display it.

### Tests (write first)

- [X] T019 [P] [US2] Create `crates/rigelspice-core/src/signal/listing.rs` with failing tests of `matches(name, filter)` and register `pub mod listing;` in `crates/rigelspice-core/src/signal/mod.rs`: substring anywhere, ASCII case ignored, an empty filter matches all, parentheses are plain text, no match
- [X] T020 [P] [US2] Add to `tests/signal_selector.rs` failing tests for US2 scenarios 1 to 4: the field `Filter signals` has focus on opening and typed text narrows the rows ignoring case; `No signal matches` appears; clearing the field lists all again; the selection is unchanged by filtering and a hidden-by-filter signal stays displayed; the field is empty on the next opening; typing `w` or `1` in it changes neither the schematic tool nor the cursors

### Implementation

- [X] T021 [US2] Implement `pub fn matches(name: &str, filter: &str) -> bool` in `crates/rigelspice-core/src/signal/listing.rs`. Makes T019 pass
- [X] T022 [US2] Add `pub filter: String` to `PlotView` in `src/ui/plot_pane/view.rs` and in `src/ui/plot_pane/signal_list.rs` a single line field above the rows with hint `Filter` and accessible name `Filter signals`: emptied each time the list opens, focused on opening (instead of the first row), rows restricted with `matches` on the signal name without the `(unavailable)` suffix, `No signal matches` when none is left; the button counts ignore the filter. Makes T020 pass

**Checkpoint**: gates pass; quickstart scenario 3.

---

## Phase 5: User Story 3 - Organize long lists and change many signals at once (P3)

**Goal**: groups, natural order, **Show listed**, **Hide all** and **Only** (FR-009 to FR-012).

**Independent Test**: with voltages, currents and math signals, check grouping and order, then use
each action.

### Tests (write first)

- [X] T023 [P] [US3] Add failing tests to `crates/rigelspice-core/src/signal/listing.rs`: `natural_cmp` puts `v(n2)` before `v(n10)`, ignores ASCII case, compares digit runs of 30 digits without overflow, treats leading zeros by value and uses the raw text as last tie break, and is a total order on a mixed list; `arrange` returns the groups `Voltages`, `Currents`, `Other`, `Math` in this order, omits empty ones, sorts result groups with `natural_cmp`, keeps math signals in definition order and applies the filter; the group of a result signal follows its `Quantity` (time, frequency and unknown are `Other`)
- [X] T024 [P] [US3] Add to `tests/signal_selector.rs` failing tests for US3 scenarios 1 to 5 and SC-005: headings only for groups with listed entries; row order; **Show listed** displays the filtered signals, assigns colors in list order and leaves others unchanged; **Hide all** empties the selection including filtered-out signals; `Only <name>` leaves that signal alone, keeping its color if it was displayed; **Show listed** is disabled when nothing is listed and **Hide all** when nothing is displayed

### Implementation

- [X] T025 [US3] Implement in `crates/rigelspice-core/src/signal/listing.rs`: `SignalGroup` (`Voltages`, `Currents`, `Other`, `Math`, with `From<&Quantity>` and a `label()`), `SignalEntry { name, group, available }`, `natural_cmp` ("ASCII case ignored, runs of digits compared by value (any length, without overflow), the raw text as the last tie break") and `arrange(entries: &[SignalEntry], filter: &str) -> Vec<(SignalGroup, Vec<&SignalEntry>)>`. Makes T023 pass
- [X] T026 [US3] In `src/ui/plot_pane/signal_list.rs` build `SignalEntry` values from the plot vectors and math signals, show the rows from `arrange` with the headings **Voltages**, **Currents**, **Other**, **Math**
- [X] T027 [US3] In `src/ui/plot_pane/signal_list.rs` add **Show listed** and **Hide all** between the filter and the rows, and **Only** at the end of each row with the accessible name `Only <name>` (set with `widget_info`); use `Selection::show_all` in list order, `clear` and `only`; set `view.reset` after each. Makes T024 pass

**Checkpoint**: gates pass; quickstart scenarios 4 and 5.

---

## Phase 6: Polish

- [X] T028 Add to `tests/plot_perf.rs` a release test (ignored in debug builds, like the existing one) with 1 000 signals: each frame while opening the list, scrolling it and typing in the filter stays under 100 ms (SC-003). If it fails, virtualize the rows with `ScrollArea::show_rows` in `src/ui/plot_pane/signal_list.rs`, move keyboard focus with scrolling so that the keyboard test of T008 still passes, and record the change in `specs/004-signal-selector/research.md` R2
- [X] T029 [P] Update the **Plot pane** feature list in `README.md`: signal list with filter, groups and bulk actions, and ten trace colors that do not repeat up to ten displayed signals; add a link to `specs/004-signal-selector/` where the other specifications are listed
- [X] T030 Run every manual scenario of `specs/004-signal-selector/quickstart.md`, including the 200-node ladder, and record each result in `specs/004-signal-selector/checklists/quickstart-results.md`; list scenarios that need a person at the screen as not run if they cannot be performed
- [X] T031 Run all gates, check the code against `specs/004-signal-selector/contracts/ui.md` and `contracts/trace-colors.md`, and record the final result in `specs/004-signal-selector/checklists/quickstart-results.md`

---

## Dependencies & Execution Order

```text
Setup (T001)
  └─ Foundational (T002 → T003 → T004 → T005)
       └─ US1 (T006–T018)  ← MVP
            └─ US2 (T019–T022)
                 └─ US3 (T023–T027)
                      └─ Polish (T028–T031)
```

- **US1** depends only on the foundational phase.
- **US2** adds the filter to the list of US1.
- **US3** adds groups and actions to the same list; **Show listed** depends on the filter of US2.
  Its core tasks (T023, T025) depend only on T019 and T021.

### Within US1

- T006 → T007 → T008 → T009 (one test file); T010 beside them.
- T011 → T012 → T013.
- T014 → T015 → T016 → T017 → T018.
- T012 comes before T016, as both change `src/ui/plot_pane/mod.rs`.

## Parallel Examples

```text
US1: T010 (palette tests) beside T006–T009.
US2: T019 (core tests) and T020 (UI tests) together.
US3: T023 (core tests) and T024 (UI tests) together.
Polish: T029 (README) beside T028.
```

## Implementation Strategy

1. **MVP**: Setup, Foundational and US1 (T001 to T018). Stop, run the gates and try the boost
   converter and the 200-node ladder.
2. Add US2, validate, then US3.
3. Finish with performance, documentation and the manual scenarios.

Each checkpoint builds, passes the gates and can ship alone.
