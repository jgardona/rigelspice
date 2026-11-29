# Contract: Application Interface

## Help menu

A fourth menu, **Help**, after **Simulation**.

| Entry | Shortcut | Enabled | Action |
|-------|----------|---------|--------|
| **User Manual** | `F1` | always | opens the online manual |
| `RigelSpice <version>` | — | no (text only) | shows the installed version |

`F1` works also while a text field has the focus. Like the other shortcuts, it does nothing while
a modal dialog is open.

## Opening the manual

- Address: `https://github.com/jgardona/rigelspice/blob/master/docs/manual/README.md`
- Success: the status bar shows `Opening the user manual: <address>`.
- Failure: the **Cannot open the user manual** dialog shows the reason, the address as selectable
  text, **Copy address** and **OK**. **Copy address** puts the exact address on the clipboard and
  leaves the dialog open. **OK** and Escape close it. It follows the sizing rules of the other
  short dialogs (feature 005).

## Window identity

| Property | Value |
|----------|-------|
| application identifier | `rigelspice` |
| window icon | `assets/identity/icons/rigelspice-256.png`, embedded |
| window title | unchanged (`RigelSpice — <name>[*]`) |
| settings folder | unchanged (`~/.local/share/rigelspice`) |
