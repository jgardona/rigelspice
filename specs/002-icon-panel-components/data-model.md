# Data Model: Icon Component Panel and Extended ngspice Components

Extends [001 data-model.md](../001-ngspice-circuit-editor/data-model.md). Only new or changed
items are listed. All types live in `rigelspice-core` unless stated.

## ComponentKind

29 variants. The existing 8 are unchanged.

| Kind | Name shown | Letter | Terminals, in netlist order, with grid offsets |
|------|------------|--------|-----------------------------------------------|
| `Resistor`, `Capacitor`, `Inductor` | as today | R, C, L | p(-2,0) n(2,0) |
| `DcVoltageSource`, `AcVoltageSource` | as today | V | p(0,-2) n(0,2) |
| `PulseVoltageSource` | Pulse Voltage Source | V | p(0,-2) n(0,2) |
| `PwlVoltageSource` | PWL Voltage Source | V | p(0,-2) n(0,2) |
| `DcCurrentSource` | DC Current Source | I | p(0,-2) n(0,2) |
| `AcCurrentSource` | AC Current Source | I | p(0,-2) n(0,2) |
| `PulseCurrentSource` | Pulse Current Source | I | p(0,-2) n(0,2) |
| `PwlCurrentSource` | PWL Current Source | I | p(0,-2) n(0,2) |
| `BehavioralVoltageSource` | Behavioral Voltage Source | B | p(0,-2) n(0,2) |
| `BehavioralCurrentSource` | Behavioral Current Source | B | p(0,-2) n(0,2) |
| `Diode` | Diode | D | a(-2,0) k(2,0) |
| `ZenerDiode` | Zener Diode | D | a(-2,0) k(2,0) |
| `SchottkyDiode` | Schottky Diode | D | a(-2,0) k(2,0) |
| `Led` | LED | D | a(-2,0) k(2,0) |
| `Npn`, `Pnp` | NPN Transistor, PNP Transistor | Q | c(0,-2) b(-2,0) e(0,2) |
| `Nmos`, `Pmos` | N-Channel MOSFET, P-Channel MOSFET | M | d(0,-2) g(-2,0) s(0,2), then b(2,0) if exposed |
| `Vcvs` | Voltage-Controlled Voltage Source | E | p(2,-2) n(2,2) cp(-2,-2) cn(-2,2) |
| `Vccs` | Voltage-Controlled Current Source | G | same as `Vcvs` |
| `Cccs` | Current-Controlled Current Source | F | same as `Vcvs` |
| `Ccvs` | Current-Controlled Voltage Source | H | same as `Vcvs` |
| `OpAmp` | Op-Amp | X | inp(-2,1) inn(-2,-1) out(2,0) |
| `VoltageSwitch`, `CurrentSwitch`, `Ground` | as today | S, W, none | unchanged |

Current sources draw an arrow from `p` to `n`: positive current flows from `p` through the source
to `n`.

`ComponentParams::terminals()` replaces `ComponentKind::terminals()` (R2).

## Parameter structs

"Req." means an empty value is rejected.

| Struct | Used by | Fields (default) |
|--------|---------|------------------|
| `DcSourceParams` (existing) | DC voltage and current | `dc` (V `1`, I `1m`) req. |
| `AcSourceParams` (existing) | AC voltage and current | as today; current default `sin_ampl` is `1m` |
| `PulseParams` | pulse sources | `v1` (`0`) req.; `v2` (V `5`, I `1m`) req.; `td` (`0`), `tr` (`1n`), `tf` (`1n`), `pw` (`500u`), `per` (`1m`) trailing-optional; `dc`, `ac_mag`, `ac_phase` (empty) |
| `PwlParams` | PWL sources | `points: Vec<PwlPoint>` (V `(0,0) (1m,5)`, I `(0,0) (1m,1m)`); `dc`, `ac_mag`, `ac_phase` (empty) |
| `BehavioralParams` | behavioral sources | `expr: Expression` (`0`) req. |
| `DiodeParams` | diode, Schottky, LED | `is`, `rs`, `n`, `cjo`, `tt`; defaults per spec FR-011 |
| `ZenerParams` | Zener | diode fields plus `bv` (`5.1`), `ibv` (`1m`) |
| `BjtParams` | NPN, PNP | `is` (`10f`), `bf` (`100`), `br` (`1`), `vaf`, `cje`, `cjc`, `tf` (empty) |
| `MosModelParams` | NMOS, PMOS | `vto` (`1` / `-1`), `kp` (`200u` / `100u`), `lambda` (`0`) |
| `MosfetParams` | NMOS, PMOS | `w` (`10u`), `l` (`1u`), `bulk_exposed: bool` (false), `model: DeviceModel<MosModelParams>` |
| `GainParams` | E, G | `gain` (E `1`, G `1m`) req. |
| `SensedGainParams` | F, H | `gain` (F `1`, H `1k`) req.; `sense: Option<Designator>` (none = automatic name) |
| `OpAmpParams` | op-amp | `gain` (`100k`), `rin` (`10meg`), `rout` (`10`), all req. |

