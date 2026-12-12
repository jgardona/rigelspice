# Data Model: Simulation List in the Bottom Panel

No stored data. All state is in memory and already exists, except the list input.

## ResultsList (new, input of the bottom panel)

| Field | Meaning |
| --- | --- |
| `names` | The name of each plot of the shown results, in the order of the result set. Empty when there are no results. |
| `shown` | Index into `names` of the result shown (`PlotView::plot_index`, clamped). Ignored when `names` is empty. |

Rules:
- Rebuilt from the result set every frame by reference; no copy of the results.
- `shown` is valid whenever `names` is not empty (`on_new_results` already clamps it).
- An entry is an operating point when its plot `is_operating_point()`; the application, not the list, knows this.

## Command::ShowResult(index)

Raised by a click on an entry. Handled by the application: `PlotView::select_plot(index)`, then the tab and pane effects of R3 and R5.

## PlotView (existing)

`plot_index` stays the single result shown. `select_plot(index)`: no-op if `index` is out of range or equals `plot_index`; otherwise sets `plot_index`, `reset = true`, `last_x_range = None`.

## State transitions

| Event | Effect |
| --- | --- |
| New run succeeds | list rebuilt; `plot_index` kept if still valid, else 0 |
| Click on a plot entry | that plot shown; plot pane made visible; view reset |
| Click on the operating point entry | Operating Point tab shown if the panel is open; plot pane not drawn |
| Run fails or no run | list empty |
