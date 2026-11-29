# Research: Readable Fonts and Dialogs

Evidence comes from the sources of `egui` 0.37.0, `epaint` 0.37.0 and `egui_plot` 0.38.0, from
this repository, and from the Noto Sans package installed on the development machine.

## R1. Which font file, and where it comes from

**Decision**: the static `NotoSans-Regular.ttf`, version 2.015, copied unchanged into
`assets/fonts/noto-sans/` from the Fedora package `google-noto-sans-fonts` 20260601-3.fc45, and
embedded with `include_bytes!`. SHA-256:
`478c558ea716033cd60c03438f628dfa75694dcf6b5f6d505a2f05fd2b4f3823`.

`OFL.txt` holds the copyright line from the font's name table followed by the SIL Open Font
License 1.1. The installed package has no copy of that license text for this font, so take the
standard text from the `OFL.txt` shipped in the `epaint_default_fonts` crate, replace its
copyright header, and compare the body with the text published at <https://openfontlicense.org>.

**Rationale**: only the regular weight is used (egui draws "strong" text with a color, not a bold
face). Embedding makes the look independent of installed fonts and of the working directory
(FR-002, SC-005).

**Alternatives considered**: the variable `NotoSans[wght].ttf` (about 90 kB larger and no weight
to choose); loading the font from the system (differs between machines, fails when absent);
loading from `assets/` at run time (the binary would depend on its install location).

## R2. How the font and sizes are installed

**Decision**: `ui::theme::install(&Context)` calls `set_fonts` with `FontDefinitions::default()`
plus Noto Sans placed first in the proportional family, and `all_styles_mut` for the sizes, so
both color themes get them. `RigelApp::show` calls it once, before it draws anything.

**Rationale**: the application and the test harness both go through `show`, so tests see what users
see. `set_fonts` applies at once while no text has been laid out in the pass. `Options` keeps
`dark_style` and `light_style` out of persisted memory, so saved state cannot override the theme.
The root `Ui` of the first frame copied the style before the call, and a test showed that frame
with the old sizes, so `show` requests a second pass for it.

**Alternatives considered**: the `eframe` creation closure (tests would not run it);
`set_zoom_factor(15/13)` (also scales the canvas, icons and the smallest window, and leaves small
text below 13 points).

## R3. Characters Noto Sans lacks

**Decision**: keep every default font after Noto Sans in the proportional family, and add the
fixed-width font, Hack, as the last one. Leave the monospace family (Hack first) unchanged.

**Rationale**: egui takes each character from the first font that has it. Of the symbols the
interface uses, Noto Sans Regular has `µ μ Ω ° — • … ² Δ −` and lacks arrows such as `→`. The
default proportional fonts lack `→` too (found during implementation: the message that names
**Simulation → Settings…** showed a missing-character box), while Hack has it, so appending Hack
covers it (FR-004). A test asks the font system for every non-ASCII character of the interface
text. Fixed-width text keeps its face (FR-005), so the text
block size estimate in `canvas/symbols` stays valid.

**Alternatives considered**: replacing the default fonts (loses symbols and emoji); adding Noto
Sans Mono (not requested, and changes text block geometry).

## R4. How dialogs get their size

**Decision**: each dialog sets its content width explicitly every frame (a short dialog only the
greatest one, so that it fits its content), and its scrolling body sets both
`max_height` and `min_scrolled_height` to the room left in the window after the frame, title and
action row. Short dialogs shrink to their content vertically; reading dialogs do not. Each dialog
variant gets its own area id. The title takes one line, shortened with the full text on hover,
because a long title (the parameter dialog repeats the designator being typed) would push the
body out of a small window.

**Rationale**: an egui `Area` offers its content last frame's size as the maximum (the default area
size on the first frame). Without an explicit width and minimum scroll height, content cannot grow
after a validation message appears or the window is enlarged. The signal list already uses this
rule. Today all eight `Dialog` variants share one id, so one dialog starts at the size of the
previous one.

**Alternatives considered**: `egui::Window` for blocking dialogs (no backdrop or input blocking);
resizable dialogs with remembered sizes (not requested).

## R5. Dialog widths and heights

**Decision**:

| Kind | Content width | Height |
|------|---------------|--------|
| Short | content, at most the dialog's greatest width and the room in the window | content, scrolling when taller |
| Reading | outer width 70% of the window, at least 420 | outer height 70% of the window |
| Node label prompt | at least 280 | content |

