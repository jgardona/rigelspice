# Implementation Plan: Operating-Point Table in the Bottom Panel

**Branch**: `029-op-table-panel` (no git branch) | **Date**: 2026-12-11 | **Spec**: [spec.md](spec.md) | **Research**: [research.md](research.md) | **Data model**: [data-model.md](data-model.md) | **Contract**: [contracts/ui.md](contracts/ui.md) | **Quickstart**: [quickstart.md](quickstart.md)

## Summary

After an `.op` run, its table moves out of the plot pane into a new **Operating Point** tab of the bottom panel (spec 020). The plot pane shrinks to its selector row while the operating point is the chosen result. The table gains sections, aligned values with units, a filter, ordering, a precision setting, a readout of the exact value and a click that makes the net or part stand out on the drawing. A reference run with difference columns comes last.

Delivery in four phases, each shippable on its own:

1. **Move and retract** (User Stories 1 and 2): the tab, the retracted plot pane, the title removed. The table is still the two-column list.
2. **Richer table** (User Story 3): sections, columns, alignment, precision, collapsing.
3. **Row click** (User Story 4): readout and highlight, reusing the node probe's machinery.
4. **Filter and order** (User Story 5), then **reference run** (User Story 6).

**RSpice is used only for ideas** (memory `rspice-ideas-only`; its license forbids derivative works). Concepts taken from its operating-point sheet, nothing copied: sections with counts, a word-start filter, per-section ordering, a readout of the picked row at more digits than the grid, a row that is identified by name so that it survives a new run, a cross-probe to the drawing, a comparison with another run.

**Earlier work is gone.** The earlier operating-point work of spec 028 (Phase 5) was discarded by the maintainer on 2026-12-11, together with its `git stash` copy. This feature starts from the current code. Where an implementation question comes up (value alignment, filter match, ordering, the readout, the reference comparison), the guide is the RSpice operating-point sheet, `../RSpice/crates/rspice-results-ui/src/op_inspector.rs` and the code beside it, read for how it solves the problem. Its license forbids derivative works, so the code here is written from the idea, never copied or translated, and no RSpice comment or text is reused.

## Technical Context

**Language/Version**: Rust, edition 2024, stable. Version bump 0.6.4 -> 0.6.5 (Constitution VII: before 1.0.0 a backward-compatible change is a PATCH), with `Cargo.lock` in the same commit.

**Primary Dependencies**: existing only (`eframe`/`egui`, `egui_plot` untouched). None added (Constitution II).

**Storage**: none for results. Table view state (filter, order, collapsed sections, precision) is kept in the running application, not in the project file. The significant-digits choice is the one item that may belong in `Settings` (see research R6).

**Testing**: `cargo test`, capped as the project requires (`-j2`, `RUST_TEST_THREADS=2`; memory `cap-heavy-cargo-builds`). Pure functions in `#[cfg(test)]` modules beside the code; tab, retracted pane, row click and highlight with `egui_kittest` in `tests/`; a performance test with 300 rows in `tests/` like `tests/bottom_panel_performance.rs`.

**Target Platform**: Linux, macOS and Windows desktop (as the project).

**Project Type**: desktop application (single crate plus `rigelspice-core` workspace crate).

**Performance Goals**: 95th percentile frame <= 16.7 ms with 300 rows while scrolling, filtering and ordering (Constitution X). Only the rows in view are laid out.

**Constraints**: the canvas knows nothing of results (existing rule): it receives an overlay. One frame must stay cheap while nothing changes; the rows, their sections and their sort are rebuilt only when the results, the filter, the order or the precision change.

**Scale/Scope**: from three rows to a few hundred. Tabs: one added to the bottom panel. Files touched: about eight, listed below.

## What exists today (verified by reading)

