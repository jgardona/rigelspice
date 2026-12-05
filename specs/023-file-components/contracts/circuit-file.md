# Contract: Circuit File and Netlist

## Version

`6` is written only for circuits with a file component. Others are written as before; earlier
RigelSpice versions refuse version 6.

## Placement annotation

```text
*@rigel {"c":"X1","at":[10,4],"rot":0,"mir":false,"k":"splib","ext":"rsx_LM7805",
         "file":"models/reg.lib","part":"LM7805","pins":["in","gnd","out"],
         "params":[["k","2"]],"symbol":"box","assign":[]}
```

`k` is `splib`, `spnet`, `spgen` or `xspice`. Generic devices have `letter`, `model`, `params` and
`pins`, or `ports` and `model`, and no `ext`.

## Definition sections

```text
*@rigel {"ext_begin":"rsx_LM7805"}
.subckt rsx_LM7805 rsx_p1 rsx_p2 rsx_p3
X0 rsx_p1 rsx_p2 rsx_p3 LM7805 k=2
.subckt LM7805 in gnd out
…
.ends
.ends rsx_LM7805
*@rigel {"ext_end":"rsx_LM7805"}
```

## Elements

| Component | Line |
|-----------|------|
| library device, netlist block | `X1 <nodes in pin order> rsx_…` |
| generic | `<letter>GD1 <nodes> [model] [params]` |
| XSPICE generic | `A1 %type(…) … model` |

## Run

The netlist text holds external sections between two comment lines. The ngspice adapter moves what
stands between them into `external.inc`,
included by absolute quoted path (research R3). Show Netlist and saved files hold them inline.

## Reading

A section that fails validation, is not closed or is refused (R5) is dropped: the component opens
empty, with a warning naming it. Existing files of versions 1–5 read unchanged.
