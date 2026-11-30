# Simulation

[← Table of contents](README.md)

## Running

Press `F5` or choose **Simulation → Run**. RigelSpice writes the netlist to a temporary folder and
runs ngspice on it. The status bar says whether the simulation is running, succeeded or failed.
`Shift+F5` (**Simulation → Stop**) stops it at any time.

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

## The output log

**Simulation → Show Output Log** shows what ngspice wrote during the last run. Errors are in red
and warnings in orange. When a run fails, the log opens by itself.

![The ngspice output log after a successful run](images/output-log.png)

If ngspice cannot be started at all, a dialog says why; see
[troubleshooting](troubleshooting.md).

## Results

After a successful run the [plot pane](plot-pane.md) shows the results. A circuit with several
analyses gives one result for each. If a later run fails, the results of the last successful run
remain.

The location of ngspice is set in **Simulation → Settings…**, described in
[getting started](getting-started.md#telling-rigelspice-where-ngspice-is).
