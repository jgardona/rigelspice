# Contract: User Interface (changes)

Extends [001 ui.md](../../001-ngspice-circuit-editor/contracts/ui.md).

## Component panel

Right side, as today, titled **Components**, default width 190 points, vertically scrollable. Under
each group heading, 40 × 40 point icon buttons wrap to the panel width (four per row by default).

| Group | Items in order (accessible name) |
|-------|----------------------------------|
| Tools | Select, Wire, Node Label, Text Block |
| Passives | Resistor, Capacitor, Inductor, Ground |
| Sources | DC Voltage Source, AC Voltage Source, Pulse Voltage Source, PWL Voltage Source, DC Current Source, AC Current Source, Pulse Current Source, PWL Current Source, Behavioral Voltage Source, Behavioral Current Source |
| Semiconductors | Diode, Zener Diode, Schottky Diode, LED, NPN Transistor, PNP Transistor, N-Channel MOSFET, P-Channel MOSFET |
| Controlled | Voltage-Controlled Voltage Source, Voltage-Controlled Current Source, Current-Controlled Current Source, Current-Controlled Voltage Source, Voltage-Controlled Switch, Current-Controlled Switch, Op-Amp |

Icons are described in spec FR-002.

### Behavior

| Input | Result |
|-------|--------|
| Hover | Tooltip: the name, plus `(Esc)` for Select, `(W)` for Wire, `(L)` for Node Label |
| Click a component or Text Block | Place tool for it; clicking the active one returns to Select |
| Drag onto the canvas | Placed where dropped |
| Click Select, Wire or Node Label | That tool |
| Keyboard focus and activate | Same as click |

Exactly one button shows the selected state: the one matching the active canvas tool. Colors come
from the egui widget visuals for the current theme, for both the button and its icon.

Accessible names replace the 001 labels `Wire (W)`, `Node Label (L)` and `Select (Esc)`; the
shortcuts move to the tooltips.

## Canvas

Ghost preview, rotation, mirroring and hit testing work for every new kind. The value text beside a
symbol:

| Kinds | Text |
|-------|------|
| DC current | `DC <dc>` |
| AC current | as the AC voltage source |
| Pulse | `PULSE(<v1> <v2>)` |
| PWL | `PWL <number> points` |
| Behavioral | `V=<expr>` or `I=<expr>`, cut to 24 characters with `…` |
| Semiconductors | the external model name, or the kind's short name (`D`, `Zener`, `Schottky`, `LED`, `NPN`, `PNP`, `NMOS`, `PMOS`) |
| E, G, F, H | `Gain <gain>` |
| Op-amp | `A=<gain>` |

## Parameter popup

Title and OK / Cancel behavior are unchanged. Rows depend on the kind:

| Control | Kinds |
|---------|-------|
| Value fields from the parameter metadata | all |
| **Model** choice: Built-in or External | semiconductors |
| **Model name** field (External only; replaces the model rows) | semiconductors |
| **Expose bulk terminal** check box | MOSFETs |
| **Points** table of time and value, with add and remove buttons; scrolls when long; remove is disabled at two points | PWL sources |
| **Expression** field, wide, single line | behavioral sources |
| Control source field and picker, listing every voltage source kind | current switch |

Errors appear under the field concerned; OK stays disabled while any remain.

## Warnings

The three new pre-simulation warnings appear in the existing warnings dialog:

- `Control pins of <des> are on the same node; ngspice cannot simulate this.`
- `<des> reads node '<node>', which does not exist.`
- `<des> uses model '<model>', which is not defined; add a .model line or an .include.`
