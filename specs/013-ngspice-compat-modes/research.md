# Research: ngspice Compatibility Modes

All observations were made on 2026-12-01 with ngspice 47 (`ngspice-47-1.fc45`) on the development
machine, in temporary folders. "Manual" is the installed `ngspice-47.pdf`.

## R1. The modes

**Decision**: offer the twelve entries of the [spec](spec.md#offered-modes): none, `ps`, `psa`,
`lt`, `lta`, `ltps`, `ltpsa`, `hs`, `hsa`, `spe`, `ki`, `s3`. Approved by the maintainer on
2026-12-01.

**Evidence**: manual, section 12.11, table 12.2 lists the flags `a`, `ps`, `hs`, `spe`, `lt`, `s3`,
`ll`, `ki`, `eg`, `mc`, and says that `a` may be combined and that `ps` and `hs` exclude each other.
Set in a start-up file, each offered code was reported as:

| Code | `Compatibility modes selected:` |
|------|---------------------------------|
| `ps`, `psa` | `ps`, `ps a` |
| `lt`, `lta` | `lt`, `lt a` |
| `ltps`, `ltpsa` | `ps lt`, `ps lt a` |
| `hs`, `hsa` | `hs`, `hs a` |
| `spe`, `ki`, `s3` | `spe`, `ki`, `s3` |

Without a mode it prints `No compatibility mode selected!`. A script that sources another file can
make ngspice print that line more than once; the last report before the circuit is the one in use.

The manual's variable list (section 13.7) calls `all` the default; section 12.11.1 and the program
say that no mode is the default.

**Left out**: `eg` wrote the voltages of a raw file as `in`, `out` instead of `v(in)`, `v(out)`.
`mc`, `ll` and `a` as the spec explains.

## R2. How a chosen mode reaches ngspice

**Decision**: for a mode other than **Not set**, write a file `.spiceinit` into the temporary run
folder, beside the netlist: first the bytes of the start-up file that ngspice would have read
otherwise, if any, then a line break and `set ngbehavior=<code>`. For **Not set**, write nothing.

**Rationale**: ngspice reads one start-up file, the first that it finds, and the folder of the
netlist comes first (manual, section 12.6). Observed:

| Situation | Mode reported |
|-----------|---------------|
| start-up file in `HOME` | that file's |
| and one in the current folder | the current folder's |
| and `SPICE_USERINIT_DIR` set | that folder's |
| and one beside the netlist | **the netlist folder's** |
| a copy of the user's file with `set ngbehavior=lta` appended | `lt a`; the user's other commands ran |

A relative `source` in a start-up file was resolved against the current folder, in the original
and in the copy alike; one that exists only beside the user's file failed in the original place
too. The current folder does not change, so such lines behave as before. Bytes that are not UTF-8
passed through, so the file is copied as bytes.

**Alternatives considered**:

| Alternative | Result |
|-------------|--------|
| `-D ngbehavior=<code>` | a mode in the user's start-up file overrode it |
| `-n -D ngbehavior=<code>` | the mode won, but the user's whole configuration is skipped (breaks FR-005) |
| `pre_set ngbehavior=<code>` in a `.control` section | did not change the mode |
| `source <user file>` in the generated file | fatal error: `source` reads a circuit, not a start-up file |
| a start-up file in the circuit's folder | writes into the user's folder, and replaces a file of theirs |
| changing `HOME` or `SPICE_USERINIT_DIR` | a file in the current folder or the netlist folder still has priority or must be copied anyway |

## R3. Which user file is copied

**Decision**: look in `SPICE_USERINIT_DIR`, then the folder ngspice runs in (the circuit's folder,
else the application's current folder), then `HOME`, then `USERPROFILE`. In each folder take
`.spiceinit`, else `spice.rc`. The first path that exists ends the search; if it cannot be read as
a file, nothing is copied.

**Evidence**: observed with ngspice 47: `spice.rc` in the current folder beat `.spiceinit` in
`HOME`; `spice.rc` in `SPICE_USERINIT_DIR` beat `.spiceinit` in the current folder; `.spiceinit`
beat `spice.rc` in one folder; a folder named `.spiceinit` in the current folder stopped the
search.

The folders and variables are passed to the search as values, so tests need not change the
environment of the test process.

## R4. Accepted limits

- A start-up file of the user with an unclosed control structure, such as `if` without `end`,
  swallows the appended line. The log then reports no mode or the user's. The file is faulty
  without RigelSpice too. Recorded as an edge case of the spec.
- An ngspice that does not search the netlist folder would ignore the mode; its log shows which
  mode it selected. The target is ngspice 47.
- Windows is not gated and the search order was not observed there.

## R5. Effect on circuits and signals

Observed on a circuit with `.param`, a diode model, a behavioral source, `.tran` and `.ac`: no
error in any offered mode, and the same signal names in the raw file.

All 46 bundled examples were run in each mode: no error line and exit status 0 in every mode, with
one exception: `b-sources/tunnel-diode-b-source.cir` fails in `s3`. Only exit status and error
lines were compared, not the simulated values.

A resistor written `4K7` across 1 V draws 250 µA without a mode and 212.766 µA in `lt`, `lta` and
`ltpsa` (1 V / 4700 Ω). So `lt` also changes how the circuit's own values are read, which its
description in the list says.

## R6. Keeping the choice

**Decision**: `Settings` stores the code as text (empty for **Not set**) through its own
serialization functions; an unknown text loads as **Not set**.

**Rationale**: settings are read as one value, and a failure loses all of them
(`Settings::load` falls back to defaults). Deriving serialization on the enum would fail on an
unknown name and break FR-008.

**Alternative considered**: serde attributes on the core enum, which ties the stored form to
variant names.

## R7. The list and the dialog

**Decision**: an `egui::ComboBox` labelled **Compatibility mode**, as wide as its longest entry,
tall enough for all entries and no taller than the window; the description below it keeps room for
two lines. `Escape` closes the open list only, as the AC view list does; with the list closed it
closes the dialog like **Cancel**.

**Finding**: the settings dialog does not close on `Escape` today. The approved spec (user story 2,
scenario 2) asks for it, so this feature adds it.

## R8. Version

**Decision**: each commit increments the patch version, starting from 0.4.5, as features 011 and
012 did.

**To note**: `RunRequest` gains a public field and `DialogOutcome::SettingsOk` changes shape, which
breaks code that builds them by hand. Nothing outside this repository is known to do so. If the
maintainer counts that as an incompatible change, Principle VII asks for 0.5.0.
