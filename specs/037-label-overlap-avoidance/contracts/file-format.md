# Contract: File Format

Addition to the annotations of the `.cir` file.

```text
*@rigel {"c":"R1","at":[10,4],"rot":0,"mir":false,"lb":[0,-25]}
*@rigel {"l":"out","at":[6,-2],"lb":[20,-10]}
```

- `lb`: optional `[x, y]` integers, a `LabelOffset` (see [data-model.md](../data-model.md)).
- The header version is 10 when any item has `lb`; otherwise it is what it would be without this
  feature. This build reads up to 10.
- A malformed or out-of-range `lb` is ignored with a load warning; the item still loads.
- Saving and reopening gives an equal schematic (`content_eq`).
