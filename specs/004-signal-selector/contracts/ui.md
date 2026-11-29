# Contract: Signal Selector UI

Changes to the plot pane header of
[003 ui.md](../../003-oscilloscope-measure-tools/contracts/ui.md). Control names are the accessible
labels that UI tests use. Everything not named here is unchanged.

## Header

Item 1 becomes: plot selector (several plots only), then the **Signals** button. There are no per
signal check boxes in the header. The button is present in the waveform and spectrum views and
absent for operating-point results.

| Control | Visible text and accessible name |
|---------|----------------------------------|
| Signals button | `Signals <displayed>/<available>`, for example `Signals 1/7` |

## Signal list

A popup below the button, or above it when there is no room below. From top to bottom:

| Part | Accessible name | Behavior |
|------|-----------------|----------|
| Filter field, hint `Filter` | `Filter signals` | focused when the list opens; empty on each opening |
| **Show listed** | `Show listed` | displays every listed signal; disabled when none is listed |
| **Hide all** | `Hide all` | hides every signal; disabled when none is displayed |
| Scrolled rows | | headings and signal rows |

Headings: **Voltages**, **Currents**, **Other**, **Math**; only those with listed entries. When the
filter matches nothing the rows are replaced by `No signal matches`.

A signal row, left to right:

1. a color square in the trace color when displayed, otherwise empty space of the same width;
2. a check box labeled `<name>`, or `<name> (unavailable)`, in the normal text color (weak when
   unavailable); a name that does not fit is cut with `…` and shown in full as a tooltip;
3. **Only**, accessible name `Only <name>`.

## Size

- Width: at least 240 points, growing with the longest name, at most the window width.
- Height: at most 400 points and never beyond the window; the rows scroll.

## Closing and keys

| Input | Effect |
|-------|--------|
| Click outside, or the **Signals** button | closes |
| `Escape` | closes, returns focus to **Signals**, and does nothing else |
| `Tab` / `Shift+Tab`, arrow keys | move among filter, buttons and rows; the focused row scrolls into view |
| `Space` / `Enter` on a control | activates it |
| Schematic shortcuts and canvas keys while open | ignored |
| Application shortcuts (Run, Save, …) while open | work; after a run the list shows the new signals |
