# Contract: Paintings User Interface

## Component panel

A **Paintings** group follows **Controlled**, four 40-point buttons per row, in this order:
**Line**, **Arrow**, **Text**, **Ellipse**, **filled Ellipse**, **Rectangle**,
**filled Rectangle**, **Elliptic Arc**, **Image**. Each has its own drawn icon, its name as
tooltip and accessible name, and the same selected look as other entries. Clicking the active
entry again returns to **Select**. These entries cannot be dragged onto the canvas. None has a
keyboard shortcut.

## Placing

| Tool | Hint above the canvas |
|------|------------------------|
| Line, Arrow | `<name> — click the start, then the end, Esc to stop` |
| Rectangle, Ellipse | `<name> — click one corner, then the opposite one, Esc to stop` |
| Elliptic Arc | `Elliptic Arc — click two corners, then where the arc starts and ends, Esc to stop` |
| Text, Image | `<name> — click where it goes, Esc to stop` |

- Points snap to the grid. The preview follows the pointer in the final appearance. For the arc,
  the third step shows the whole ellipse and a mark at the start point.
- A finished shape is one undo step, is selected, and the tool stays active.
- **Text** and **Image** open their dialog on the click; **Cancel** places nothing.
- `Esc`, `W`, `L` or another panel entry discards an unfinished shape.
- `R` and `M` do nothing while a painting tool is active.

## Selecting and editing (Select tool)

- Priority on a click: a handle of a selected painting, then circuit items, then paintings, the
  topmost first.
- Near the line means within 0.4 grid steps plus half the line width. Filled rectangles and
  ellipses are also hit inside; text and images anywhere inside their rotated bounds. Disabled
  filling and the pattern **no filling** count as an outline.
- Area selection takes a painting whose bounds lie entirely inside.
- A selected painting shows an opaque highlight in the selection color along its outline (a box
  for text and images) and square handles of 8 points, whatever its transparency.
- Dragging a handle resizes with a live preview and is one undo step.
- Move, rotate, mirror, delete, cut, copy, paste, select all, undo and redo behave as for other
  items and apply to mixed selections.
- Double-click opens the properties dialog.
- **Fit View** includes paintings.

## Dialogs

Shared frame of the application dialogs, with **OK** and **Cancel**. `Esc` cancels. **OK** applies
all changes as one undo step; unchanged values record none.

| Title | Controls |
|-------|----------|
| **Edit Line Properties**, **Edit Arc Properties** | Line Width, Line Color, Line Style |
| **Edit Rectangle Properties**, **Edit Ellipse Properties** | the line controls; **enable filling**, Fill Color, Fill Style (the last two disabled while filling is off) |
| **Edit Arrow Properties** | Head Length, Head Width, Line Width, Line Color, Line Style, Arrow head (two lines, filled) |
| **Edit Text Properties** | a note on `\tau`, `_{..}` and `^{..}`; multi-line text; Text Color; Text Size; Rotation Angle |
| **Image Properties** | Image file with **Browse…** and a status line; Width; Height; Opacity; **Keep aspect ratio**; **Reset to original dimensions** |

- A **color control** is: a color button, an **Alpha** slider from 0% to 100% (100% is opaque) and,
  for line and text colors, a **Default color** check box that follows the theme. Choosing a color
  clears the box.
- Every dialog except **Image Properties** shows a **preview** of the painting over a patterned
  background, drawn as on the canvas, updating while values change. The image dialog previews the
  chosen picture with its opacity.
- Numbers are limited to their ranges.
- **Edit Text Properties** with empty text: **OK** shows `The text must not be empty!` and keeps
  the dialog open.
- **Keep aspect ratio** on: changing the width sets the height, which cannot be edited.
- **Browse…** filter: `Images (*.bmp *.gif *.jpg *.jpeg *.png *.svg)`. A new file sets width and
  height to its original size.
- Image problems are shown in the dialog and keep it open: `The picture is larger than 10 MB.`,
  `Cannot read the file: <reason>`, `This is not a picture RigelSpice can read.` **OK** without a
  picture shows `Choose a picture first.`

## Drawing

- Order: grid, circuit items, paintings, previews and selection marks, hint.
- Line and fill are separate layers, the line above. Each layer has one uniform transparency.
- A picture that cannot be decoded is a crossed box.
