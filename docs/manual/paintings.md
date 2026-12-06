# Paintings

[← Table of contents](README.md)

Paintings are drawings that annotate a circuit: they point out, frame and group parts of it. They
are not part of the circuit. They connect to nothing, ngspice never sees them and your results are
the same with and without them.

![An RC filter annotated with a frame, shaded areas, ellipses, an arrow, a line, a formula, an elliptic arc and a picture, with the Paintings group of the component panel on the right](images/paintings.png)

## The paintings

The **Paintings** group is the last group of the component panel. Scroll the panel to it when the
window is low.

| Painting | What it draws |
|----------|---------------|
| **Line** | a straight line |
| **Arrow** | a line with a head at its end |
| **Ellipse** | the outline of an ellipse |
| **filled Ellipse** | an ellipse filled with light gray |
| **Rectangle** | the outline of a rectangle |
| **filled Rectangle** | a rectangle filled with light gray |
| **Text** | [text](#text) |
| **Elliptic Arc** | a [part of an ellipse](#elliptic-arcs) |
| **Image** | a [picture](#images) |

Lines are drawn in a color that stands out from the canvas in the dark and in the light theme.

## Drawing

1. Click an icon in the **Paintings** group. The hint above the canvas says what to click.
2. Click where the shape starts: the start of a line or arrow, or one corner of a rectangle or of
   the box around an ellipse.
3. Move the pointer. The shape follows it.
4. Click again: the end of the line, the tip of the arrow, or the opposite corner.

Points snap to the grid. The tool stays active, so you can draw the next shape at once. Press
`Esc`, or click the icon again, to stop; this also drops a shape that is not finished. Two clicks
on the same point draw nothing. Paintings are placed by clicking, not by dragging from the panel.

## Text

1. Click **Text** in the **Paintings** group, then click where the text starts.
2. Type the text; it may have several lines. Set **Text Color** with its alpha, **Text Size**
   (1 to 50) and **Rotation Angle** (0 to 359 degrees, counterclockwise).
3. Click **OK**. An empty text is not accepted.

![The text dialog with its preview, the note on the notation, the text, its color, size and rotation angle](images/painting-text-dialog.png)

The text is turned about its upper left corner. `Ctrl+R` turns it by a quarter, and `Ctrl+M` leaves it
readable. **Text** is only a drawing; commands for ngspice go in a
[text block](text-blocks.md).

### Special characters, subscripts and superscripts

| Type | To show |
|------|---------|
| `\tau` | τ |
| `R_{out}` or `V_s` | a subscript |
| `x^{2}` or `x^2` | a superscript |

The names are those of Qucs-S:

- Greek: `\alpha` `\beta` `\gamma` `\delta` `\epsilon` `\zeta` `\eta` `\theta` `\iota` `\kappa`
  `\lambda` `\mu` `\nu` `\xi` `\pi` `\rho` `\sigma` `\tau` `\upsilon` `\phi` `\chi` `\psi`
  `\omega` `\varpi` `\varrho`
- Greek capitals: `\Gamma` `\Delta` `\Theta` `\Lambda` `\Xi` `\Pi` `\Sigma` `\Upsilon` `\Phi`
  `\Psi` `\Omega`
- Units and signs: `\textmu` `\ohm` `\diameter` `\onehalf` `\onequarter` `\twosuperior`
  `\threesuperior`
- Mathematics: `\cdot` `\times` `\pm` `\mp` `\partial` `\nabla` `\infty` `\int` `\approx` `\neq`
  `\in` `\leq` `\geq` `\sim` `\propto`

A name that is not in the list stays as typed.

## Elliptic arcs

An arc is a part of an ellipse. Choose **Elliptic Arc** and click four times:

1. one corner of the box around the whole ellipse
2. the opposite corner; the box needs a width and a height
3. where the arc starts: the pointer's direction from the center, shown by a small circle
4. where it ends

![An elliptic arc with an arrow head showing a loop, and texts with Greek letters, a subscript, a superscript and a quarter turn](images/painting-text-arc.png)

The arc runs counterclockwise when the end angle is greater than the start angle, and clockwise
otherwise, with angles counted from −180 to 180 degrees from the right. Double-click it to set its
line.

## Images

An image painting puts a picture, such as a logo, a photograph or a block diagram, on the canvas.

1. Click **Image** in the **Paintings** group, then click where its upper left corner goes.
2. Click **Browse…** and choose a BMP, GIF, JPEG, PNG or SVG file. It appears at its own size, one
   picture pixel for each tenth of a grid step.
3. Adjust the size and opacity if you like, and click **OK**.

![The image dialog with its preview, the Browse button, width, height, opacity, keep aspect ratio and reset to original dimensions](images/painting-image-dialog.png)

| Control | Meaning |
|---------|---------|
| **Image file** | **Browse…** chooses a picture; the line beside it says whether one is loaded |
| **Width**, **Height** | 1 to 10000, in tenths of a grid step |
| **Opacity** | 100% is opaque; a lower value lets the circuit show through, as for a watermark |
| **Keep aspect ratio** | the height follows the width, also when you drag a corner |
| **Reset to original dimensions** | returns to the size of the picture itself |

The picture is stored inside the circuit file, so the circuit still shows it after the picture file
is moved or deleted. Transparent parts of a picture stay transparent. `Ctrl+R` turns and `Ctrl+M` mirrors the
picture. A picture file may have at most 10 MB; an animated GIF shows its first frame. See
[troubleshooting](troubleshooting.md#a-picture-is-refused) when a picture is not accepted.

## Selecting and deleting

With the **Select** tool:

- Click the line of an outline shape. A filled shape is also selected by a click inside it, and a
  text or an image anywhere within its box.
- A click on a circuit item selects the item, even when a painting covers it. Among paintings, the
  one on top is selected.
- `Shift` + click adds to the selection.
- Dragging over empty canvas selects the paintings that lie entirely inside the area, together
  with the circuit items there. `Ctrl+A` selects everything.

A selected painting is outlined in the selection color and shows square handles. Double-click it
to [change its appearance](#changing-the-appearance). `Del` deletes it, and `Ctrl+Z` brings it
back.

## Moving, resizing and turning

![A selected arrow, rectangle and ellipse, outlined in the selection color with square handles at their ends and corners](images/painting-handles.png)

| To | Do this |
|----|---------|
| move | drag a selected painting, together with the other selected items |
| move one end of a line or arrow | drag the handle at that end |
| resize a rectangle, ellipse, arc or image | drag a corner handle; the opposite corner stays |
| turn by a quarter | `Ctrl+R` |
| mirror | `Ctrl+M` |
| cut, copy, paste | `Ctrl+X`, `Ctrl+C`, `Ctrl+V` |

A handle of a selected painting is taken even when a circuit item lies under it. Dragging a corner
past the opposite one gives the shape between the two corners. Each painting turns and mirrors about
its own box. Pasted copies keep their appearance and drawing order and land two grid steps further
down and right. Each of these is one undo step, and none of them changes the circuit.

## Changing the appearance

Double-click a painting. The dialog shows a preview that follows your changes. **OK** applies them
as one undo step; **Cancel** or `Esc` leaves the painting as it was.

![The dialog of a filled rectangle, with its preview, line width, line color and style, enable filling, fill color and fill style](images/painting-fill-dialog.png)

| Control | Meaning |
|---------|---------|
| **Line Width** | 0 to 100; 0 is the thinnest line |
| **Line Color** | the color button, the alpha and **Default color** |
| **Line Style** | solid, dash, dot, dash dot or dash dot dot line |
| **enable filling** | for rectangles and ellipses; the outline and filled icons differ only in this |
| **Fill Color** | the color button and the alpha of the inside |
| **Fill Style** | solid, seven densities of dots, horizontal, vertical or crossed lines, three kinds of hatching, or no filling |

With **Default color** on, a line takes a color that stands out from the canvas in the dark and in
the light [theme](interface.md#theme). Choosing a color turns it off.

An arrow also has **Head Length**, **Head Width** (from the shaft to each wing tip), both from 0
to 100, and **Arrow head**: two lines or filled.

![The dialog of an arrow, with its head length, head width, line settings and the choice of arrow head](images/painting-arrow-dialog.png)

## Transparency

Every color has an **Alpha** from 100%, opaque, to 0%, invisible. The line and the inside of a
shape each have their own. A low fill alpha highlights a part of a circuit while you still read
what is under it:

1. Choose **filled Rectangle** and draw it over the part.
2. Double-click it, pick a **Fill Color** and set its **Alpha** to about 30%.
3. Click **OK**.

![Two translucent areas, one plain and one hatched, and a wide translucent arrow over an RC filter whose parts stay readable](images/painting-transparency.png)

A line or an inside has the same transparency everywhere, also where an arrow head meets its shaft
or hatching lines cross. The line of a shape lies over its inside. A shape that is fully
transparent can still be selected and edited.

## Order, view and files

Paintings are drawn above the circuit, each one above those drawn before it. **Edit → Fit View**
(`F`) includes them.

They are saved in the circuit file with the rest of the drawing, and the file still runs with
ngspice. A circuit with paintings needs RigelSpice 0.3 or later; see [files](files.md).