Greatest widths: 440 by default, 520 for simulation settings and math signals. A least width of
420 was used at first and removed by bug `dialog-extra-width`: it left a large empty area right of
narrow content.

**Rationale**: 70% satisfies the 60% minimum with room for rounding and leaves the dimmed window
visible. At 640 × 420 a 520 point dialog and its 16 point margins fit. In the settings dialog the
path field takes its own row and the buttons move below it, because field and two buttons in one
row do not fit 640 points at the new sizes.

## R6. Visibility and buttons

**Decision**: one frame for all dialogs: window fill, 1.5 point border in the theme's secondary
text color, 16 point inner margin, popup shadow. Blocking dialogs dim the window with black at
alpha 140 (today 100). Action buttons and buttons inside dialogs come from one helper with a
minimum size of 88 × 32 and at least 8 points between neighbors.

**Rationale**: the current popup border is a dark gray on a dark panel and barely separates the
dialog. A border with at least 3:1 contrast against the panel fill is testable in both themes.
egui applies `interact_size.y` as a button's least height but no least width, so a helper is
needed for the width.

**Alternatives considered**: enlarging all buttons application-wide (would crowd the plot header);
a colored title bar (color themes are out of scope).

## R7. Layout that assumes the old text size

**Decision**: derive from the style or measured text:

| Place | Today | Becomes |
|-------|-------|---------|
| Readout column width | 8 points per character, 200 to 480 | width of a monospace digit; upper limit 560 |
| Readout area height | 18 points per line | monospace row height plus spacing |
| Stacked plot Y axis, right axis | 76 and 72 | width of the widest expected label |
| X axis height | 34 | two body rows |
| Cursor label offsets | 16 and 24 points | label size |
| Cursor controls and spectrum readout widths | 240 and 280 | scaled with the text |
| Signal list minimum width, maximum height | 240 and 400 | scaled with the text |
| Parameter fields | 160, 300, 100, 70 | 200, 360, 130, 90 |
| Canvas tool hint | 13 point font | body text style |

`egui_plot` takes axis, legend and item text from the text styles, so it follows the theme.

Found during implementation:

- Readout, measurement and spectrum grids take rows as high as their text rather than as high as a
  control, so that about as many values stay in view as before.
- The readout scroll areas take the whole width of their column; shrinking to their content cut off
  the label `Feature X1`.
- At 640 × 420 every header control fits the pane in each dock position, so the header needs no
  scroll area.
- At the default pane height of 320 points, about a quarter fewer lines of the readout are in view;
  the rest scroll. With the snap controls open, the values below them are out of view. The default
  height is unchanged.

## R8. Testing

**Decision**: `egui_kittest` tests read each dialog's rectangle from the area memory and each
button's rectangle from the accessibility tree, at 1280 × 820 and 640 × 420. Theme tests read the
font definitions and styles. Clipping (SC-004) and reading comfort (SC-006) are checked by hand
with the [quickstart](quickstart.md).

**Rationale**: sizes and containment are exact and stable to assert; whether text looks clipped
across every view is not.

**Alternatives considered**: screenshot comparison (breaks with any font or driver change).

## R9. Following KDE's font sizes

Added after the first implementation, at the maintainer's request.

**Decision**: a platform adapter, `platform::desktop_fonts`, reads the three font keys from
`kdeglobals` when `XDG_CURRENT_DESKTOP` contains `KDE`. It looks in `$XDG_CONFIG_HOME` (else
`$HOME/.config`), then in each directory of `$XDG_CONFIG_DIRS` (else `/etc/xdg`), and takes the
first usable value of each key; a key found nowhere takes KDE's default. `run` turns the result into
the `TextScale` injected into the application.

A value reads `family,point size,pixel size,…`. A positive point size counts as 96 to the inch, so
it is multiplied by 4/3 to give interface points; otherwise the pixel size is used.

**Rationale**: the window system already scales interface points to the display, so scaling by the
font DPI as well would apply it twice. Injection keeps tests independent of the machine they run
on. The files are plain text, so no dependency is needed. Group and key names may carry KDE's
`[$i]` and `[$e]` markers.

**Limits**: sizes are read at start only. `menuFont` and `toolBarFont` are not read: egui has one
text style for buttons and menus, which follows the general font as KDE's dialog buttons do. KDE
has no title size, so titles keep the ratio of 20 to 15.

**Alternatives considered**: the settings portal (needs a D-Bus dependency and offers fonts less
uniformly); running `kreadconfig6` (an external process, absent outside a full KDE install);
following the font family as well (the specification asks for Noto Sans).
