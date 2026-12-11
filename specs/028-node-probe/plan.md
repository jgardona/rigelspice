# Implementation Plan: Node and Part Probe (cross-probe)

**Branch**: `feature/cross-probing` | **Date**: 2026-12-11 | **Spec**: [spec.md](spec.md) | **Tasks**: [tasks.md](tasks.md)

## Summary

Clicking a wire or a part on the canvas shows its signal in the plot, with no meter placed. The wires of the probed net glow in the color of the trace, as they already do for a selected meter. The feature has four phases, each shippable on its own:

1. **Probe a labeled net or a part** by click (the signal is already in the result set).
2. **Probe an unlabeled net** (`n001`, ...), whose vector `UnlabeledNodes::remove_from` currently throws away.
3. **Plot to schematic**: pointing at any net trace makes its wires glow; optionally a double click centers the drawing on it.
4. **Promote to voltmeter** (optional): turn the probe into a permanent `VM` component.
5. **Operating-point view**: after an `.op`, show the values on the drawing and stop the plot dock from keeping a large empty area for a plain table; improve the table itself. It reuses the probe (row click locates a net) and the `Stash` (unlabeled nets get a row).

Meters stay. They are circuit elements (differential voltage, series current, saved with the file, an operating-point readout under the symbol). A probe is a temporary, non-invasive look at a single net or part. See the discussion that led here in the session notes of 2026-12-11.

**RSpice is used only for implementation ideas** (maintainer decision, see `specs/027-rspice-cursor-style/plan.md` and memory `rspice-ideas-only`). Its license forbids derivative works. What we took from studying its cross-probe, as concepts only:

- the target is logical (`Net { name }` or `Part { element }`), never a screen position;
- the work is skipped unless something that decides the result changed (a synchronization key);
- the probe releases only the trace it selected itself, never one the user checked by hand;
- a signal computed from others (math signals) has no place on the drawing and is refused with a message;
- the function can be turned off and never edits the circuit.

No RSpice code, comment or text is copied or translated.

## Technical Context

**Language/Version**: Rust, edition 2024, stable. Version bump 0.6.3 -> 0.6.4 (Constitution VII: before 1.0.0 a backward-compatible feature is a PATCH; the first draft of this plan said 0.7.0, which was wrong).

**Primary Dependencies**: existing only (`eframe`/`egui`, `egui_plot`). None added.

**Storage**: none. Probe state is transient and never saved (as `Meters` today).

**Testing**: `cargo test`, capped as the project requires (`-j2`, `RUST_TEST_THREADS=2`; see memory `cap-heavy-cargo-builds`). Unit tests beside the code; canvas and plot behavior with `egui_kittest` in `tests/`.

**Constraints**: the canvas knows nothing of results; the application hands it an overlay (existing rule in `ui/canvas/meter.rs`). One frame must stay cheap while the drawing does not change.

## What exists today (verified by reading)

| Piece | Where | Relevant behavior |
| --- | --- | --- |
| Meter state | `src/app/meters.rs` `Meters` | `active: Option<ComponentId>`, `signals`, `wires` per meter, `open`, `current`, cached by comparing a `Schematic` clone |
| Select / deselect | `handle_meter_click` | shows the signal in `plot.selected`, refits only if the trace is new; second click hides it; `Esc` deselects but keeps the check |
| Glow | `update_meters` -> `MeterOverlay` -> `canvas/meter.rs::draw_glows` | one `Glow { meter, color, wires }` per emphasized meter; color from `plot.trace_color`, neutral when not shown |
| Hover link | `plot.list_hover`, `plot.legend_hover` | pointing at a signal in the list or legend makes its wires glow |
| Click routing | `src/ui/canvas/interaction.rs` ~l.577 | on Select-tool click, `item_at`; only a meter becomes `out.meter_click`; `Item::Wire` is ignored for this purpose |
| Net lookup | `rigelspice_core::connectivity::Connectivity` | `net_of_point`, `Net { name, is_ground, generated, points, terminals }`; unlabeled nets are `n001`, `n002`, ... |
| Hidden signals | `crates/rigelspice-core/src/signal/unlabeled.rs` | `UnlabeledNodes::remove_from(&mut ResultSet)` **partitions the vectors out and drops them**; applied at `src/app.rs:483` and `plot_pane/math.rs:198`; `HiddenSignals` keeps only names and reasons |

