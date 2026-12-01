# Data Model: ngspice Compatibility Modes

## CompatMode (core, `sim`)

A closed set; exactly one value is in use. Order is list order.

| Variant | Code | Label | Description |
|---------|------|-------|-------------|
| `NotSet` (default) | none | Not set | ngspice's own configuration decides. This is the default. |
| `PsLibraries` | `ps` | PSpice libraries (ps) | Translates included files from PSpice syntax. |
| `PsNetlist` | `psa` | PSpice netlist (psa) | Translates the whole netlist from PSpice syntax. |
| `LtLibraries` | `lt` | LTspice libraries (lt) | Translates included files from LTspice syntax. Reads 4K7 as 4.7k everywhere. |
| `LtNetlist` | `lta` | LTspice netlist (lta) | Translates the whole netlist from LTspice syntax. |
| `LtPsLibraries` | `ltps` | LTspice and PSpice libraries (ltps) | Translates included files from both syntaxes. |
| `LtPsNetlist` | `ltpsa` | LTspice and PSpice netlist (ltpsa) | Translates the whole netlist from both syntaxes. |
| `Hspice` | `hs` | HSPICE (hs) | Reads libraries as HSPICE process design kits need. |
| `HspiceNetlist` | `hsa` | HSPICE netlist (hsa) | HSPICE mode for the whole netlist. |
| `Spectre` | `spe` | Spectre (spe) | Limited: only the nf finger count of MOS transistors. |
| `KiCad` | `ki` | KiCad (ki) | Accepts signal names that contain /. |
| `Spice3` | `s3` | SPICE3 (s3) | Turns off some newer ngspice features. |

Operations: `ALL`, `code() -> Option<&str>`, `label()`, `description()`,
`from_code(&str) -> Option<CompatMode>`.

Rules: codes and labels are unique; `from_code(m.code())` gives `m` back for every mode with a
code.

## Settings (app)

New field `compat_mode: CompatMode`, default `NotSet`.

Stored as the code text, empty for `NotSet`. Reading: a missing field, an empty text and an unknown
text give `NotSet`; the other fields are read as stored (FR-008).

## RunRequest (core, `sim`)

New field `compat_mode: CompatMode`, default `NotSet`. Taken from the settings when a run starts,
so a later change does not affect a running simulation.

## SettingsDialog (app)

New field `compat_mode`: the draft shown by the list. `DialogOutcome::SettingsOk` carries the
ngspice path and the mode.

```text
Settings.compat_mode --open dialog--> draft --choose entry--> draft
draft --OK--> Settings.compat_mode
draft --Cancel or Escape--> discarded
Settings.compat_mode --run--> RunRequest.compat_mode
```

## Start-up file (core, `sim`)

Exists only in the run folder of a run whose mode has a code, and is removed with that folder.

| Part | Content |
|------|---------|
| 1 | bytes of the user's start-up file, when one is found and readable |
| 2 | line break, `set ngbehavior=<code>`, line break |
