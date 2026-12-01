# Export

[← Table of contents](README.md)

The **Export** menu of the plot header saves your results.

![The open Export menu with the entries for data and for an image](images/export-controls.png)

## Data

- **Data (whole result)…** writes every sample.
- **Data (measurement window)…** writes the samples between the X cursors, or in the visible
  range.

The file is CSV (comma-separated values) that spreadsheets and scripts read:

- the first column is the X value (time, frequency in hertz, or the swept value)
- then one column for each shown signal, headed by its name and unit
- numbers keep their full precision and use `.` as the decimal separator
- values that are not numbers are left empty

AC signals are exported as the [AC view](plot-pane.md#ac-results) shows them: the magnitude in dB or
as it is, the phase, or both, in columns such as `v(out) magnitude (dB)`, `v(out) magnitude (V)`
and `v(out) phase (°)`.

## Image

**Image…** saves the plots as a PNG picture as they appear on screen, with axes, legend and
cursors, at the screen's resolution. The pointer readout is left out. In the
[spectrum view](math-and-spectrum.md#spectrum), only the image can be exported.

The status bar confirms a successful export; a failure shows the file and the reason.
