# Feature Specification: Readable Fonts and Dialogs

**Feature Branch**: `feature/enhance-font-and-dialogs-readability`

**Created**: 2026-11-29

**Status**: Draft

**Input**: User description: "We need to enhance the font for this application and the dialogs that seems very small. We can use noto sans for linux. We can store noto sans in a assets folder. We need to make the dialogs more visible as they seem very small."

## Context

The application uses the default font and text sizes of its user interface toolkit: 13 points for
body text and buttons, 9 points for small text and 18 points for dialog titles. Dialogs take only
the room their content needs, so short ones appear as small boxes that are easy to overlook and
hard to read.

Terms used below:

- **Interface text**: text in menus, panels, the plot pane, tooltips and dialogs. It does not
  include text drawn on the schematic, which scales with the canvas zoom.
- **Fixed-width text**: text in which every character has the same width, used for the netlist, the
  simulator output, expressions and numeric readouts.
- **Dialog**: any window of the application that asks for input or reports something: error,
  netlist import report, file load warnings, pre-simulation warnings, unsaved changes, netlist
  view, simulator output, simulation settings, component parameters, math signals and node label.
- **Reading dialog**: the netlist view and the simulator output.
- **Short dialog**: every other dialog.
- **Point**: the interface unit of size, which follows the desktop's display scaling.
- **Smallest window**: 640 × 420 points, the smallest size the application window allows.

## User Scenarios & Testing *(mandatory)*

### User Story 1 - Read and operate dialogs comfortably (Priority: P1)

The designer opens a dialog, for example to edit a component or to answer the unsaved-changes
question. The dialog is clearly set apart from the rest of the window, is wide enough to read
without effort, and has large text, fields and buttons.

**Why this priority**: small dialogs are the most pressing complaint. Making them larger and more
visible is useful even if the font stays the same.

**Independent Test**: open each dialog at the default window size and at the smallest window size,
and check its size, text, buttons and separation from the background.

**Acceptance Scenarios**:

1. **Given** the default window size, **When** any short dialog other than the node label prompt
   opens, **Then** it fits its content, with the same visible margin on every side.
2. **Given** an open dialog, **When** the user looks at the window, **Then** the dialog stands out
   through a visible border and, for dialogs that block the rest of the application, a dimmed
   background.
3. **Given** an open dialog, **When** it is shown, **Then** its title is clearly larger than its
   body text and its buttons are at least 32 points high and 88 points wide.
4. **Given** the netlist view or the simulator output, **When** it opens, **Then** it uses at least
   60% of the window width and 60% of the window height, and enlarging the window enlarges it.
5. **Given** a dialog whose content is taller than the window, **When** it is shown, **Then** the
   content scrolls and the title and action buttons stay visible.
6. **Given** the smallest window, **When** any dialog opens, **Then** it lies fully inside the
   window and every field and button can be reached.
7. **Given** the node label prompt is opened near a window edge, **When** it appears, **Then** it is
   at least 280 points wide and lies fully inside the window.
8. **Given** any dialog, **When** the user uses its fields, buttons and keys, **Then** they do what
   they did before this feature.

---

### User Story 2 - Read the whole application in a clearer, larger font (Priority: P2)

The designer sees all interface text in Noto Sans at a comfortable size: menus, tooltips, panels,
the plot pane, dialogs and the schematic.

**Why this priority**: it improves everyday reading across the application. It changes the layout of
every panel, so it follows the dialog fix.

**Independent Test**: start the application on a Linux system without Noto Sans installed, and
compare the typeface and text sizes in the menus, panels, plot pane, dialogs and schematic.

**Acceptance Scenarios**:

1. **Given** a Linux system with or without Noto Sans installed, **When** the application starts,
   **Then** interface text and the proportional text on the schematic appear in Noto Sans.
2. **Given** a desktop other than KDE, **When** interface text is shown, **Then** body, button and
   fixed-width text are 15 points, titles 20 points and the smallest text 13 points.
3. **Given** the default window size, **When** the larger text is in use, **Then** no label, menu
   entry or button is clipped or overlaps another.
4. **Given** the smallest window, **When** the user works with menus, the component panel and the
   plot pane, **Then** every control remains reachable, by wrapping, scrolling or shortening with
   the full text available on hover.
5. **Given** a schematic at any zoom level, **When** the new font is in use, **Then** names and
   values still grow and shrink with the zoom and stay attached to their components.
6. **Given** a plot with displayed signals, **When** it is exported as an image, **Then** the image
   uses the same font as the screen.
7. **Given** a KDE desktop, **When** the application starts, **Then** body, button, fixed-width and
   smallest text have the sizes chosen in the desktop's font settings, and titles are a third
   larger than the body text.
8. **Given** a KDE desktop whose font sizes were changed, **When** the application is started again,
   **Then** it uses the new sizes.

---

### Edge Cases

- A character that Noto Sans does not contain (for example a symbol or a letter of another script
  in a file name, a text block or simulator output) is drawn with another available font, as it is
  today; no character that displays today turns into a missing-character box.
- Characters used for electrical values and by the interface, such as `µ`, `Ω`, `°`, `—`, `…` and
  `•`, display correctly.
- Very long text in a dialog (a long error message, file path or warning list) wraps or scrolls and
  never pushes the dialog past the window edges.
- A long list of piecewise-linear points or math signals scrolls inside its dialog while the action
  buttons stay visible.
