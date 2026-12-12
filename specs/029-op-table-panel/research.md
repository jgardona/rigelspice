# Research: Operating-Point Table in the Bottom Panel

Decisions that the plan rests on. No `NEEDS CLARIFICATION` remained after the spec.

## R1. Where the table's state lives

- **Decision**: a new `OpTableState` owned by `RigelApp`, passed to `bottom_panel::show`; the bottom panel's own `BottomPanel` keeps only the selected tab.
- **Rationale**: the state (filter, order, collapsed sections, selection, reference) outlives frames and runs and is read by the application (to pin the highlight). `BottomPanel` is `Copy` and documented as "state that is not persisted" of the panel; adding a `Vec` and `String` would break `Copy` and mix two concerns.
- **Alternatives**: a field in `BottomPanel` (loses `Copy`, couples the panel to the table); a field in `PlotView` (the table is leaving the plot pane).

## R2. Whether the tab is hidden or disabled without an operating point

- **Decision**: draw the tab always, in fixed order Simulation, Operating Point, Compiler; with no operating point it is disabled (greyed, tooltip "Run a simulation with `.op`"). If tests show no problem with tabs moving, hiding it is acceptable, but the order never changes.
- **Rationale**: a tab that appears and vanishes moves the others under the pointer; a disabled one teaches that it exists. The spec allows either ("absent or says that there is no operating point").
- **Alternatives**: hide it (jumpy strip); always enabled with an empty message (clutter for users who never run `.op`).

## R3. How to retract the plot pane

- **Decision**: keep the same panel, but when an operating point is shown pass `fit: Some(extent)` to the dock: not resizable, exact extent, and no write of `settings.plot_size`. Extent is the selector row's measured size (height for top/bottom docks, width for left/right).
- **Rationale**: the bug today is the combination "resizable, default size, size written back every frame". Changing only those three things keeps the dock's id, side and persistence logic untouched, and the designer's size returns by itself when `fit` is `None` because it was never overwritten.
- **Alternatives**: hide the pane and move the selector into the menu bar or the tab (changes where users look for plots, and the selector is the only way to return to a plot); draw the selector as a floating overlay on the canvas (covers the drawing).

## R4. How a row highlights its net

- **Decision**: a third probe state, `pinned`, parallel to `hover`, using `target_of_signal` and the same wire lookup; no trace is added.
- **Rationale**: `start_probe` shows the signal in the plot, and an operating point has no traces; `hover` already has the right shape (signal -> target -> wires -> glow) but is momentary. A held version is a few lines and keeps one place that maps signals to drawing items.
- **Alternatives**: reuse `active` with a flag "no trace" (every use of `active` would need to check the flag; `active` also has the owned-trace release rules); a new module for table-to-drawing links (speculative; one consumer).

## R5. Sections and kinds

- **Decision**: three sections in a fixed order: Node voltages, Branch currents, Other. The kind comes from the vector's quantity (`Quantity` already carries the unit). Device quantities, if present in the run, would be further sections whose title is the device family, added when the data exists.
- **Rationale**: an `.op` from ngspice gives `v(...)` and `i(...)` vectors only; the RSpice sheet also groups per device family, which here requires `.save all @m1[...]` and was a separate feature of spec 028 (5f), now discarded. The model accepts further sections without change; producing them is out of scope.
- **Alternatives**: sections by prefix text (`v(`, `i(`): brittle against names; a flat list with a kind column only: loses the collapsing and counts the spec asks for.

## R6. Where the significant-digits choice lives

- **Decision**: in `OpTableState` (per session) with a default of 4 digits; promote it to `Settings` only if a later request asks for persistence.
- **Rationale**: `Settings` is serialized with tests that pin its text format (`src/settings.rs` tests); adding a field has a migration cost for a preference nobody asked to keep. The spec says the designer sets it, not that it persists.
- **Alternatives**: `Settings` field with serde default (cheap but widens scope).

## R7. Alignment of values

- **Decision**: split each value into mantissa and "prefix + unit" and draw them in two fixed-width monospace cells; the mantissa is right-aligned so decimal points line up for equal digit counts.
- **Rationale**: the idea of RSpice's sheet, which keeps the unit prefix in a fixed slot after the mantissa (concept only); it needs no layout engine, only two `Label`s with fixed minimum widths measured once with the monospace font.
- **Alternatives**: one right-aligned string (prefixes misalign: `250 mV` over `-250 µA`); tabular layout widgets (not in egui core).

## R8. Difference threshold of the reference

- **Decision**: a row is `Changed` when `|new - ref| > 1e-3 * max(|new|, |ref|)` and above an absolute floor of `1e-15`; shown as signed delta and percent; percent is blank when the reference is zero.
- **Rationale**: ngspice's own convergence tolerances are of that order (RELTOL 1e-3); smaller differences are noise that would mark every row after an unrelated edit.
- **Alternatives**: exact inequality (marks everything); threshold set by the user (more UI than the spec asks for).

## R9. Keyboard and focus

- **Decision**: the table consumes `Esc` only when it has a selection and the filter field is not focused; it then sets the same `keyboard_taken` flag the dialogs use, so the canvas keeps its tool.
- **Rationale**: existing mechanism (`self.canvas.keyboard_taken`), tested for dialogs.

## R10. Test seams

- **Decision**: pure model functions are unit-tested without egui; the tab, retraction, click and highlight use `egui_kittest` as in `tests/probes.rs` and `tests/bottom_panel.rs`; the frame-time test follows `tests/bottom_panel_performance.rs` (optimized builds; ignored in debug with the reason stated, per Constitution X).

## R11. What RSpice teaches

Read for understanding only (`../RSpice/crates/rspice-results-ui/src/op_inspector.rs` and `op_inspector/`); nothing is copied, and the code here is written from these ideas.

- **Alignment**: every mantissa ends at the same x position and the SI prefix has its own narrow slot after it, so `250 m` and `-250 µ` line up; the unit belongs to the column, not to each value. We keep the prefix and the unit in one slot, which is simpler and keeps copy-paste of a row meaningful.
- **Filter**: a word of the name must start with the text, so a short text such as `lin` finds what the reader means and leaves out names that merely contain it. We also allow a start after any non-alphanumeric character, which makes `v(o` work.
- **Ordering**: each section has its own ordering; values that are missing or not finite come after the numbers in both directions so that they never lead a descending list. We keep one ordering for every section (the spec says so), with the same placement of missing values.
- **Picked row**: the selection is stored by the name the row had, not by position, and is looked up again after the data changes; if the row is gone it is released. The readout of the picked value uses more digits than the grid.
- **Cross-probe**: the sheet only asks the drawing to show a row; when the drawing no longer matches the run it says so and does nothing else. We do the same with a status message.
- **Comparison**: the reference is chosen by the reader and compared by name; rows present on one side only are marked, not paired.
