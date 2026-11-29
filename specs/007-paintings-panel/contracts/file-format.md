# Contract: Paintings in the Circuit File

Extends the
[file format contract](../../001-ngspice-circuit-editor/contracts/file-format.md). Rules not
mentioned here are unchanged.

## Version

- A reader of this feature accepts versions up to **3**.
- A writer writes `"version":3` when the schematic has at least one painting, and `2` otherwise.

## Annotations

`p` is the discriminating key. One object per painting; their order in the file is the drawing
order. They are written after the text sections and before `.end`.

```text
*@rigel {"p":"line","a":[100,40],"b":[200,40]}
*@rigel {"p":"arrow","a":[0,0],"b":[100,50],"head":[20,8],"filled":true,"pen":{"rgb":[255,0,0],"alpha":50,"width":3,"style":"dash"}}
*@rigel {"p":"rect","area":[0,0,120,80],"fill":{"rgb":[192,192,192],"alpha":40,"pattern":"solid"}}
*@rigel {"p":"ellipse","area":[0,0,120,80]}
*@rigel {"p":"arc","area":[0,0,120,80],"start":0,"span":2880}
*@rigel {"p":"text","at":[40,40],"text":"Gain stage\n\\tau = R C","size":14,"angle":90,"ink":{"alpha":70}}
*@rigel {"p":"image","area":[0,0,320,200],"data":1,"opacity":80,"rot":90,"mir":false,"free":true}
*@rigel {"pd":1,"b64":"iVBORw0KGgo…"}
*@rigel {"pd":1,"b64":"…"}
.end
```

| Key | Kinds | Value | Default when absent |
|-----|-------|-------|---------------------|
| `a`, `b` | line, arrow | `[x, y]` | required |
| `area` | rect, ellipse, arc, image | `[x_min, y_min, x_max, y_max]` | required |
| `at` | text | `[x, y]` | required |
| `pen` | line, arrow, rect, ellipse, arc | `{"rgb","alpha","width","style"}` | theme color, 100, 0, `solid` |
| `fill` | rect, ellipse | `{"rgb","alpha","pattern"}`; present means filling is enabled | filling disabled |
| `fill_off` | rect, ellipse | same object; the settings of a disabled filling | light gray, 100, `solid` |
| `head` | arrow | `[length, width]` | `[20, 8]` |
| `filled` | arrow | boolean | `false` |
| `start`, `span` | arc | sixteenths of a degree | required |
| `text` | text | string | required |
| `size`, `angle` | text | integers | 12, 0 |
| `ink` | text | `{"rgb","alpha"}` | theme color, 100 |
| `data` | image | number matching its `pd` lines | required |
| `opacity` | image | percent | 100 |
| `rot`, `mir` | image | as for components | 0, `false` |
| `free` | image | `true` when **Keep aspect ratio** is off | `false` |

- Inside `pen`, `fill`, `fill_off` and `ink`, an absent `rgb` means the theme color for `pen` and
  `ink`, and light gray for fills. A fill with the theme color has `"theme":true`. Absent members
  take the defaults above.
- `style`: `solid`, `dash`, `dot`, `dash_dot`, `dash_dot_dot`.
- `pattern`: `none`, `solid`, `dense1` … `dense7`, `horizontal`, `vertical`, `cross`, `backward`,
  `forward`, `diagonal_cross`.
- A writer omits members that have their default value.
- No painting object uses the keys `format`, `c`, `w`, `j`, `l`, `text_begin` or `text_end`.

## Picture data

The `pd` lines of one number are concatenated in file order and decoded as standard base64. Each
`b64` string has at most 4096 characters. Numbers start at 1 and are assigned in drawing order. A
reader does not decode the picture itself.

## Errors

Each problem produces a load warning with the line number, and the rest of the file loads:

| Problem | Result |
|---------|--------|
| unknown `p` kind, missing or wrong-typed member, value out of range, invalid shape | the painting is skipped |
| image without data, invalid base64, or more than 10 MiB | the image is skipped |
| `pd` line that no image uses | ignored |

## Guarantees

- `load(save(s)) == s`, including drawing order, every property and the picture bytes.
- Element lines, models and text blocks are the same as without paintings, so ngspice results are
  unchanged.
