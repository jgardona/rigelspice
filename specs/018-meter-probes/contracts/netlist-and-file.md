# Contract: Netlist and File Format

## Netlist (also shown by Show Netlist)

```text
EVM1 VM1 0 out in 1
RVM1 out in 100meg
VAM1 in a DC 0
```

Pin order is `p`, `n`. On a name clash the allocator adds a suffix to the element or node.

## File

Header `"version":5` when the circuit has a meter; otherwise the versions of today.

```text
*@rigel {"c":"VM1","k":"voltmeter","at":[0,0],"rot":0,"mir":false}
*@rigel {"c":"AM1","k":"ammeter","at":[8,0],"rot":0,"mir":false}
```

`"el"` records an element name that differs from the default. A placement without its element
lines is dropped with a warning, as for other components. Save → open → save is byte-identical.