| Piece | Where | Behavior relevant here |
| --- | --- | --- |
| Operating-point table | `src/ui/plot_pane/mod.rs` `show_operating_point`, `operating_point_rows` | A title (`plot.name`) and a two-column `egui::Grid` of name and formatted value, drawn inside the plot pane; `is_operating_point(plot)` decides. The header row returns early for an operating point (no signal list, math, cursors). |
| Plot pane size | `src/ui/dock.rs` `show_plot_panel` | Resizable panel on one of four sides; writes the size back to `settings.plot_size` every frame. This is why the pane stays large for three rows. |
| Pane content call | `src/app.rs` ~l.331 | `dock::show_plot_panel(ui, &mut settings, \|ui\| plot_pane::show(ui, results, plot))`. |
| Which plot is shown | `PlotView::plot_index` | Index into `results.plots`; changed by the selector (`ComboBox "plot_select"`), reset to 0 by `on_new_results` when out of range. |
| Bottom panel | `src/ui/bottom_panel.rs` | `BottomTab { Simulation, Compiler }`, `ALL`, `label`, `BottomPanel { tab }`; `show` draws the tab strip and a body per tab, retracted state is `settings.bottom_open`; a click on the tab already shown retracts the panel. |
| Run result flow | `src/app.rs` `poll_run` | On success: names meter readings, splits unlabeled nets into `hidden` and a `Stash`, calls `plot.on_new_results`, `plot.set_hidden`, stores `last_success`. |
| Hidden signals | `crates/rigelspice-core/src/signal/unlabeled.rs` `HiddenSignals`; `PlotView::hidden` | Unlabeled-net voltages are not rows (spec 011). `operating_point_rows` already includes the plot's scale vector, which the first vector of an `.op` is. |
| Probe machinery | `src/app/probes.rs` | `Target { Net, Part }`, `Active { target, signal }`, `target_of_signal(signal)` (pure: `v(name)` -> net, `i(designator)` -> part, refuses expressions), `hover` + `hover_wires` filled by `refresh` from `Connectivity`, glow drawn by `canvas/meter.rs` in the trace color. |
| Meters after `.op` | `src/app/meters.rs` | `is_current()` says whether the drawing still gives the netlist of the results; meter readouts for `.op`. |
| Number format | `rigelspice_core::units::format_engineering(value, unit)` | The table's value text today. |

Key findings:

- **The glow already exists for a signal that is not drawn as a trace.** Pointing at a signal in the list sets `probes.hover`, which makes the net's wires glow. A selected row needs the same glow, held until released, so it is a third state (`pinned`) beside `active` and `hover`, found with the same `target_of_signal` and the same `refresh`. It must not add a trace to the plot (an operating point has none), so it does not go through `start_probe`.
- **The plot pane's early return for operating points** means the pane, for an `.op`, is only the selector plus the table. Retracting it is a matter of what the pane returns to the dock, not of removing code paths.
- **`show_plot_panel` writes the size every frame.** A retracted pane must neither write it nor be resizable, so the size the designer chose survives.

## Constitution Check

