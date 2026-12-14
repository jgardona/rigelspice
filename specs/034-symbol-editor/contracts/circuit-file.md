# Contract: Symbols in Circuit Files

Extends the circuit file format of earlier features.

- The header has `"version": 9` when a component uses a symbol from a file; otherwise the version
  is chosen as before.
- Each distinct symbol is written once, before the placements, as an annotation line:

  `*@rigel {"symdef":"sym1","symbol":{ …the .rsym object on one line… }}`

- The placement of the device names it and gives the assignment:

  `*@rigel {"c":"X1", …, "k":"splib", "symfile":"sym1", "assign":[0,1,2]}`

- `symbol` (gallery) and `symfile` are never both written.
- Reading validates the embedded symbol as a `.rsym` file is validated. A missing or invalid
  definition, or one that does not fit the part, gives a load warning and the box; the circuit
  still opens and netlists.
- The netlist lines are identical whatever the symbol (SC-006).
