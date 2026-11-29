# UI Contract: Fonts and Dialogs

Sizes are in points. "Window" is the application window's content area. This contract changes only
presentation; the dialog contents and actions of specs 001, 003 and 004 stay in force.

## Typography

- Proportional text, in the interface and on the schematic: Noto Sans, then the default fonts and
  last the monospace font, for characters it lacks.
- Fixed-width text: the present monospace font.
- Text sizes: see the text scale in [data-model.md](../data-model.md). On KDE they follow the
  desktop's font settings, read when the application starts.

## Controls outside dialogs

- Every control reachable at 640 × 420 before this feature stays reachable, by wrapping, scrolling
  or truncation with the full text on hover.
- This holds for each plot dock side, with the signal list open and closed.

## Dialog frame

| Property | Value |
|----------|-------|
| Inner margin | at least 16 |
| Border | 1.5 wide, at least 3:1 contrast against the panel background, in both themes |
| Backdrop (blocking dialogs) | black, alpha 140 |
| Title | heading style, above the body, one line, shortened with the full text on hover |
| Buttons | at least 88 × 32, at least 8 apart |
| Placement | centered; entirely inside the window |

A `short` dialog is as wide as the widest of its title, body and action row, so that the margin
is the same on both sides; its greatest content width is 440, or the number given in the table. A
body with a field over the whole row takes that greatest width.

The body scrolls when it does not fit. Title and action buttons stay in view. A field or button
that receives keyboard focus is scrolled into view.

## Dialogs

| Dialog | Blocking | Size | Body | Actions |
|--------|----------|------|------|---------|
| Error | yes | short | message, wraps | OK |
| Netlist imported | yes | short | summary and notes | OK |
| File opened with warnings | yes | short | warning list | OK |
| Check before simulation | yes | short | warning list | Run anyway, Cancel |
| Unsaved changes | yes | short | question | Save, Discard, Cancel |
| Netlist | yes | reading | fixed-width text filling the body, scrolls both ways | Copy, Close |
| ngspice output | yes | reading | log lines filling the body, scrolls both ways | Close |
| Simulation settings | yes | short, 520 | path field on its own row, Browse… and Use PATH below, resolved path | OK, Cancel |
| Component parameters | yes | short | parameter grid; error texts wrap | OK, Cancel |
| Math signals | yes | short, 520 | signals, fields, help | Add or Apply, Close |
| Node label | no | at least 280 wide, next to the clicked point | field and error | OK, Cancel |

## Keyboard

Unchanged: Escape closes what it closes today, Enter commits the node label, tab order follows the
order of the controls, and canvas shortcuts stay inactive while a blocking dialog is open.

## File chooser

The operating system's file chooser is not changed.
