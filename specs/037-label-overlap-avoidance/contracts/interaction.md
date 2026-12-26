# Contract: Interaction with Labels (Select tool)

Hit order, topmost first: node label dot, label text, component symbol, junction, wire, text block.

| Action | On component or meter text | On node label text | On node label dot |
|--------|----------------------------|--------------------|-------------------|
| Click | Selects the component. No probe | Selects and probes, as today | Same as text |
| Double-click | Opens the component's parameters | As today | As today |
| Drag | Moves only the text | Moves only the text | Moves the anchor, as today |

- A text drag snaps to tenths of a grid unit and is one undo step; a drag that ends where it began
  records nothing.
- Undo returns the text to where it was before the drag, automatic included; redo moves it again.
- Other tools ignore label text; the Wire tool still starts and ends on grid points.
- A drag that starts on a terminal still draws a wire.