| Principle | Outcome |
| --- | --- |
| I. English | All code, comments, manual and specs in English. |
| II. Rust | No new dependency; stable; no `unsafe`. |
| III. Idiomatic | Pure functions for sections, alignment, filter, order, diff; `enum` for section kind, sort direction and row change; no `unwrap` outside tests; public items documented. |
| IV. SOLID | Table model (pure, in the app crate's `ui` layer, no egui types) separate from its drawing; the drawing does not know the probes, it returns a selection that the application applies. |
| V. Tests | Unit tests for every pure function; `egui_kittest` integration tests per user story; expected values of formatting from analytic cases (`250 mV`, `-250 µA`) recorded in the tests. |
| VI. Modular | The table lives in a new module `src/ui/op_table/` (model + view); `bottom_panel.rs` only hosts it as a tab. Dependencies point from `ui` to the core, never back. |
| VII. SemVer | 0.6.4 -> 0.6.5, workspace-wide, with `Cargo.lock`. |
| VIII. Manual | Update `docs/manual/plot-pane.md` (operating-point section moves out), `docs/manual/simulation.md` (the tab), `docs/manual/probes.md` (row click); add an illustration of the tab with alt text from `tests/manual_screenshots.rs`. |
| IX. Identity | Reviewed: the icon and thumbnail show waveforms and symbols, not the panel layout; **no change needed**. Recorded here as required. |
| X. Responsive UI | New test with 300 rows measures p95 frame <= 16.7 ms (scroll, filter, sort, click); only visible rows laid out; rebuild only on change. The spec sets no slower limit. |
| Qucs-S reference | Not relied on. |
| License | No dependency added. |

Gate result: **pass**, no violation to justify. Re-checked after Phase 1 design: unchanged.

## Design

### D1. The tab

`BottomTab` gains `OperatingPoint` (label "Operating Point"); `ALL` becomes three. `BottomPanel` keeps `tab`; the table's own state lives in a new `OpTableState` owned by the application (see data-model.md) and handed to `bottom_panel::show` through a new argument. `show` calls `op_table::show(ui, &model, &mut state)` for that tab and gets back an `OpTableResponse` (selection change, reference commands, copy), which the application applies.

The tab is shown in the strip only when the shown results contain an operating point; with none, the strip has two tabs as today. When a run succeeds with an operating point and `settings.bottom_open`, `poll_run` sets `bottom.tab = OperatingPoint`; when the panel is retracted it stays retracted and the status bar message names the operating point (spec 029, US1-4). A run without an operating point while the tab was selected moves the selection back to Simulation.

### D2. The retracted plot pane

`dock::show_plot_panel` takes a new argument, `fit: bool`: `false` is today's behavior. With `true` the panel is not resizable, has its own id, takes only the room of its content (so no measurement of the selector is needed) and **does not write `settings.plot_size`**. *(Implementation note: the first draft had `Option<f32>` and a cached selector extent; an auto-sized, non-resizable panel gives the same result with less state.)* The application passes `Some` only while the shown plot is an operating point (`results.plots[plot.plot_index].is_operating_point()`). `plot_pane::show` for an operating point draws the header (selector) and returns; the title and the grid are gone from it.

For a dock on the left or right, "the selector row" is its width: the pane takes the width of the selector plus margins, and the schematic gets the rest. The one frame in which the extent is not yet measured uses the selector's default size, so there is no jump larger than a few points; the measurement is cached in `PlotView`.

### D3. The table model (pure)

A function builds rows from the plot and the hidden signals, reusing the rule of `operating_point_rows` (scale vector included, hidden excluded, complex values by magnitude):

```text
OpRow { name, kind: SignalKind, value: Option<f64>, unit: &'static str }
SignalKind ::= Voltage | Current | Other        // from the vector's quantity
Section    ::= { kind, title, rows }            // in the order Voltages, Currents, Other
```

Value text is split into mantissa, SI prefix and unit so that mantissas right-align and prefixes and units sit in fixed slots: `op_value_parts(value, digits, unit) -> (String, String)`. Non-finite or absent values give the words "no data" and sort last. `exact_text(value, unit)` gives the readout: 12 significant digits.

Filter, order and diff are pure over `Vec<Section>`:

- `filter(sections, text)`: keeps rows where a word of the name starts with the text, case ignored; drops empty sections.
- `order(section, column, direction)`: stable; `None` keeps circuit order; non-finite last in both directions.
- `diff(rows, reference) -> Vec<RowChange>` with `Changed { delta, percent } | New | Missing | Same`, matched by name; a relative threshold of 0.1 % of the larger magnitude (and an absolute floor) decides `Changed`.

The model is rebuilt when `(results generation, hidden, filter, order, digits, reference)` changes; the view caches it.

### D4. The view

A header with the filter box, the significant-digits control, a **Set as reference** / **Clear reference** button, and a note when the circuit differs. Below it a `ScrollArea` with `show_rows`-style virtualization over a flattened list of (section header | row), so only rows in view are laid out. Column heads (Name, Value, Kind, and with a reference: Reference, Difference) are buttons that cycle the ordering. A section header is a clickable line "Node voltages (4)" that toggles collapse. At the foot a readout line with the selected row's full name and exact value and a copy button. No title line above any of this (spec US1-6).

### D5. The row click and the highlight

The table sets `OpTableState.selected` (a signal name, lower case). Each frame the application (`sync_op_pin`) turns it into `RigelApp::op_pin`, only while the tab is shown and the drawing matches the results and `signal_has_place` holds, and adds that signal to the signals that are "pointed at" in `update_meters`. The existing hover path then does the rest: a meter's signal glows the meter and its wires, a net's glows its wires, a part's current glows the part, in the trace's color or the neutral color when there is no trace (always the case for an operating point). No state was added to `Probes`; the plan's `pinned`/`pinned_wires` were not needed. The status messages ("Nothing to show on the drawing for ...", "The drawing changed since this run") come from the same function.

Release: click on empty table space, `Esc` while the tab has focus and no text field is editing, selecting another row, switching away from the tab (the glow is dropped; the selection stays so it returns), a new run where the signal is gone, or an edit that removes it. `Esc` is consumed by the table (`consume_key`) before the canvas sees it, so it does not also drop the tool in use; no `keyboard_taken` flag is needed.

Row identity is the signal name, lower-cased. After a new run, `OpTableState::resolve(&rows)` keeps the selection if the name still exists, else releases it.

### D6. The reference

`OpTableState.reference: Option<Reference { rows: Vec<(String, f64)>, netlist: String }>`. **Set as reference** copies the rows of the shown operating point and `meters.result_netlist`. The difference columns are added when it is `Some`. "The circuit differs" is shown when the reference's netlist text is not equal to the current results' netlist text. It is dropped when another file is opened (new document), kept across runs and edits, never saved.

### D7. Files

| File | Change |
| --- | --- |
| `src/ui/op_table/mod.rs` (new) | View, response type, cache. |
| `src/ui/op_table/model.rs` (new) | Pure model: rows, sections, parts of a value, filter, order, diff, exact text; unit tests. |
| `src/ui/bottom_panel.rs` | Third tab; hosts the table; tab visible only with an operating point. |
| `src/ui/dock.rs` | `fit` argument; no size write when fitted. |
| `src/ui/plot_pane/mod.rs` | Remove `show_operating_point` and the title; keep `operating_point_rows` only if the model reuses it, else move it into `op_table/model.rs`; update its test. |
| `src/ui/plot_pane/view.rs` | Cached extent of the selector row. |
| `src/app.rs` | `OpTableState`; pass `fit`; set the tab on a run; apply `OpTableResponse`; reset the reference on a new document; `keyboard_taken`. |
| `src/app/probes.rs` | `pinned`, `pinned_wires`, `pin_signal`, `unpin`; `refresh` and the overlay use them. |
| `src/ui/canvas/meter.rs` | None expected: the glow list already takes any `(color, wires)`; verify. |
| `Cargo.toml`, `Cargo.lock` | 0.6.5. |
| `docs/manual/*.md`, `tests/manual_screenshots.rs` | Manual and illustration. |
| `tests/op_table.rs` (new), `tests/op_table_performance.rs` (new) | Integration and frame-time tests. |

### Out of scope

Values written on the drawing (removed from spec 028); device-level quantities beyond what the run already holds; saving the reference or the table settings in the project; exporting the table; RSpice's side inspector and failed-solve diagnostics.

## Risks and open points

- **Retracting on a left/right dock** needs the selector's width, which depends on the longest plot name; measured once per plot change, cached. If that proves unstable, fall back to a fixed minimum width (research R3).
- **The tab appears and disappears** with the results; the strip must not shift the tabs under the pointer in a way that makes a click land on another tab. Keep the order fixed (Simulation, Operating Point, Compiler) and show the tab disabled instead of removing it if tests show jumpiness (research R2).
- **`Esc` ownership**: three consumers (canvas tool, probes, table). Handle by priority: table when it has a selection and focus, else existing behavior.
- **Hidden signals**: spec 011 still holds; the table must not read the `Stash`.
- **Stale results**: a click on a row while `meters.is_current()` is false still shows the readout but no glow, with a status line "the drawing changed since this run".
- **Performance of aligned values**: parts of a value are computed when the model is built, not per frame.

## Suggested order and size

| Phase | Size | Ships alone |
| --- | --- | --- |
| 1 Move and retract (US1, US2) | small-medium | yes |
| 2 Richer table (US3) | medium | needs 1 |
| 3 Row click (US4) | medium | needs 1; better with 2 |
| 4a Filter and order (US5) | small | needs 2 |
| 4b Reference (US6) | medium | needs 2 |
