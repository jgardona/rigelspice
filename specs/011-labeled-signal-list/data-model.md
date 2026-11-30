# Data Model: Signal List of Labeled Signals

Nothing here is saved in files or settings.

## Net (changed)

| Field | Meaning |
|-------|---------|
| `generated` | true when the name was made up because the net has no label; false for ground and labeled nets |

## Netlist (changed)

| Field | Meaning |
|-------|---------|
| `generated_nodes` | names of the generated nets |
| `labeled_nodes` | names of the labeled nets |

The netlist text does not change.

## UnlabeledNodes (new)

What one netlist says about its unlabeled nodes. Built from a `Netlist`; all names lower case.

| Part | Content |
|------|---------|
| generated | generated node names |
| labels | labeled node names, which are never unlabeled |
| elements | names of the elements at top level |
| written | the words of the element lines at top level |

Operations:

- *contains*: whether a result vector is hidden
  ([the rule](contracts/listed-signals.md#which-signals-are-hidden)).
- *remove from results*: takes those vectors out of every plot and returns their names as
  `HiddenSignals`. The scale of a plot is never removed; the name of a hidden scale of an
  operating point is among the returned ones.

The empty value hides nothing.

## HiddenSignals (new)

The names removed from one result set, each with its reason: *unlabeled node* or *inside* (a
voltage or current inside a subcircuit or device).

- *contains*: whether a name, as written in a math expression, is one of them; spaces and letter
  case are ignored.

## Relationships and lifetime

```text
start of a run:   Netlist ──▶ UnlabeledNodes          kept with the run
successful run:   UnlabeledNodes + ResultSet ──▶ ResultSet (reduced) + HiddenSignals
plot view:        holds HiddenSignals until the next successful run
```

A failed or stopped run changes neither the shown results nor the hidden signals.

## MathError (changed)

| Variant | When |
|---------|------|
| `UnlabeledNode { name, position }` | an expression being added or applied names a hidden voltage |
| `Inside { name, position }` | it names a signal inside a subcircuit or device |

## Existing entities

**Signal selection** and **math signals** keep their definitions. A displayed name that is no
longer among the results stops being displayed; a math signal that uses a hidden signal is
unavailable.
