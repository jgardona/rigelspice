# The Window

[← Table of contents](README.md)

| Area | Where | What it holds |
|------|-------|---------------|
| Menu bar | top | **File**, **Edit**, **Simulation**, **Theme** and **Help** |
| View tabs | above the canvas | **Schematics** and the [Symbol Editor](symbol-editor.md) |
| Canvas | middle | your schematic, or the symbol that you edit |
| Component panel | right | an icon for every [component](components.md), tool and [painting](paintings.md); in the Symbol Editor, the symbol tools |
| Plot pane | above the canvas by default | the [results](plot-pane.md), after a simulation |
| [Bottom panel](simulation.md#the-bottom-panel) | under the canvas | the **Simulation** tab with its buttons, status and log, the **Results** tab with the list of results and the operating-point table, and the **Compiler** tab |
| Status bar | bottom | what the program is doing, and the grid point under the pointer |

The window title shows the name of the file, with `*` while there are unsaved changes.

## Menus

- **File**: new, open, save and exit. See [files](files.md).
- **Edit**: undo, clipboard, rotate, mirror and fit view. See [editing](editing.md).
- **Simulation**: run, stop, netlist, output log, the plot pane and settings. See
  [simulation](simulation.md).
- **Theme**: dark, light, or as your desktop says. See [theme](#theme).
- **Help**: this manual and the installed version.

## Theme

Choose the appearance of the whole window in the **Theme** menu. It changes at once and is
remembered the next time RigelSpice starts.

![The open Theme menu with the choices System, Dark and Light, one of them marked](images/theme-menu.png)

| Choice | Appearance |
|--------|------------|
| **System** | light or dark as your desktop prefers; this is the choice at first |
| **Dark** | light text on a dark background |
| **Light** | dark text on a light background |

With **System**, RigelSpice follows your desktop: it starts light on a light desktop and dark on a
dark one, and changes with it while it runs. On Linux it asks the desktop portal
(`xdg-desktop-portal`), which KDE Plasma, GNOME and other desktops provide. It uses RigelSpice's
own light or dark colors, not the colors of your desktop theme. If the desktop states no
preference, or there is no portal, the window is dark.

![The RigelSpice window in the light theme, with a plot of a filter above its schematic](images/light-theme.png)

In both themes buttons have a blue border, and a button turns a stronger blue under the pointer.
What is chosen, such as the tool in the **Components** panel or a part in a list, is filled blue
with white text. So is the button that confirms a dialog, such as **OK**, **Save** or
**Run anyway**. The text field that you are typing in is outlined in blue.

The theme changes only how things look, not your circuit. Colors that you chose for
[paintings](paintings.md) stay; lines and text with the default color follow the theme.

## Help

Choose **Help → User Manual**, or press `F1`, to open this manual in your web browser. The status
bar shows the address. The same menu shows the version of RigelSpice you are running.

![The open Help menu with the entries User Manual and About RigelSpice and the installed version](images/help-menu.png)

The online manual describes the newest version. If its version, shown at the top of the
[table of contents](README.md), is newer than yours, some things may differ. The manual that
matches your copy of the source is in its `docs/manual` folder.

If no web browser can be opened, a dialog shows the address. **Copy address** puts it on the
clipboard so that you can open it yourself.

![The dialog that appears when the browser cannot be opened, showing the address of the manual and a Copy address button](images/manual-address.png)

Choose **Help → About RigelSpice** to see the icon of RigelSpice, the version, the author, the license of RigelSpice and
the components it uses, each with its license. Scroll to read the whole list. **Close** or `Escape`
closes the dialog and leaves your work as it was.

![The About RigelSpice dialog with the application icon beside the version, the author, the license and the first entries of the list of components](images/about-dialog.png)

## Text size

The interface uses the Noto Sans font, which comes with the program. On KDE Plasma, the text sizes
follow your general, fixed-width and smallest readable font settings; titles are a third larger
than body text. The settings are read when RigelSpice starts, so restart it after changing them.
Other desktops get the default sizes.