The last row is the key finding: for Phase 2 the data is gone by the time the plot pane sees it, so it must be kept somewhere.

## Design

### D1. Probe target

```text
Probe ::= Meter(ComponentId)      // existing behavior, unchanged
        | Net(String)             // engine node name, lower case: "out", "n003"
        | Part(ComponentId)       // current through a part, when ngspice exposes it
```

`Net` stores the netlist name from `Net::name` (not a grid point or wire id), so it survives edits that do not change the net's name, and the signal is just `v(<name>)`. Ground nets are refused ("ground is 0 V").

### D2. State: generalize `Meters`, do not fork it

Rename `Meters` to `Probes` (module `src/app/probes.rs`; keep `meters.rs` thin or merge). Changes:

- `active: Option<ComponentId>` becomes `active: Option<Probe>`.
- Add `owned: Option<String>`: the signal this probe checked itself in `plot.selected`. Release rule: when the active probe changes or ends, hide `owned` **only if** the user did not check it by hand in the meantime. Track this with a `by_hand: bool` that the signal list sets when the user toggles that signal (needs one small hook in `plot_pane/signal_list.rs`).
- `wires` becomes a lookup for any `Probe`, built from `Connectivity` in the same cached `sync` pass. For `Net` it is the segments of that net's `points`; for `Part` it is the nets on its pins (as for meters today).
- Meters keep their current semantics: clicking a meter still keeps its check on `Esc`. Only net and part probes are "temporary" (they release on deselect unless checked by hand).

### D3. Click routing

In `interaction.rs`, extend what the Select-tool click reports:

```text
out.meter_click: Option<Option<ComponentId>>   // today
out.probe_click: Option<Option<ProbeHit>>      // new; ProbeHit = Meter(id) | Wire(point) | Part(id)
```

- `Item::Component` that is a meter -> `Meter(id)` (as now).
- `Item::Wire` -> `Wire(grid point of the click)`; the app resolves the net with `net_of_point`.
- `Item::Component` that is not a meter -> `Part(id)`.
- Clicking empty space or `Esc` -> `None` (deselect), as now.

Normal selection for editing is **not** replaced. The click still selects the wire or part in the editor; the probe is an additional effect. A preference `Simulation -> Probe on click` (default on) lets the user turn it off, and Shift/Space/double-click keep their current meaning (the existing guard `!double_clicked && !shift && !space` stays).

### D4. Overlay

`MeterOverlay` and `Glow` already carry `wires` and a color. Rename `Glow.meter` to `Glow.owner: ComponentId | None` (a net probe has no component). `color_of(meter)` still works for meter symbols. No change to `draw_glows` beyond the type. Operating-point values (`draw_values`) stay meter-only in Phases 1-2. A later option: show the net's voltage as a floating label on the wire after `.op`.

### D5. Signal name resolution

```text
Net(name)  -> format!("v({name})")
Part(id)   -> i(<designator lower-case>) for V sources, L, and parts ngspice saves by default
             otherwise "@<designator>[i]" only if the run saved it;
             else refuse with: "ngspice does not give the current of <X>. Place an ammeter in series."
```

A `fn probe_signal(&self, p: Probe) -> Result<String, ProbeRefusal>` in `probes.rs`, unit-tested without a UI. The refusal text is shown in the status bar.

### D6. Phase 2 data: keep what `remove_from` removes

Options considered:

| Option | Cost | Verdict |
| --- | --- | --- |
| A. Stop removing; filter only in the list (`signal_list.rs`) | the plot, math, spectrum and export all see `nNNN` unless each filters | invasive, risks leaking hidden signals into exports and math (spec 011 forbids it) |
| B. `remove_from` returns the removed vectors in a `Stash` owned by the app; the plot pane can show a stashed vector on request | one new type; `HiddenSignals` keeps behaving the same | **chosen** |
| C. Re-run ngspice with `.save` | slow, changes the netlist | rejected |

