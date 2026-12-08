# UI Contract: Oscilloscope Log Grid, Signal Axis Choice, Stable Cursors

## Signal list row

`[swatch] [check] name ........ [Plot ▾] [ L | R ] [Only]`

- The plot selector and the toggle show only on rows whose signal is checked.
- The selector lists *Main*, each stacked plot in use (*Plot 2*, ...) and *New plot*. Choosing one moves the signal there at once; the colour stays.
- The active segment of `[ L | R ]` is highlighted; clicking it does nothing, clicking the other one moves the signal to that side of its plot.
- A side that already holds another unit is disabled; its tip reads "<unit> is on this axis; stack the signal in another plot".
- Accessible names: "Plot of <signal>", "Left axis for <signal>", "Right axis for <signal>"; all focusable, space/enter activates.
- They never hide the name, check box or **Only**; a long name is truncated first.

## Plots

- Each plot has a left axis and a right axis, each labelled with its one unit; an axis appears only with a signal on it. The right axis of a stacked plot zooms and drags like that of the main plot.
- Stacked plots share the X axis, zoom and X cursors; the X axis label shows on the lowest one. Each keeps a minimum height; the pane scrolls when they do not fit.
- A plot with no signal to show is removed; showing a signal placed in it brings it back.
- A log X axis shows decade lines strong and 2–9 lines light; labels at decades (at minor marks when under one decade is visible).
- Cursor lines look as before. Pressing, dragging or releasing a cursor, or pressing keys 1/2 or Shift+1/2, never changes the X or Y range.
- Reset (double click, as today) refits the view.
