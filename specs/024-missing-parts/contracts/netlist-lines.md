# Contract: Netlist Lines Written for the New Parts

`<n>` is the node name of the terminal, `0` for ground. `<name>` is the designator.

## Ideal transformer (`Transformer`)

```
X<name> <p1> <p2> <s1> <s2> rigel_xfmr RATIO=<ratio>
```

The first time any transformer is written, the netlist also gets, before the elements that use it,
once:

```
* Ideal transformer, from the Qucs-S library file xfmr.cir
.subckt rigel_xfmr p1 p2 s1 s2 RATIO=1
R1 0 net0 1e9
GSRC3 s2 s1 net0 0 1
GSRC4 net0 0 s1 s2 1
GSRC1 0 net0 p1 p2 {1.0/RATIO}
GSRC2 p1 p2 net0 0 {1.0/RATIO}
.ends rigel_xfmr
```

The Qucs-S ordering of the terminals is `Ports 0,3,1,2` = `p1, p2, s1, s2` (research R1). The
secondary voltage is the primary voltage divided by `RATIO`.

## Symmetric transformer

```
X<name>_1 <p1> <p2> <sa> <sb> rigel_xfmr RATIO=<ratio1>
X<name>_2 <p1> <p2> <sc> <sd> rigel_xfmr RATIO=<ratio2>
```

## Mutual inductors

```
L<name>_1 <a1> <a2> <l1>
L<name>_2 <b1> <b2> <l2>
K<name>_12 L<name>_1 L<name>_2 <k>
```

Three windings add `L<name>_3 <c1> <c2> <l3>` and `K<name>_13`, `K<name>_23` with `k13`, `k23`. A
`K` line is omitted when its coupling is zero.

## JFET

```
J<name> <d> <g> <s> <model> [<area>]
.model <model> NJF|PJF (<key>=<value> …)
```

A built-in model writes its `.model` line named `<name>_model`; an external model writes only the
device line; a library part writes its definition as the other library parts do.

## Transmission line

```
T<name> <in> 0 <out> 0 Z0=<z> TD={<length>/299792458}
```

Four terminals: `T<name> <in> <inr> <out> <outr> Z0=<z> TD={<length>/299792458}`: the first pair is
one end of the line (signal, return) and the second pair the other end, as ngspice defines `T`.

Note: `tline_4port.cpp` writes `Ports 0, 2, 1, 3` in that position. With the Qucs-S symbol (ports 0
and 3 on the left, 1 and 2 on the right) that pairs a left terminal with a right one, which looks
like a defect in Qucs-S. This feature does not copy it: the pairs follow the symbol, and a test
runs ngspice to prove that a signal on the left pair arrives on the right pair. `alpha` and `temp`
are never written.

## Importing

A line is read back as the part only when its shape is exactly the one above or its placement
hint names the kind (research R7); any other line stays as text.
