# The Window

[← Table of contents](README.md)

| Area | Where | What it holds |
|------|-------|---------------|
| Menu bar | top | **File**, **Edit**, **Simulation** and **Help** |
| Canvas | middle | your schematic |
| Component panel | right | an icon for every [component](components.md) and tool |
| Plot pane | above the canvas by default | the [results](plot-pane.md), after a simulation |
| Status bar | bottom | what the program is doing, and the grid point under the pointer |

The window title shows the name of the file, with `*` while there are unsaved changes.

## Menus

- **File**: new, open, save and exit. See [files](files.md).
- **Edit**: undo, clipboard, rotate, mirror and fit view. See [editing](editing.md).
- **Simulation**: run, stop, netlist, output log, the plot pane and settings. See
  [simulation](simulation.md).
- **Help**: this manual and the installed version.

## Help

Choose **Help → User Manual**, or press `F1`, to open this manual in your web browser. The status
bar shows the address. The same menu shows the version of RigelSpice you are running.

![The open Help menu with the entry User Manual and the installed version](images/help-menu.png)

The online manual describes the newest version. If its version, shown at the top of the
[table of contents](README.md), is newer than yours, some things may differ. The manual that
matches your copy of the source is in its `docs/manual` folder.

If no web browser can be opened, a dialog shows the address. **Copy address** puts it on the
clipboard so that you can open it yourself.

![The dialog that appears when the browser cannot be opened, showing the address of the manual and a Copy address button](images/manual-address.png)

## Text size

The interface uses the Noto Sans font, which comes with the program. On KDE Plasma, the text sizes
follow your general, fixed-width and smallest readable font settings; titles are a third larger
than body text. The settings are read when RigelSpice starts, so restart it after changing them.
Other desktops get the default sizes.
