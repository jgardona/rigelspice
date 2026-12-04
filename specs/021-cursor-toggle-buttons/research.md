# Research: Cursor Toggle Buttons

No open unknowns.

## Where the button state lives

- **Decision**: Derive it from the cursor: toggled means the cursor exists.
- **Rationale**: Keys, dragging, Clear cursors, new results and Y cursor removal stay in step
  without extra code (FR-002).
- **Alternatives**: A stored flag per button, which could disagree with the plot.

## Which widget

- **Decision**: `egui::Button::new(label).selected(placed)`, in one helper used by both views.
- **Rationale**: Keeps the button frame, uses the theme's selection color
  (`src/ui/theme.rs`), and egui 0.37 reports the selected state to accessibility and tests.
- **Alternatives**: `toggle_value`, used by **Spectrum**, has no frame while off, so the four
  buttons would stop looking like buttons.

## Removal

- **Decision**: Set the cursor to `None`, and end a drag of that cursor.
- **Rationale**: Attachment and snapping are part of the X cursor and go with it. Ending the drag
  stops it from putting the cursor back.
- **Alternatives**: Hiding the cursor and remembering its position; the spec excludes this.

## Y cursors removed with their plot

- **Decision**: Request a repaint when pruning removes a Y cursor.
- **Rationale**: Pruning runs after the header is drawn, so the button would otherwise lag.
- **Alternatives**: Pruning before the header, which needs the traces built earlier in the frame.
