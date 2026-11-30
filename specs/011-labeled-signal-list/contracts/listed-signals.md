# Contract: Listed Signals

What the user sees in the plot pane after a successful run. It adds to the contracts of
specifications 003 and 004 and replaces them where they differ.

## Which signals are hidden

### Voltages

A result vector is hidden when it is a voltage `v(NODE)`, `NODE` is not a net label, and:

| `NODE` | Example |
|--------|---------|
| was generated for a net without a label | `v(n001)` |
| is inside a subcircuit (starts with `x`, contains `.`) | `v(xop1.int)`, `v(xo.xin.m)` |
| is an internal device node (contains `#`) | `v(q1#collector)` |

A node of the last two forms that is written on an element line at top level stays listed, unless it
is an inner node of an element of the netlist. Subcircuits used in included files are hidden too.
Results of a transfer function, `…#input_impedance` and `…#output_impedance`, are not nodes and
stay.

### Currents

A result vector is also hidden when it is a current `i(ELEMENT)` of an element inside a subcircuit:
`ELEMENT`, without a leading `@` and a trailing `[…]`, has at least three parts separated by dots,
the second starting with `x`, and is no element typed at top level.

| Hidden | Kept |
|--------|------|
| `i(e.x1.e1)`, `i(v.xo.xin.v2)`, `i(@r.x1.r1[i])` | `i(v1)`, `i(@r1[i])`, `i(a$poly$e1)` |

### Everything else

Letter case is ignored. Everything else is listed:

| Kept | Example |
|------|---------|
| labeled nodes, whatever their spelling | `v(vin)`, a label `n001` |
| nodes typed in text blocks, included files or opened netlists, except as above | `v(mid)` |
| currents of the circuit's own elements | `i(v1)`, `i(@r1[i])` |
| script signals of any type | `first_drop`, `v(copy)` |
| math signals | `power` |

The rules hold for every analysis.

## Operating-point table

It leaves out the hidden signals, also the first signal of the plot. With nothing left it says:

```text
No signal to show: give the nodes labels and run again.
```

## Signal list

Entries, count (`Signals d/n`), filter, **Show listed**, **Hide all** and **Only** cover the listed
signals only. There is no control that reveals hidden signals.

Default after a run with no displayed signal: the first listed voltage of the shown plot in result
order, else its first listed signal, else none.

## Math dialog

| Element | Behavior |
|---------|----------|
| **Insert a signal** buttons | one per listed result signal |
| Examples | use listed signals; the existing placeholders `v(a)`, `v(b)`, `i(v1)` where none fits |
| **Add**, **Apply** with a hidden signal | nothing changes; the dialog shows a message below |
| Math signal whose source became hidden | `<name> (unavailable)` in the list |

Messages, for the voltage of an unlabeled node and for a voltage or current inside a subcircuit or
device:

```text
cannot use 'v(n001)' at position 1: the node needs a label
cannot use 'i(e.x1.e1)' at position 1: it is inside a subcircuit or device; copy it in a script to use it
```

A script reaches what is inside: after `let supply = i(v.x1.v2)`, `i(supply)` is listed and math
accepts it.

The name is shown as written and the position counts characters from 1, as in the other expression
errors. An expression that names a signal that never existed still reports `unknown signal`.

## Export

Data and image export contain displayed signals only, so they never contain a hidden voltage.

## Unchanged

The netlist, saved files and the output log, which is ngspice's own text. A `.control` section can
use any signal; what it creates is listed.
