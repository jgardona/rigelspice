# Data Model

- **PlotView.pending_slot: Option<PlotSlot>** — the stacked slot of an empty plot made by **New plot**; `None` when there is none. Set by `PlotView::add_empty_plot()` (returns `false`, changing nothing, when one is pending or no slot is free). Cleared by `send_to_plot` when a signal is placed in that slot.
- **free_slot()** — lowest stacked slot with no signal and not pending.
- **PlotBuild** — unchanged; the pending slot yields one with empty `members`.
- **SignalPlacement** — `new_slot` removed; `plots` gains the pending slot (always `Ok`).
- Placements (`BTreeMap<String, Placement>`) unchanged.

State: `none -> pending` (button) `-> none` (a signal sent in; the plot is then an ordinary one and vanishes with its last signal).
