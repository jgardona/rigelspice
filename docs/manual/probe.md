# Probing a Circuit

[← Table of contents](README.md)

After a simulation, point at a place in the circuit and see what happens there, as with the probe
of an oscilloscope. The **Probe** tool plots the voltage of a net, the voltage between two nets,
or the current of an element. It needs no label and no new simulation: it reads the results that
are already on screen.

![A circuit after a simulation with two probes: a disc on an unlabeled net and an arrow on a voltage source, each in the color of its trace in the plot above](images/probe-single.png)

## Choosing the tool

Choose **Probe** in the component panel, or press `P`. A hint at the top left of the canvas says
what a click does. Press `Esc` to stop probing. The tool works only after a simulation has run.

## A voltage

Click a wire, a junction, a node label or a component pin. The voltage of that net appears in the
plot at once, in a free color, and a disc of the same color marks the place on the drawing. It
does not matter whether the net has a label: a net without one, such as `n001`, is probed in the
same way.

Click the same net, or its disc, again to remove the probe. See [removing a probe](#removing-a-probe) for a way that works in every mode.

## A current

Click the body of a component, away from its pins. The current through it appears, and an arrow on
the component shows the direction in which the current is counted: from the first terminal of the
part to its second, as the signal list counts it.

ngspice saves the current of sources and inductors in every run. For other parts, such as a
resistor, a capacitor or a diode, it saves the current only when you ask for it. If you click such
a part and its current is not in the results, the status bar says so and tells you what to add:

> The current of R1 is not in this result. ngspice saves the currents of sources and inductors;
> for R1, add ".save @r1[i]" in a text block and simulate again.

Add that line, run the simulation again and click the part again.

## The voltage between two nets

Switch the tool to **Differential**, with the two buttons at the bottom right of the canvas, then
click the first net and the second net, one click each. The plot shows the first voltage minus the
second.

![The Probe tool in its Differential mode after the first click: a plus sign on the first net and a hint that asks for the second](images/probe-difference.png)

- After the first click a `+` marks the first net and the hint asks for the second. `Esc` forgets
  the first click and keeps the tool; changing the mode or the tool forgets it too.
- A finished probe has a `+` on the first net and a `−` on the second, joined by a line.
- Clicking the same net twice says so and waits for another net.
- To swap the two sides, remove the probe and probe again in the other order.

You can also stay in the **Single** mode and hold `Shift` while you click the first net. That
click starts a difference, and the next click on another net finishes it.

A difference is a [math signal](math-and-spectrum.md#math-signals). It can be used in **Math…** and
exported like any other.

## Probing an operating point

An operating point (`.op`) is a table of values, not waveforms. Probed signals are listed at the
top of the table, differences included, and each marker on the drawing says only its value, such
as **5 V**, in bold type so that it stands out from the names and values of the parts. The marker's
color and the **Probed** group of the signal list tell which signal the value belongs to.
Markers of other analyses keep the signal's name, in bold type as well.

## Removing a probe

In either mode, **right-click** a probe's marker to remove it. For a difference, the line that
joins its two markers counts as part of the marker. Right-clicking works even while a difference
waits for its second click, and it does not change the mode. In the **Single** mode a left-click
on a marker removes its probe as well.

## The probed signals in the list

The [signal list](plot-pane.md#choosing-signals) has a group **Probed**, at the top, with every
signal that a probe names, in the order you made the probes. A probed signal obeys the filter,
**Show listed**, **Hide all** and **Only** like the others. If you hide its trace, its marker on the
drawing turns grey.

Hover over a marker to draw its trace thicker in the plot. Hover over a probed signal in the list
to mark its net or part on the drawing.

## When a click adds nothing

The status bar says why, and so does a note at the top of the canvas, which stays for ten seconds
or until your next click. Nothing is ever added silently.

![The note on the canvas after a click on a resistor whose current is not in the results, with the line to add](images/probe-message.png)

| Message | What to do |
|---------|------------|
| Run a simulation first, then probe. | Press `F5`. |
| The circuit changed since the simulation. Simulate again to probe it. | You changed the netlist, for example by adding a net or a label. Press `F5`. Moving things does not matter. |
| v(…) is not in this result. Simulate again. | The net is not in the results. Press `F5`. |
| The current of … is not in this result. | Simulate again, or add the `.save` line the message shows. |
| Ground is always 0 V. Probe another net. | Click another net. |
| Both clicks are on the same net. | Click a different net, or press `Esc`. |

Voltages and currents inside a subcircuit or a device cannot be clicked, because they are not on
the drawing. Only a [script](troubleshooting.md#a-voltage-or-current-is-missing) reaches them.

## Probes are not saved

Probes last while the circuit is open. They are not saved, they are not part of undo and redo,
they do not mark the circuit as changed, and cut, copy and paste do not carry them. The file stays
a plain ngspice netlist. A new simulation keeps the probes and updates their traces; deleting the
net or the part of a probe removes the probe.
