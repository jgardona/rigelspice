# Data Model: User Manual and Visual Identity

No document, netlist or settings data changes. The entities are repository files and two small
application types.

## Application types

### `WebBrowser` (trait)

| Operation | Input | Result |
|-----------|-------|--------|
| `open` | web address | success, or `BrowserError` with the reason |

Implementations: `SystemBrowser` (real), `UnavailableBrowser` (default, always fails), a fake in
the tests that records addresses and can be told to fail.

### `Dialog::ManualAddress`

| Field | Meaning |
|-------|---------|
| `url` | address of the online manual |
| `reason` | why the browser could not be opened |

State: **Help → User Manual** → browser opens → status message; or browser fails → this dialog →
**OK** or Escape closes it.

### `Command::UserManual`

New menu and shortcut command (`F1`).

## Manual

### Page and coverage

One page per row. Every illustration name is a file `docs/manual/images/<name>.png`.

| Page | Covers (specs) | Illustrations |
|------|----------------|---------------|
| `README.md` | table of contents, version statement | `main-window` |
| `getting-started.md` | prerequisites, build, install, ngspice path, menu entry, icon | `settings-dialog`, the application icon |
| `first-circuit.md` | RC walkthrough to a measured cutoff (001, 003) | `walkthrough-place`, `walkthrough-wired`, `walkthrough-values`, `walkthrough-plot`, `walkthrough-measure` |
| `interface.md` | window, menus, Help, text sizes (005, 006) | `help-menu`, `manual-address` |
| `editing.md` | place, select, wire, labels, undo, clipboard, rotate, mirror, zoom (001) | `editing-selection`, `editing-wire` |
| `components.md` | component panel, all components and parameters, models (002) | `component-panel`, `param-dialog`, `sources`, `semiconductors`, `controlled` |
| `text-blocks.md` | directives, parameters, includes (001, 002) | `text-block` |
| `files.md` | save, open, import, file format (001) | `import-report` |
| `simulation.md` | run, stop, warnings, netlist, log, settings (001) | `run-warnings`, `netlist-view`, `output-log` |
| `plot-pane.md` | docking, zoom, axes, stacked plots, signal list (003, 004) | `plot-pane`, `signal-list`, `stacked-plots`, `ac-plot` |
| `measurements.md` | cursors and measurements (003) | `cursors`, `measure-panel` |
| `math-and-spectrum.md` | math signals, spectrum (003) | `math-dialog`, `spectrum` |
| `export.md` | CSV and PNG (003) | `export-controls` |
| `shortcuts.md` | every keyboard and pointer shortcut | `file-menu` |
| `troubleshooting.md` | simulator not found, failed runs, icon not shown, known limits | `simulator-missing` |

### Screenshot scene

| Field | Meaning |
|-------|---------|
| name | image file name, unique |
| setup | document or example file, actions on the application, simulation if any |
| required labels | interface texts that must be present, so a stale scene fails |
| region | whole window, or a rectangle around the subject |

Rules: each name in the table above has exactly one scene; each image is referenced by a page;
width at most 1000 px.

### Example circuits

`docs/manual/examples/*.cir`, saved by RigelSpice: `rc-lowpass.cir` (walkthrough, transient and
AC), `rectifier.cir` (semiconductors and spectrum), `amplifier.cir` (controlled sources, op-amp,
several signals). Each loads without warnings and simulates successfully.

## Visual identity

### Icon

| Output | Source |
|--------|--------|
| `rigelspice-16.png`, `-32.png` | `icon-small.svg` |
| `rigelspice-48.png`, `-128.png`, `-256.png`, `-512.png` | `icon.svg` |
| installed scalable icon | `icon.svg` |

### Star layout

Positions in a 100 × 100 box, east to the left as seen in the sky, derived from right ascension
and declination (north up), rounded:

| Star | SVG id | x | y |
|------|--------|---|---|
| Meissa | `star-meissa` | 50 | 8 |
| Betelgeuse | `star-betelgeuse` | 28 | 19 |
| Bellatrix | `star-bellatrix` | 60 | 23 |
| Mintaka | `star-mintaka` | 53 | 51 |
| Alnilam | `star-alnilam` | 49 | 55 |
| Alnitak | `star-alnitak` | 44 | 58 |
| Saiph | `star-saiph` | 37 | 91 |
| Rigel | `star-rigel` | 72 | 85 |

The belt may be drawn slightly more spread than these positions, so that its three stars stay
apart at small sizes.

Rules (checked on `icon.svg` and `thumbnail.svg`): all eight ids exist; Rigel has the largest
star and is right of and below the belt; Betelgeuse is left of and above it. `icon-small.svg`
holds `star-rigel` and the three belt stars.

### Thumbnail

`thumbnail.svg` → `thumbnail.png`: 1280 × 640, under 1,000,000 bytes, group `essential` inside
x 40–1240 and y 40–600.

## Feature record

Every later plan states under its constitution check: the manual pages and scenes it changes (or
why none), and the icon and thumbnail review outcome.
