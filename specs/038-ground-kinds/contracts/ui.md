# Contract: Ground Kinds in the Interface

## Key

| Key | Attaches | Again |
|-----|----------|-------|
| `G` | Ground | Chassis Ground, then Digital Ground, then Ground |

Same rules as the other part keys (`specs/024-missing-parts/contracts/keyboard-shortcuts.md`):
no modifier, not while text has focus, and another part key or tool ends the cycle.

## Panel

Passives group, in this order after Inductor: Ground, Chassis Ground, Digital Ground.

| Item | Tooltip |
|------|---------|
| Ground | `Ground (G)` |
| Chassis Ground | `Chassis Ground (G, press 2 times)` |
| Digital Ground | `Digital Ground (G, press 3 times)` |

## Status line

`Placing <name> — click to place, Ctrl+R rotate, Ctrl+M mirror, G again for the next, Esc to stop`

## Symbols (grid units, terminal at the origin, unrotated, y down)

All: stem from (0, 0) to (0, 0.6).

- **Ground**: unchanged.
- **Chassis**: bar (-0.7, 0.6)–(0.7, 0.6); strokes (-0.35, 0.6)–(-0.7, 1.1), (0.2, 0.6)–(-0.15, 1.1),
  (0.7, 0.6)–(0.35, 1.1).
- **Digital**: closed outline (-0.7, 0.6), (0.7, 0.6), (0, 1.3).

Double-clicking any ground opens no dialog.
