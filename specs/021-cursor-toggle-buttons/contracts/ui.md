# UI Contract: Cursor Buttons

Applies to the header of the waveform view and of the spectrum view.

| Label | Hover text |
|-------|------------|
| X1 | Add or remove X cursor 1 (key 1 places it) |
| X2 | Add or remove X cursor 2 (key 2 places it) |
| Y1 | Add or remove Y cursor 1 (Shift+1 places it) |
| Y2 | Add or remove Y cursor 2 (Shift+2 places it) |

- Toggled (drawn and reported to accessibility as selected) exactly when the cursor exists in the
  view on screen.
- Click when not toggled: add at the default position, a sixth of the visible range before
  (cursor 1) or after (cursor 2) its center.
- Click when toggled: remove that cursor only.
- Labels, order and the **Clear cursors** button are unchanged.