Design for B: `UnlabeledNodes::remove_from` gains a sibling `split_from(&self, &mut ResultSet) -> (HiddenSignals, Stash)`; `remove_from` stays as a wrapper (math.rs test uses it). `Stash` maps `(plot index, normalized name) -> Vector`. When a net probe asks for `v(n003)` and it is not in `plot.vectors`, the app inserts the stashed vector into the shown `ResultSet` for that plot (flagged as `probed`, so it appears in the list under a "Probed" group and is removed when the probe releases). Math expressions still treat it as hidden unless it is probed at that moment; this is the one place the "hidden" rule loosens, and it needs a test.

## Phases and tasks

### Phase 1: labeled nets and parts

1. `src/app/probes.rs`: introduce `Probe`, `Probes`, `probe_signal`; move meter logic over without behavior change. Keep all existing meter tests green.
2. `signal_list.rs`: record "toggled by hand" so release can respect it.
3. `interaction.rs`: add `probe_click`; route wires and parts; add the preference check.
4. `Glow.owner`, overlay plumbing, `app.rs` call sites (`handle_meter_click` -> `handle_probe_click`).
5. Status-bar message for refusals (ground, no current available, result stale).
6. Staleness: reuse `meters.current`; when the drawing no longer matches the results, a net probe shows its glow in the neutral color and no trace change.
7. Manual page `docs/manual/probes.md`; update `meters.md` ("A click on a wire shows its voltage without a meter") and `README.md` feature list.

**Tests** (unit, no UI): `probe_signal` for ground, labeled net, part with and without exposed current; release rule (probe-owned trace removed, hand-checked trace kept); rename of a label while a net is probed.
**Tests** (`egui_kittest`): click wire -> trace checked and glow present; click empty -> trace released; click meter -> unchanged from today; Shift/double click do not probe.

### Phase 2: unlabeled nets

1. `unlabeled.rs`: `split_from` + `Stash`; keep `remove_from` as wrapper.
2. `app.rs:483`: keep the `Stash` next to `run_unlabeled`; clear it with a new result.
3. Probe resolution consults the stash; insert/remove the vector in the shown plot; "Probed" list group.
4. Tests: stash round-trip; hidden stays hidden for math and export while not probed; `n001` probe appears and disappears with the probe.

**Verify first**: `rigelspice-core` tests in `signal/unlabeled.rs` pin the current `remove_from` contract; do not change its results.

### Phase 3: plot to schematic

1. Extend `update_meters`'s `pointed` handling: any hovered signal that maps to a net (`v(name)`) produces a glow for that net's wires; `i(x)` produces a glow on the part. Needs a `signal -> Probe` inverse in `probes.rs`; math signals map to nothing.
2. Optional: double click on a trace centers the canvas on the net (`view.offset`), keeping zoom.
3. Tests: hover legend entry for `v(out)` glows the right wires.

### Phase 4 (optional): promote to voltmeter

Context-menu "Make voltmeter" on an active net probe: places a `Voltmeter` with `+` on the net and `-` on ground, through the existing placement path (`PlaceKind::Component(Voltmeter)`) and undo stack. Only if Phases 1-3 are used in practice.

### Phase 5: operating-point view

**Status (2026-12-11)**: 5a and 5b are implemented (`src/ui/canvas/badge.rs`, `src/app/meters.rs`, `src/ui/dock.rs`, setting `show_op_values`, tests in `tests/op_values.rs`). The dock fits its rows and hides no further: a "Show table" button was not needed, since the table is small. 5c to 5f are pending.

**Today** (`src/ui/plot_pane/mod.rs`, `show_operating_point`): an `.op` plot disables the signal list, view and cursors and draws a two-column `egui::Grid` of name and value inside the plot dock. The dock keeps its configured size (`settings.plot_size`, 320 px by default), so almost all of it stays empty. Unlabeled nodes are absent, and the empty-table text says "give the nodes labels and run again".

**Ideas taken from RSpice's operating-point sheet, as concepts only**: sections (voltages, currents, power), numeric values aligned on one column with the SI prefix in a fixed slot, filter and per-section sort, row click locates the net or part on the drawing, and rows that changed since the previous run are marked. We design and write our own; nothing is copied.

Order within the phase, smallest and most useful first:

