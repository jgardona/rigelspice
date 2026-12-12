# UI Contract: Operating Point Inside the Results Tab

## Tab strip

**Simulation**, **Results**, **Compiler**, in that order. No tab is ever shown disabled. The retract arrow stays in view.

## Results tab

Two areas side by side with a draggable divider:

- **Left**: the results list of spec 030, unchanged (heads Name and Kind, one row per result, shown row filled, click raises `Command::ShowResult(index)`).
- **Right**: the operating-point table of spec 029, unchanged (sections, aligned values, filter, order, readout, reference).
- Each area scrolls on its own. Narrowing the panel never hides one area completely.
- With no results: only "Run a simulation to see its results here." (no split).
- With results but no operating point: right area reads "This run has no operating point. Add .op to see one."

## Effects

| Action | Effect |
| --- | --- |
| Run ends with `.op`, panel open | Results tab selected |
| Run ends with `.op`, panel retracted | Panel stays retracted; status "Operating point ready" |
| Click a plot entry | As spec 030; the table stays visible |
| Click the operating-point entry | Becomes the result shown; plot pane yields its space; no tab change |
| Pick a table row, Results tab open | Net/element glows on the drawing, as before |
| Results tab not shown or panel retracted | No glow from the table |
