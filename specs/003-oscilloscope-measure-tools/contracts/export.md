# Contract: Export

## CSV data

- UTF-8, comma separated, `\n` line ends, one header line.
- First column: the X scale. Then one column per displayed trace, in display order.
- Header cell: `name (unit)`; `name` alone when there is no unit. AC traces are named as shown,
  for example `v(out) magnitude (dB)` and `v(out) phase (°)`.
- A cell containing a comma, quote or line break is quoted, with quotes doubled (`v(a,b)`).
- Numbers use the shortest digits that read back as the same double, `.` as decimal separator, no
  digit grouping; plain decimals from 1e-5 up to 1e17, an exponent outside that range. X of AC data is frequency in hertz, not its logarithm.
- Non-finite values are empty cells.
- Rows are every sample in the simulator's order. "Measurement window" keeps the samples with X in
  the window, without interpolated edge rows.

## PNG image

The plot area as on screen, including axes, legend, cursors and cursor labels, without the signal
list or readout panel, at the screen's pixel resolution. In stacked view all plots are included.

## Errors

A failed write names the file and the reason in a message; the view is unchanged.
