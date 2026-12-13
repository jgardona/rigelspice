---

description: "Task list for the New plot button"
---

# Tasks: New Plot Button in Signal List

**Input**: Design documents from `/specs/033-new-plot-button/`

**Prerequisites**: [plan.md](plan.md), [spec.md](spec.md), [research.md](research.md), [data-model.md](data-model.md), [contracts/ui.md](contracts/ui.md), [quickstart.md](quickstart.md)

**Tests**: required (Constitution V).

**Organization**: by user story. US1 (button and empty plot, P1) then US2 (menu entry removed, P2).

**Ground rules for every task**:
- **Cap builds and tests**: `systemd-run --user --scope -p MemoryMax=4G -p MemorySwapMax=512M -p OOMPolicy=continue env CARGO_BUILD_JOBS=2 RUST_TEST_THREADS=2 nice -n 10 cargo …` (memory `cap-heavy-cargo-builds`).
- Do not edit sources while a build or test run is in progress.
- Every public item gets a `///` comment; no `unwrap` outside tests; no new dependency.

## Format: `[ID] [P?] [Story] Description`

---

## Phase 1: Setup

- [X] T001 Confirm `.specify/feature.json` points at `specs/033-new-plot-button`.
- [X] T002 Bump `version` in the workspace `Cargo.toml` from 0.6.8 to 0.6.9 and run `cargo check` so `Cargo.lock` follows (Constitution VII).

---

## Phase 2: Foundational (empty plot state)

- [X] T003 In `src/ui/plot_pane/view.rs` add `pub(super) pending_slot: Option<PlotSlot>` to `PlotView` (default `None`), documented as "the stacked slot of an empty plot made by New plot; at most one".
- [X] T004 In `src/ui/plot_pane/axes.rs` make `build_plots` take the pending slot and add a `PlotBuild` with empty `members` for it; update its callers (`view.rs` `plots_for`, `traces.rs:270`).
- [X] T005 In `src/ui/plot_pane/view.rs` make `plot_plans` keep a plot with no members when its slot is `pending_slot` (the `build.members.is_empty()` skip); check `cursors.rs`, `plot_names.rs` and `draw.rs` callers still work with a member-less plan.

---

## Phase 3: User Story 1 - New plot button (P1)

**Goal**: a **New plot** button after **Hide all** adds an empty plot that signals can be sent to.

**Independent Test**: click the button with two signals shown; a second, empty pane appears and the button dims; send a signal to it through its plot menu; the pane shows the signal and the button re-enables.

- [X] T006 [US1] In `src/ui/plot_pane/placement.rs` add `PlotView::add_empty_plot(&mut self) -> bool` (false and no change when `pending_slot` is set or `free_slot()` is `None`; else sets `pending_slot` to `free_slot()`, requests refit like `store`). Make `free_slot` skip `pending_slot`. Document `# ` behaviour.
- [X] T007 [US1] In `placement.rs` make `send_to_plot` clear `pending_slot` when `slot == pending_slot` and the move succeeds; make `signal_placement_in` list the pending slot among `plots` (always `Ok(())`).
- [X] T008 [US1] In `src/ui/plot_pane/signal_list.rs` `actions()` add `ui.add_enabled(view.can_add_plot(), Button::new("New plot"))` after **Hide all**; on click call `add_empty_plot()` and set `view.reset = true`; hover text when disabled: "An empty plot is waiting for a signal" or "No room for more plots". Add `can_add_plot()` in `placement.rs`. Check the action row still fits the list width.
- [X] T009 [P] [US1] Unit tests in `placement.rs`: `add_empty_plot` adds one pane-less-signal plot; a second call returns false; returns false when all slots are used; `send_to_plot` into the pending slot clears it; the pending plot appears in `signal_placement().plots`; the plot vanishes when its last signal leaves.
- [X] T010 [US1] In `tests/plot_axes_and_cursors.rs` rewrite `a_signal_can_be_stacked_in_a_plot_of_its_own_and_brought_back` (~line 236): click the **New plot** button, assert `panes().len() == 2`, then send `i(c)` through its `Plot of i(c)` menu, assert placement; add a test that the button is disabled while the empty plot waits, and that cursors and zoom do not panic with the empty plot.

**Checkpoint**: US1 works end to end.

---

## Phase 4: User Story 2 - No "New plot" in the per-signal menu (P2)

**Goal**: the plot menu of a signal lists only existing plots.

- [X] T011 [US2] In `signal_list.rs` `placement_controls` remove the `New plot` button block (lines ~322-326); in `placement.rs` remove `SignalPlacement::new_slot` and its uses; update `plot_box_width` (`signal_list.rs:104`) to fold from the widest existing name without `"New plot"`.
- [X] T012 [US2] Test in `tests/plot_axes_and_cursors.rs`: open `Plot of <signal>`, assert no node labelled "New plot" inside the menu while the action-row button exists, and that **Main** and a stacked plot stay selectable.

---

## Phase 5: Polish & Cross-Cutting

- [X] T013 Update `docs/manual/plot-pane.md` (~line 110): describe the **New plot** button in the signal list's top row, the empty plot, sending signals through the plot menu; add a screenshot of the action row under `docs/manual/images/` with alt text (Constitution VIII, follow `docs/maintaining.md`).
- [X] T014 Run `cargo fmt --check`, `cargo clippy --all-targets -- -D warnings`, then the full capped `cargo test`; walk through [quickstart.md](quickstart.md); record at acceptance that icon and thumbnail are unchanged (IX).

---

## Dependencies

T001-T002 → T003-T005 → US1 (T006 → T007 → T008; T009 after T007; T010 after T008) → US2 (T011 → T012) → T013-T014.

## Parallel

T009 is parallel to T008 (different file regions of tests vs source); T013 can be drafted while T012 runs. Everything else touches `placement.rs`/`signal_list.rs` and runs in order.

## Implementation Strategy

MVP is US1 (T001-T010); US2 follows as the removal of the old entry. Run capped tests after each phase.