- The window is resized while a dialog is open: the dialog adjusts and stays inside the window.
- The desktop uses display scaling: text and dialogs scale with it once, not twice.
- Settings saved by an earlier version (plot pane dock side and size) are still honored.
- A KDE font setting that is missing means KDE's own default; one that cannot be read is ignored.
- A very small or very large KDE font size is limited to between 8 and 32 points, and dialogs stay
  inside the window at both limits.
- The plot pane is docked narrow or low: the larger text does not make its controls unreachable.

## Requirements *(mandatory)*

### Functional Requirements

**Font**

- **FR-001**: The application MUST display all proportional interface text and proportional
  schematic text in Noto Sans.
- **FR-002**: The Noto Sans font files MUST be stored in an assets folder of the project and be
  delivered as part of the application, so that it looks the same whether or not the font is
  installed on the system and needs no network access.
- **FR-003**: The license text of the font MUST be stored with the font files and be distributed
  with the application as that license requires.
- **FR-004**: Characters missing from Noto Sans MUST fall back to another available font.
- **FR-005**: Fixed-width text MUST remain fixed-width.

**Text size**

- **FR-006**: On desktops other than KDE, interface body, button, input and fixed-width text MUST
  be 15 points, titles 20 points and the smallest interface text 13 points.
- **FR-019**: On a KDE desktop, body, button and input text MUST follow the desktop's general font
  size, fixed-width text its fixed-width font size and the smallest text its smallest readable font
  size, converted from the desktop's unit (1 of its points is 4/3 interface points). Titles MUST be
  4/3 of the body size. Every size is limited to between 8 and 32 interface points. The sizes are
  read when the application starts, and only sizes are taken from the desktop, not typefaces.
- **FR-007**: Controls and the areas that hold text MUST grow with the text, so that nothing is
  clipped or overlapped.
- **FR-008**: At the smallest window, every control reachable today MUST remain reachable.
- **FR-009**: Schematic text MUST keep scaling with the canvas zoom.

**Dialogs**

- **FR-010**: Short dialogs, except the node label prompt, MUST fit their content, so that no
  side has more empty room than the margin, up to a greatest content width of 440 points (520 for
  simulation settings and math signals). The node label prompt MUST be at least 280 points wide.
  (Changed on 2026-11-29 by bug `dialog-extra-width`; before, short dialogs were at least 420
  points wide.)
- **FR-011**: Reading dialogs MUST use at least 60% of the window width and height and follow
  window resizing.
- **FR-012**: Every dialog MUST have a visible border, a margin of at least 16 points around its
  content and a title that is clearly larger than the body text.
- **FR-013**: Dialogs that block the rest of the application MUST dim it while they are open.
- **FR-014**: Dialog buttons MUST be at least 32 points high and 88 points wide and be separated
  from each other so that neighbors are not hit by mistake.
- **FR-015**: Text input fields in dialogs MUST be wide enough to show their usual content, such as
  a component value, an expression or a file path, and MUST grow with the larger text.
- **FR-016**: Every dialog MUST stay fully inside the window. Content that does not fit MUST scroll,
  with the title and action buttons kept visible.
- **FR-017**: These requirements MUST apply to every dialog listed in Context. The file chooser
  provided by the operating system is excluded.
- **FR-018**: Dialog contents, actions and keyboard behavior MUST stay as they are today.

## Success Criteria *(mandatory)*

### Measurable Outcomes

- **SC-001**: On a KDE desktop, body text matches the size of body text in the desktop's own
  applications. Elsewhere it is 15% larger than before (15 points instead of 13).
- **SC-002**: All 11 dialogs listed in Context meet the size, margin and button requirements.
- **SC-003**: At both the default and the smallest window size, 100% of dialogs lie fully inside the
  window with all actions reachable.
- **SC-004**: No clipped or overlapping text is found in a review of every menu, panel, plot pane
  view and dialog at the default window size.
- **SC-005**: On a Linux system without Noto Sans installed and without network access, the
  application shows Noto Sans.
- **SC-006**: The project maintainer reviews the main window and the dialogs and judges them
  comfortable to read without moving closer to the screen.

## Assumptions

- Noto Sans and an assets folder are choices made in the request, so they appear here as
  requirements.
- "Use Noto Sans for Linux" means Linux is the system this is verified on. Because the font is
  delivered with the application, it is used on every system the application runs on, with no
  per-system difference.
- Fixed-width text keeps its present typeface and only grows, because Noto Sans is proportional.
- Only the weight needed for current interface text is required; the application does not add new
  uses of bold or italic.
- The sizes in this specification (15, 20, 13, 440, 520, 280, 32 and 88 points and 60%) are chosen
  defaults, since the request gives no numbers. They can be changed with `/speckit-clarify`.
- The maintainer reviewed the first sizes (16 for body text, 22 for titles) on 2026-11-29 and
  lowered them to 15 and 20.
- Later that day the maintainer asked for the sizes to follow KDE's font settings (FR-019). With
  KDE's defaults the body text is 13.3 interface points, smaller than the 15 used elsewhere.
- Display scaling is applied by the windowing system, as before; the font sizes are not scaled
  again.
- A setting that lets the user choose the font or text size is out of scope.
- Color themes, dialog wording and the arrangement of fields inside dialogs are out of scope,
  except for changes needed to fit the larger sizes.
- The font license (SIL Open Font License 1.1 for Noto Sans) is not in the constitution's list of
  licenses accepted without approval; the plan must record the maintainer's approval.
