# Data Model: Cursor Toggle Buttons

No new data. Each view already holds two optional X and two optional Y cursors.

| View | X cursor | Y cursor |
|------|----------|----------|
| Waveform (`PlotView`) | position, optional attachment with snapping | position and the plot it belongs to |
| Spectrum (`SpectrumView`) | frequency | level in decibels |

## States of one cursor

| From | Event | To |
|------|-------|----|
| absent | its button, or its key | placed |
| placed | its button | absent |
| placed | its key, or a drag | placed, moved |
| placed | Clear cursors | absent |
| placed (waveform Y) | its plot disappears | absent |

The button is toggled exactly in the placed state. Re-adding with the button uses the default
position, and an X cursor starts unattached.