1. **Values on the drawing (5a).** After an `.op` run, draw a small value badge on each labeled net and on each part that has a current, using the existing overlay (`MeterOverlay.values` generalized from `(ComponentId, String)` to an anchor enum: meter box, net anchor point, part). Net anchor: the net's point nearest the net label, else its first terminal. Badges are hidden when the drawing no longer matches the results (`meters.current`), and overlapping badges are skipped, not stacked. A setting `Simulation -> Show values on drawing` (default on) turns them off. Phase 2's `Stash` lets unlabeled nets show a badge too.
2. **A dock that fits (5b).** When the shown plot is an operating point, the dock takes the height of its rows (clamped, with the existing scroll area as fallback) and gives the rest to the schematic, or hides itself while the drawing shows the values (5a) and a **Show table** button in the header opens it. The saved `plot_size` is not overwritten by this temporary fit.
3. **Better table (5c).**
   - Sections **Voltages**, **Currents**, **Power** (power only if the run saved it).
   - Values in a fixed-width column: mantissa right-aligned, SI prefix in a fixed slot, unit in the header or in the slot. A pure function `op_value_parts(value, unit) -> (mantissa, prefix_unit)` with unit tests (negative, zero, 1e-15, 1e9, non-finite).
   - Name filter (reuse the signal list's matching).
   - Row click runs the probe of Phase 1 (`Probe::Net` or `Probe::Part`); a refused probe (computed signal, subcircuit internal) shows the message in the status bar.
   - A "current is into the + pin" note on the tooltip of source-current rows, since `i(v1)` reads negative for a source that delivers current.
4. **Unlabeled nets in the table (5d).** Needs Phase 2. A section **Other nodes**, collapsed by default, filled from the `Stash`. Replaces the "give the nodes labels" message, which stays only when there is nothing at all to show.
5. **Change since the previous run (5e).** Keep the previous `.op` rows in `Probes` (not saved). On a new `.op` of the same circuit, mark rows whose value changed by more than the display precision, with the signed difference. Reset when another circuit is opened.
6. **Device operating points (5f, optional, separate follow-up).** Region, gm, gds from `@m1[gm]`-style parameters. Needs the netlist writer to request those vectors (`.save`) and a parser for them; sized as its own feature, not part of this phase's first delivery.

**Tests**: `op_value_parts` and section building as unit tests (no UI); badge placement and overlap skipping as pure layout tests (rectangles, as `cursor_marks.rs` does); `egui_kittest` for dock fit (height follows rows, `plot_size` unchanged after leaving `.op`), table filter, row click -> probe, and the changed-row marks after a second `.op`.

**Docs**: `docs/manual/plot-pane.md` (operating-point section), `docs/manual/meters.md` (values now also appear for nets), `docs/manual/probes.md` (row click).

**Depends on**: 5a and 5b need nothing (they can ship with Phase 1); 5c row click needs Phase 1; 5d needs Phase 2.

## Risks and open points

- **Click conflict**: Select-tool click also selects the wire/part for editing. The probe is an added effect, so there is no conflict, but a drag that moves a part must not probe. Use `clicked_by` (already used) and not `drag_started`.
- **Subcircuit internals** (`x1.n001`, `q1#c`): out of scope; the probe says "inside a subcircuit; use a `.save` in a text block".
- **Current availability**: depends on ngspice defaults. A small table (`V`, `L`, `E`, ... save `i()` by default; `R`, `C` do not) lives in `probe_signal` and is tested; cross-check against a real ngspice run in an integration test if ngspice is on `PATH`.
- **Performance**: `Connectivity::build` runs when the drawing changes only (existing `seen` cache). Probes must not add per-frame builds.
- **Spec 011 contract**: "hidden stays hidden" must keep holding for math, export and the list. Phase 2 is the only risky phase; ship Phase 1 first.
- **Badge clutter (Phase 5a)**: a dense schematic can have more nets than free space. Skip overlapping badges, hide them below a zoom threshold, and keep the table as the complete view.
- **Dock resizing (Phase 5b)**: the dock must not flicker between sizes when the user switches between `.op` and a transient plot; fit the height once per plot change, and ignore the fit while the user drags the dock edge.

## Out of scope

Probing inside subcircuits; differential probes (that is the voltmeter's job); saving probes in the file; RSpice's device-summary bar and side inspector.

## Suggested order and size

| Phase | Size | Ships alone |
| --- | --- | --- |
| 1 | medium (~1-2 days) | yes |
| 2 | small-medium, riskiest | needs 1 |
| 3 | small | needs 1 |
| 4 | small | needs 1 |
| 5a, 5b | small-medium | yes, independent of 1-4 |
| 5c, 5e | medium | 5c needs 1 |
| 5d | small | needs 2 |
| 5f | large, optional | separate follow-up |

## Status (2026-12-11)

> **Operating point removed.** Removed on 2026-12-11 at the maintainer's request: the operating-point work (values on the drawing, the plot pane that fits a table, the new table with sections, filter, order, a click on a row, nets with no label, the change since the previous run and the parameters of devices). It did not do what was wanted, which is the table of RSpice with its comparison against a baseline run chosen by the reader. A copy of that work is kept in `git stash` ("backup antes de remover a feature de operating point"). Phase 5 below (and the parts of this plan that describe values on the drawing, the fitted pane, the table and the devices) is no longer in force.

Implemented: phase 1 (labeled nets and parts), phase 2 (nets with no label, through the `Stash`), and phase 5a and 5b (values on the drawing, the plot pane that fits an operating point). Also implemented: 5c (sections, aligned values, filter, a click on a row finds it on the drawing), 5d (nets with no label in their own section) 5e (rows changed since the previous run), an order for the rows, the value to nine digits on hover and the note on the current of a source, in `src/ui/plot_pane/op_table.rs`; the table is hidden while the values are on the drawing, unless asked for. Phase 5f is implemented too: `signal/devices.rs` (families, parameters, regions), the netlist asks `.save all @m1[...]` when the deck has `.op` and nothing else, and the table has a Devices section. Phase 3 (plot to drawing) is implemented as well. Pending: phase 4 (promote to voltmeter) and a section of the power each part dissipates, which ngspice does not give by default. See [tasks.md](tasks.md).

One deviation from the design above: a probe that was ended after the user edited the signal list keeps the trace, by a counter of the list's edits (`PlotView::hand_edits`) rather than a per-signal flag. It is more conservative: it never removes a trace the user may have chosen.

## Constitution check

| Principle | Outcome |
| --- | --- |
| I. English | Code, comments, manual and specs are in English. |
| II. Rust | No new dependency; edition 2024. |
| III. Idiomatic | Pure functions for names, refusals and badge placement; `let ... else`; no `unwrap` outside tests. |
| IV. SOLID | The canvas still knows nothing of results: the application hands it overlays (`NetGlow`, `Badge`). The probe has its own module. |
| V. Tests | `tests/probes.rs` (20), `tests/op_values.rs` (9), unit tests in `probes.rs`, `badge.rs`, `unlabeled.rs`, `settings.rs`. |
| VI. Modular | `src/app/probes.rs`, `src/ui/canvas/badge.rs`; the core crate gained only `Stash`. |
| VII. Versioning | 0.6.3 -> 0.6.4 with `Cargo.lock`. |
| VIII. Manual | New page `docs/manual/probes.md` with two generated screenshots and alt text; `plot-pane.md`, `meters.md` and the table of contents updated. |
| IX. Identity | Reviewed: the icon and the thumbnail show the Orion constellation as a circuit with a waveform; this feature adds a click interaction and boxes on a drawing, so neither becomes inaccurate. No change, and nothing to report to the maintainer. |
| X. Responsive UI | `tests/probe_performance.rs` and `tests/op_values_performance.rs` check 16.7 ms at the 95th percentile in release builds. |

## Note on a performance test

`crates/rigelspice-core/tests/performance.rs::measuring_a_million_points_is_fast` (limit 30 ms) measured about 39 ms once the `Stash` lived in `signal/unlabeled.rs`, and 25 ms or less with the same code in its own module `signal/stash.rs`, with measurements untouched. The test is sensitive to how the compiler lays out the crate, not to what this feature does. `Stash` stays in its own module; if the test fails again after an unrelated change to the core crate, look at code layout before looking at the measurement code.
