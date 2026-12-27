# Data Model: Ground Kinds

## Ground symbol (a component)

| Field | Ordinary | Chassis | Digital |
|-------|----------|---------|---------|
| Kind | `Ground` | `ChassisGround` | `DigitalGround` |
| Name shown | Ground | Chassis Ground | Digital Ground |
| `k` in the file | absent | `chassis` | `digital` |

Common to all three:

- one terminal, at the symbol origin
- no designator, parameters, label text or label offset
- net name `0`; satisfies the "no ground" check
- no netlist element line
- position and orientation, kept by copy, paste, undo and saving

There are no state transitions: a placed ground does not change its kind.
