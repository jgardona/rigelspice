# Contract: Component Dialog, Part List and Model Window

## Component dialog

For diode, Zener, Schottky, LED, NPN, PNP, N-MOS, P-MOS and op-amp. The dialog frame of
specification 005 applies: width 440, scrolling body, buttons always in view.

```text
D1 — Diode
Designator   [D1                    ]
Model        ( ) Built-in  (•) External
             [Search parts…          ] [Clear]
             ┌──────────────────────────────┐
             │ ▾ Diodes                     │
             │     1N4007                   │
             │     1N4148            ◄      │
             │ ▸ Diodes_Extended            │
             └──────────────────────────────┘
             1N4148 · Diodes
             universal silicon switching diode …
Model name   [Diodes_1N4148          ]
             [Show model]
[OK] [Cancel]
```

| Element | Behavior |
|---------|----------|
| Built-in / External | as today; "External" shows everything below it |
| Search | filters by part name, ignoring case; shows only groups with matches, opened; "No part matches" when empty |
| Clear | empties the search and restores the opened groups; disabled when empty |
| List | about 10 rows high, own scrolling; click on a group opens or closes it; click on a part selects it; arrow keys move, Enter selects or toggles |
| Selected part | name, library, description; a note when the part differs from or is missing in the library |
| Model name | shows the definition name of the chosen part; typing drops the part and keeps the text as an external name. Not shown for op-amps |
| Show model | enabled while a part is selected |
| Opening | the used part is selected, its group open and the row in view |
| Loading | "Loading library…" in place of the list |
| Empty choice | "choose a part from the list or type a model name"; "OK" disabled |

- Parameter fields of the built-in model are hidden under "External", as today. For MOS parts from
  the library, width, length and the bulk option are hidden too; a typed external name keeps them.
- For the op-amp, "Built-in" is the ideal model with its three values.
- Every control has an accessible name; the selected row reports its selected state.
- Colors come from the theme; both light and dark are supported.

## Model window

Opened by "Show model"; modal above the component dialog; reading size of specification 005.

| Element | Behavior |
|---------|----------|
| Title | `<library> / <part>` |
| Description | as in the library |
| Correction | the correction note, when the part has one |
| "SPICE" | the definition used for simulation, as the circuit will hold it |
| Text box | monospace, long lines wrapped to the window, selectable and copyable (copies keep the lines unwrapped), read-only |
| Close, Escape | closes this window only; the component dialog keeps its entries |

## Op-amp symbol

With a library part, short lines lead from the triangle up to `V+` at (0, −2) and down to `V−` at
(0, +2), following rotation and mirroring, and the selection box grows to include them. The label
under the symbol shows the part name. Without a part the symbol is unchanged.

## Frame time

On the longest list (N-channel MOS), in a release build, the 95th percentile of frame times is at
most 16.7 ms for: opening the dialog, scrolling the list, typing in the search field, opening a
group, and showing the longest model code.
