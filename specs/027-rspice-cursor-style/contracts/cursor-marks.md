# Contract: Cursor Marks on a Plot

This is what a user sees and can do. Sizes are in points, at the app's current scale. "First color" and "second color" are defined in [trace-colors.md](trace-colors.md).

## Lines

| Cursor | Color | Line |
|--------|-------|------|
| X1 | first | vertical, full plot height |
| X2 | second | vertical, full plot height |
| Y1 | first | horizontal, full plot width |
| Y2 | second | horizontal, full plot width |

Every line is solid, opaque, one device pixel wide, and lies on the pixel grid. It is clipped to the plot area and is not a plot item: it is absent from the legend and from automatic bounds.

## X cursor tab (in view)

- **Shape**: a filled rectangle, 13 high, with a width of the text plus 3 on each side (at least 14) and a corner radius of 1. Its fill is the cursor's color.
- **Text**: "X1" or "X2", monospace 9, in the plot background color, centered in the rectangle.
- **Position**: the top of the plot area, centered on the line, shifted inward if it would cross a side.
- **Overlap**: if X1's and X2's tabs would overlap, X2's tab sits one tab height + 1 lower.
- **Stacks**: drawn only on the topmost plot of a stack.
- **Accessibility**: the tab exposes the text "X1" or "X2" as drawn text. It has no widget of its own; dragging near the line moves the cursor as before.

## X cursor tab (out of view)

- **When**: shown when the cursor is before or after the visible X range (topmost plot only).
- **Look**: same size, colors and font as the in-view tab. The text is "‹X1" on the left and "X2›" on the right (ASCII `<` and `>` if the font lacks the glyphs).
- **Position**: top-left or top-right corner of the plot area. A second tab on the same side sits next to the first, 2 apart.
- **Widget**: a button with the accessible label "Bring X1 into view" (or X2).
- **Hover**: a hand pointer and the tip "X1 is before the view: click to center on it", or "after".
- **Click**: the visible X window keeps its width (in plot coordinates; decades on a log axis) and centers on the cursor. The cursor's tab then becomes an in-view tab.

## Y cursor label

- **Text**: "Y1 <level>" or "Y2 <level>", where `<level>` is formatted exactly as the readout's Y1/Y2 line (engineering notation, unit of the plot's left axis; dB on the spectrum).
- **Font and color**: monospace 9, in the cursor's color, with no background box.
- **Position**: left edge + 4. Its bottom sits 3 above the line, or its top 3 below the line if there is no room above.
- **Overlap**: if Y1's and Y2's labels would overlap, Y2's moves right by Y1's width + 6.

## ΔY mark

- **When**: drawn only when Y1 and Y2 belong to the same plot.
- **Shape**: a vertical stroke at right edge − 10, between the two levels (clamped to the plot), with horizontal end ticks 3 to each side. Color is strong text color, width 1.
- **Text**: "ΔY <Y2 − Y1>", signed and formatted as the readout's ΔY, right-aligned 5 left of the stroke and centered between the levels.

## Removed

The translucent boxes behind the cursor names, and the 80% opacity white or black lines.

## Unchanged

- **Interaction**: placing, dragging (within 6 of a line), snapping, attaching, keys 1/2 and Shift+1/2, the toggle buttons, the readout contents and measurements.
- **Images**: exported images are a crop of the screen, so they show the marks as drawn.
