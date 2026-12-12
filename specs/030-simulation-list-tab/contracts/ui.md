# UI Contract: Simulation List in the Bottom Panel

## Tab strip

Simulation, **Results**, Operating Point, Compiler, in that order. The retract arrow is laid out first and stays in view when the tabs do not fit.

## Simulation tab (top to bottom)

Unchanged: Simulate and Stop buttons, separator, status line, separator, log. It has no list.

## Results tab

- A table like that of the Operating Point tab: heads **Name** and **Kind** (transient, ac, dc sweep, operating point, spectrum, other), then one full-width row per result of the last run, in the order the run produced them. The row shown is filled with the selection color; a hovered row is lightly filled.
- Clicking a row raises `Command::ShowResult(index)`; clicking the row shown does nothing.
- Only the rows in view are laid out; the list scrolls when long; the full name is on hover.
- Accessible: each row is a selectable button named by the result's name.
- With no results the tab says "Run a simulation to see its results here."

## Plot pane

- No combo box and no other control that chooses the result.
- Header: signals, Math, View, cursors, measurements, export, as before.
- While an operating point is the result shown: the pane is not drawn, and its size setting is untouched.

## Effects of ShowResult

| Entry | Effect |
| --- | --- |
| Plot | `plot_index` changes, view reset, `plot_visible = true`, plot pane shown at the designer's size |
| Operating point | `plot_index` changes, Operating Point tab selected when the bottom panel is open, plot pane not drawn |

## Unchanged

Run/Stop commands, the Operating Point and Compiler tabs, probes, meters, export, menus.
