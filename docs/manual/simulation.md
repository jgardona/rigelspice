# Simulation

[← Table of contents](README.md)

## Running

Press **Simulate** in the [bottom panel](#the-bottom-panel), press `F5`, or choose
**Simulation → Run**. RigelSpice writes the netlist to a temporary folder and runs ngspice on it.
The panel and the status bar say whether the simulation is running, succeeded or failed. **Stop**,
`Shift+F5` or **Simulation → Stop** stops it at any time.

You can keep working while it runs; one simulation runs at a time.

## Checks before a run

RigelSpice warns you about likely mistakes:

- the circuit has no ground
- a terminal is not connected
- there is no analysis command
- both control terminals of a current-controlled source are on one node
- a behavioral source reads a node that does not exist
- a semiconductor names a model that nothing defines
- a current-controlled switch names a voltage source that does not exist

![The warnings shown before a run of an unfinished circuit, with the buttons Run anyway and Cancel](images/run-warnings.png)

**Cancel** lets you fix the circuit; **Run anyway** sends it to ngspice as it is. Some problems
stop the run outright, such as two different labels on one node or an empty required value.

## The netlist

**Simulation → Show Netlist** (`Ctrl+L`) shows the text that ngspice receives, with a **Copy**
button. It is useful to check how the drawing was understood.

![The netlist of the low-pass filter](images/netlist-view.png)

Nodes you did not label get names such as `n001`. The
[plot pane](plot-pane.md#which-signals-are-listed) does not show their voltages; the output log,
which is ngspice's own text, may name them.

## The bottom panel

The panel under the schematic has four tabs. **Simulation** holds, from top to bottom:

- **Simulate** and **Stop**. Only the one that can be used is enabled.
- The status of the current or last run, with a mark, and the reason of a failure. While ngspice
  reports how far an analysis has come, its latest report is shown here.
- The [output log](#the-output-log).

**Results** holds the [list of the results of the last run](#choosing-the-result-to-show), to choose the one to show, and, at its right, the [operating-point table](#the-operating-point-table) of an `.op` run.

**Compiler** is not available yet.

To give the schematic more room, click the arrow at the right of the tabs, or the tab you are
looking at. Only the tabs remain; click one to bring the panel back. Drag the upper edge to change
its height. RigelSpice remembers both the next time it starts. Starting a simulation opens the
panel.

## Choosing the result to show

A run can produce several results, for example a transient analysis and an operating point when
the drawing has both `.tran` and `.op`. The **Results** tab lists them as a table like that of the operating point, with the **Name** of
each result and its **Kind** (transient, ac, operating point and so on), in the order the run
produced them. The row shown is filled; click another to show it.

![The Results tab: a row for each result of the run, the operating point filled as the one shown](images/results-tab.png)

- A plot (transient, AC, DC sweep and so on) is shown in the [plot pane](plot-pane.md), which
  opens if you had hidden it, with its view reset.
- The operating point is the table at the right of the list, which is always in view; choosing it hides the plot pane, which has nothing to plot for it.

The list scrolls when it is long. A run with one result
lists it too, so that you can see what was run. Running again keeps your choice when that result
is still there; otherwise the first result is shown.

## The operating-point table

After a run with `.op` the panel opens on its **Results** tab, with the table at the right of the list (a retracted panel stays
retracted, and the status bar says that the operating point is ready). The table has one row per
signal, in sections: **Node voltages**, **Branch currents** and **Other**. Click a section's title
to collapse or open it. Each row shows the signal, its value with the unit, and its kind; the
values line up on the decimal point. Only the signals the [signal list](plot-pane.md#which-signals-are-listed)
offers are rows.

![The Results tab with a row of the operating-point table picked: its net glows on the drawing and its exact value is under the table](images/operating-point-tab.png)

- **Click a row** to read its exact value, to twelve digits, under the table (**Copy** puts it on
  the clipboard), and to see its place on the drawing: the wires of a net, or the part of a
  current, stand out. Click another row to move it, click empty space in the table or press `Esc`
  to let go. Leaving the Results tab hides the glow; coming back shows it again. Drag the divider between the list and the table to give more room to one of them. A run without `.op` says so at the right of the list. If the signal has no place
  on the drawing, or the drawing changed since the run, the status bar says so.
- **Filter** shows only the rows whose name has a word that starts with what you type, ignoring
  case: `out` finds `v(out)` and not `v(about)`.
- A click on **Name**, **Value** or **Kind** orders the rows, ascending, then descending, then back
  to the order of the circuit. A value that is missing comes last.
- **Digits** sets how many significant digits the table shows, from 3 to 9.
- **Set as reference** keeps the table to compare with. After you change the circuit and run
  again, **Reference** and **Difference** columns show the old value and the change, absolute and
  in percent. Rows that changed are marked, rows that are new say **new**, and rows that the run no
  longer has say **missing**. If the circuit's netlist is not the one of the reference, the
  header says “circuit differs”; rows are still compared by name. **Replace reference** takes the
  table you see now; **Clear reference** removes the columns.

The filter, the order, the collapsed sections and the digits stay for the next run; the
reference stays until you open another file. None of them is saved with the circuit.

While an operating point is the result chosen in the
[list of results](#choosing-the-result-to-show), the [plot pane](plot-pane.md#showing-and-docking)
is not shown, so that the schematic has the room. Choose a plot and the pane comes back at the
size you gave it.

## The output log

The log shows what ngspice writes, as it writes it, and follows the newest line unless you scroll
up. Errors are in red and warnings in orange. It is replaced when the next run starts.
**Simulation → Show Output Log** opens the panel on it.

Dragging selects the text on screen. To copy everything, right-click the log and choose
**Copy log**.

![The bottom panel after a successful run, with the Simulate and Stop buttons, the status and the output of ngspice](images/output-log.png)

If ngspice cannot be started at all, a dialog says why; see
[troubleshooting](troubleshooting.md).

## Results

After a successful run the [plot pane](plot-pane.md) shows the results. A circuit with several
analyses gives one result for each. If a later run fails, the results of the last successful run
remain.

The location of ngspice is set in **Simulation → Settings…**, described in
[getting started](getting-started.md#telling-rigelspice-where-ngspice-is).

## Compatibility modes

Models and netlists from semiconductor makers are often written for another simulator, such as
PSpice, LTspice or HSPICE. ngspice reads many of them only when it is told which dialect to
expect: its *compatibility mode*.

To choose one, open **Simulation → Settings…**, pick an entry of **Compatibility mode** and press
**OK**. The line under the list says what the chosen entry does. The next run uses it. **Cancel**
or `Esc` keeps the mode in use; while the list is open, `Esc` closes the list only.

![The simulation settings with the compatibility mode list open, offering Not set and the PSpice, LTspice, HSPICE, Spectre, KiCad and SPICE3 modes](images/compatibility-list.png)

| Entry | What it does |
|-------|--------------|
| **Not set** | RigelSpice sets nothing; the configuration of ngspice decides. This is the default |
| **PSpice libraries (ps)** | translates included files from PSpice syntax |
| **PSpice netlist (psa)** | translates the whole netlist from PSpice syntax |
| **LTspice libraries (lt)** | translates included files from LTspice syntax; reads `4K7` as 4.7 kΩ everywhere |
| **LTspice netlist (lta)** | translates the whole netlist from LTspice syntax |
| **LTspice and PSpice libraries (ltps)** | both translations, for included files |
| **LTspice and PSpice netlist (ltpsa)** | both translations, for the whole netlist |
| **HSPICE (hs)** | reads libraries as HSPICE process design kits need |
| **HSPICE netlist (hsa)** | the HSPICE mode for the whole netlist |
| **Spectre (spe)** | limited: only the `nf` finger count of MOS transistors |
| **KiCad (ki)** | accepts signal names that contain `/` |
| **SPICE3 (s3)** | turns off some newer ngspice features |

The letters in parentheses are the names that ngspice gives these modes. The
[output log](#the-output-log) of a run says which ones it selected, for example
`Compatibility modes selected: lt a` for **LTspice netlist (lta)**.

Keep in mind:

- A mode can change how a circuit is read, not only an included model. Without a mode, a
  resistor written `4K7` is 4 kΩ, because letters after the suffix are ignored; in the LTspice
  modes it is 4.7 kΩ.
- ngspice may reject a circuit in a mode that translates the whole netlist, or in an older one. For
  example, the example circuit `tunnel-diode-b-source.cir` fails in **SPICE3 (s3)**. If a circuit
  stops working, choose **Not set** again.
- The mode is a setting of RigelSpice and applies to every circuit. It is kept for the next time,
  but it is **not saved in circuit files**: on another computer, or run with `ngspice -b`, a file
  does not carry it.
- A mode chosen here wins over `set ngbehavior=…` in your `.spiceinit` (or `spice.rc`) file. The
  other settings of that file still apply. With **Not set**, your file decides, as ngspice alone
  would. For a run with a mode, RigelSpice copies that file into the temporary folder of the run
  and adds the mode to the copy; your file is not changed.
