# UI Contract: Operating-Point Tab and Retracted Pane

User-visible behavior that tests and the manual rely on. Names in `code` are labels that users see.

## Bottom panel

- Tabs, in this order: **Simulation**, **Operating Point**, **Compiler**.
- **Operating Point** is enabled only while the shown results hold an operating point; otherwise it is greyed with the tooltip "Run a simulation with .op".
- A run that produces an operating point, with the panel open, selects the tab. With the panel retracted, it stays retracted and the status bar says "Operating point ready".
- A click on the tab already shown retracts the panel (spec 020, unchanged).

## Tab content, top to bottom

1. A line with: a **Filter** text box, **Digits** (3 to 9), **Set as reference** (or **Clear reference** and the note "circuit differs" when it applies). There is no title line.
2. Column heads: **Name**, **Value**, **Kind**; with a reference also **Reference**, **Difference**. A click cycles ascending, descending, circuit order; the active head shows an arrow.
3. Sections. Each starts with a clickable line `<Title> (<count>)`; clicking collapses or opens it. Rows are `name | value unit | kind`.
4. A readout line at the foot, only while a row is picked: `<signal> = <exact value with unit>` and a **Copy** button. While nothing is picked the first line ends with the hint "Click a row to read its exact value" and the list has the whole height.

Row marks with a reference: changed rows show the difference in the Difference column and a marker in the row's left edge; new rows are marked **new**; missing rows are greyed and marked **missing**. A row's accessible name is `<name> <value> <unit>` followed by `, changed by <delta> (<percent>)`, `, new` or `, missing`.

Empty states: no visible signals: "No signal to show: give the nodes labels and run again."; filter finds nothing: "No row matches" with a **Clear filter** button.

## Plot pane

- With an operating point chosen in the selector: only the selector row, no title, no rows. With a top or bottom dock its height is the selector row's; with a left or right dock its width is the selector's.
- With any other plot chosen: as today, at the size the designer gave. The retracted state never changes that size.

## Selection and the drawing

- A click on a row selects it: the readout shows, and the net (for `v(...)`) or the part (for `i(...)`) glows in the node probe's color.
- `Esc` (with the tab selected, a selection, and no text box focused), a click on empty table space, or a click on another row releases or moves it. Leaving the tab hides the glow; coming back shows it again.
- A row that has no place on the drawing: the readout shows; the status bar says "Nothing to show on the drawing for <signal>".
- A drawing that no longer matches the results: the readout shows; the status bar says "The drawing changed since this run".

## Persistence

Filter, ordering, collapsed sections, digits and reference live until the application closes (reference: until another file opens). None is written to the project or the settings file.

## Accessibility

Rows and heads expose their text and role to the accessibility tree, as the bottom panel's tabs already do (`WidgetInfo` use in `bottom_panel.rs`), so that tests find them by label.
