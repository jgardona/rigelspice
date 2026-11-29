# Data Model: Qucs-S Component Model Library

## Library entities (read-only, built into the program)

### ModelLibrary

| Field | Meaning |
|-------|---------|
| `groups` | library groups, sorted by name |

One per program. States: loading, ready.

### LibraryGroup

| Field | Meaning |
|-------|---------|
| `name` | Qucs-S library name, for example `Z-Diodes` |
| `source` | Qucs-S file, for example `library/Z-Diodes.lib` |
| `parts` | entries, in the order of the source file |

### LibraryEntry

| Field | Meaning |
|-------|---------|
| `part` | the shared `LibraryPart` |
| `description` | description lines from Qucs-S |
| `correction` | optional note: which values were corrected, and the source |

### LibraryPart (what a component and a circuit file keep)

| Field | Meaning | Rule |
|-------|---------|------|
| `library` | group name | not empty |
| `name` | part name | unique within the group |
| `symbol` | one of diode, zener, schottky, led, npn, pnp, nmos, pmos, opamp | |
| `form` | device or sub-circuit | op-amps are sub-circuits |
| `model` | name of the definition | a valid model name; unique ignoring case across the library |
| `nodes` | element-line nodes in order: terminal names of the symbol, or ground | every terminal of the symbol appears; `0` only in sub-circuits |
| `instance` | text after the model name on the element line | may be empty |
| `definition` | SPICE lines | exactly one top-level `.model` or `.subckt`, named `model` |

Two parts are equal when all these fields are equal.

## Component model (in the schematic)

```text
DeviceModel<P> = Builtin(P) | External(ModelName) | Library(shared LibraryPart)
OpAmpModel     = Ideal(OpAmpParams) | Library(shared LibraryPart)
```

Rules:

- A component accepts only a part whose `symbol` is its own kind.
- A MOS transistor with a library part has no exposed bulk terminal, and its width and length are
  not offered: the part fixes them.
- An op-amp has terminals `inp`, `inn`, `out`; with a library part also `vp`, `vn`.
- An external name and a library part are mutually exclusive.

### State transitions

| From | Action in the dialog (on OK) | To |
|------|------------------------------|----|
| Built-in / Ideal | choose a part | Library |
| External | choose a part | Library |
| Library | edit the model name field | External |
| Library or External | select "Built-in" | the default built-in model of the kind |
| any | Cancel | unchanged |

Each confirmed change is one undo step.

## Part status

Computed when the dialog opens, never stored:

| Status | Condition | Dialog |
|--------|-----------|--------|
| Current | the library has an equal part | shows it selected |
| Differs | same library and name, other content | says so; keeps the saved definition until another choice |
| Missing | no such library or name | says so; keeps the saved definition; no description |

## Dialog state

| Field | Meaning |
|-------|---------|
| `choice` | built-in, or external with the typed name and the chosen part, if any |
| `search` | filter text |
| `open_groups` | groups the user opened |
| `viewing` | whether the model window is open |

Validation: external with no part and an empty name gives
"choose a part from the list or type a model name", and "OK" is disabled. A typed name follows the
existing model name rules.
