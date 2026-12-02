# UI Contract: About Dialog

## Menu

**Help** holds, in order: **User Manual** (`F1`), **About RigelSpice**, a separator, the disabled
version line. **About RigelSpice** has no shortcut and is always enabled.

## Dialog

- Title: **About RigelSpice**
- Body, in order (the application icon, 64 points, with the text alternative **RigelSpice icon**,
  stands to the left of items 1–4):
  1. `RigelSpice <version>`
  2. the description
  3. `Author: Julio C. B. Gardona`
  4. `License: GPL-3.0-or-later`
  5. a separator and the heading **Components**
  6. one entry per credit of [data-model.md](../data-model.md), in that order: name and license on
     one line, the role below
- Action: **Close** (primary button).

## Behavior

- Blocking, at most 440 points of content width, never larger than the window; the body scrolls
  and **Close** stays in view.
- **Close** and `Escape` close it. `Escape` does not also drop the tool in use or the selection.
- Opening and closing change neither the document, its unsaved state, the selection nor results.
- A running simulation continues; a failure that happens meanwhile does not replace the dialog.
- No text of the dialog contains "Qucs".
