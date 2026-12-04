# Research

## R1. Does ngspice deliver output while running?

Measured with ngspice-47, `ngspice -b` and piped stdout and stderr: the opening lines arrived
after 0.01 s and progress arrived every 0.25 s during a long transient analysis.

- **Decision**: read the existing pipes incrementally.
- **Rejected**: `stdbuf` or a pseudo-terminal; not needed.
- Only ngspice-47 on Linux was measured.

## R2. Carriage-return progress

Progress is written as ` Reference value :  1.18e-02\r`, with no newline. The current reader
splits on `\n` only, so all updates join into one line that appears when a newline finally comes.

- **Decision**: text ended by a lone `\r` is a progress update. The latest one is kept aside and
  shown in the status line while running; it is not added to the log. `\r\n` ends a normal line.
- **Rationale**: the log stays readable and bounded, and the user sees the run advancing. It also
  stops a message that follows progress text on the same line from escaping error detection.
- **Rejected**: one log line per update (thousands of lines of noise).

## R3. Getting output from a running simulation

- **Decision**: `RunHandle::read_output` returns the lines added since the previous call and the
  latest progress, with a default that returns nothing.
- **Rationale**: non-blocking, copies each line once, and existing implementors still compile.
- **Rejected**: putting the log in `RunStatus::Running` (copies the whole log on every poll);
  a channel (changes `start` and every implementor).

## R4. A 100,000-line log

- **Decision**: `ScrollArea::show_rows` with one non-wrapping monospace row per line,
  `stick_to_bottom` to follow the newest line.
- **Consequence**: dragging selects only rows on screen, so a context menu offers **Copy log**
  for the whole text (FR-015).
- **Rejected**: one large text field; it lays out every line each frame.

## R5. Retracting and resizing

- **Decision**: two panel ids, a fixed one holding only the tab strip and a resizable one;
  `Settings` records open state and height, as `dock.rs` does for the plot pane.
- A tab click opens the panel; a click on the selected tab, or the chevron button at the right of
  the tab strip, retracts it.

## R6. Icons

- **Decision**: draw the gear, square and status marks with the painter in `ui/icons.rs`.
- **Rejected**: an icon font or image files (dependency or license work), and text glyphs, which
  depend on the installed fonts.

## R7. Reference

Qucs-S has this in its messages dock, `../qucs_s/qucs/messagedock.cpp` and `messagedock.h`. Only
the layout is followed; no code or assets are copied.
