# Contract: `.rsym` Symbol File

UTF-8 JSON, one object, written with two-space indentation and a final newline.

```json
{
  "format": "rigelspice-symbol",
  "version": 1,
  "name": "regulator",
  "description": "Adjustable regulator",
  "pins": [
    { "name": "IN",  "at": [-400, 0], "label": [20, 0],  "align": "left",   "show": true },
    { "name": "ADJ", "at": [0, 300],  "label": [-20, 0], "align": "center", "show": true },
    { "name": "OUT", "at": [400, 0],  "label": [-20, 0], "align": "right",  "show": true }
  ],
  "items": [
    { "rect": { "a": [-400, -300], "b": [400, 300], "filled": false } },
    { "text": { "at": [0, 0], "text": "REG", "size": 100, "align": "center" } }
  ]
}
```

Item keys: `line`, `rect`, `ellipse`, `arc`, `triangle`, `coil`, `zigzag`, `text`, with the fields
of [data-model.md](../data-model.md).

## Rules

1. Fields are written in the order shown; saving an opened file gives the same bytes when the
   program wrote it.
2. Unknown fields, an unknown item key, a value outside the data-model limits, a file over 1 MiB,
   another `format` or a greater `version` are errors. The message names the file and the reason;
   nothing is changed.
3. Coordinates are integers; 100 units are one grid step; y points down.
4. The file holds no model, path, color or script.