All model fields and `w`, `l` are optional (FR-011).

## New types

### DeviceModel\<P\>

`Builtin(P)` or `External(ModelName)`. Default: `Builtin(P::default())`.

### ModelName

Non-empty text without whitespace or any of `( ) = , { } ;`. Compared ignoring case.

### Expression

One-line text, trimmed. Valid when non-empty, free of `;` and of a standalone `$`, with balanced
`()` and `{}`.

### PwlPoint

`{ time: Value, value: Value }`.

### ParamMeta (changed)

Gains `field: FieldKind`, one of `Value`, `ControlSource`, `Expression`. It replaces the special
case on the key `control`. `ComponentParams::meta()` returns the fields that apply to the current
variant, so an external model hides the model fields. Points, model choice, model name and bulk
choice are edited by dedicated popup controls, outside `meta()`.

## Validation

| Rule | Error |
|------|-------|
| Required value empty | `Required` (existing) |
| Value not a number, brace expression or parameter name | `NotAValue` (existing) |
| Bad or empty external model name | `BadModelName` |
| Bad expression | `BadExpression` |
| Fewer than two points, or an incomplete pair | `BadWaveform` |
| Two numeric times that do not increase (non-numeric times are skipped) | `BadWaveform` |
| Pulse field empty while a later one is set | `PulseGap` |
| AC phase set without AC magnitude | `PhaseWithoutMagnitude` |
| Designator duplicates a designator or a preserved sense name | `DuplicateDesignator` |

## Pre-simulation warnings (additions to `CheckWarning`)

| Variant | Condition |
|---------|-----------|
| `ShortedControl { designator }` | `cp` and `cn` of F or H are on one net |
| `MissingNode { designator, node }` | an expression reads an unknown node (research R9) |
| `UndefinedModel { designator, model }` | external model with no `.model` line of that name (or `name.<number>`) in any text block, and no `.include` or `.lib` line |

`MissingSwitchControl` now accepts every voltage source kind and every sense name.
`UnconnectedTerminal` covers new terminals without change.

## Derived data

- **Reserved names**: lower-case tokens of text blocks and behavioral expressions. Used for
  automatic node names. Generated definition names additionally avoid all designators (R7).
- **Defined names**: `.param` names and `.model` names of text blocks, used to choose the R, C and
  L line form (research R16).
- **Taken designators**: component designators, preserved sense names, and the first word of each
  text block line (R8).
- **Netlist**: `models: Vec<String>` becomes `definitions: Vec<String>` (model lines and subcircuit
  lines). One component may contribute two element lines (F, H).

## Editing behavior

| Operation | Rule |
|-----------|------|
| Paste | A preserved sense name is kept when still free, otherwise cleared |
| Rename F or H | An automatic sense name follows the new designator; a preserved one stays |
| Change bulk choice | Wires do not move; a wire on the removed terminal is left dangling; one undo step |

## UI types (application crate)

- **PanelItem**: `Tool(Select | Wire | Label)` or `Place(PlaceKind)`; has a name, a group, an
  optional shortcut and an icon.
- **PanelGroup**: `Tools`, `Passives`, `Sources`, `Semiconductors`, `Controlled`.
- The active item is derived from `CanvasState::tool`; the panel stores no selection of its own.
- **ParamDialog**: holds a draft (field texts, model choice, model name, bulk choice, points,
  switch state) and builds `ComponentParams` from it.
