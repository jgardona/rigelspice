# Research: Voltmeter and Ammeter Probes

## R1. Netlist form of the meters

**Decision**: follow Qucs-S (`qucs/components/iprobe.cpp`, `vprobe.cpp`).

- Ammeter `AM1`: `VAM1 <p> <n> DC 0`.
- Voltmeter `VM1`: `EVM1 VM1 0 <p> <n> 1` and `RVM1 <p> <n> 100meg`.

**Rationale**: ngspice computes the reading in every analysis, including AC phase, so no math
signal is needed. Qucs-S also writes a second 100 MΩ resistor from the source output to ground;
it only loads an ideal source and is left out.

**Alternatives**: computing `v(p) - v(n)` after the run (needs withheld unlabeled voltages and the
reveal machinery that this feature removes); a 0 V source for the voltmeter (a short circuit).

**Names**: element names and the output node are allocated with the existing `NameAllocator`, so
that a designer's own `VAM1` element or `VM1` node label causes a suffix, not a clash.

## R2. Names of the readings

**Decision**: `v(vm1)` and `i(am1)`. After a run the ammeter's vector, which ngspice calls
`i(vam1)`, is renamed. A map built with the netlist (meter → raw vector, shown name) drives this.

**Rationale**: both names carry the meter's name (FR-012). Scripts run inside ngspice and still
use the raw names.

**Limit**: a `.save` line in a text block that omits a meter vector leaves that meter without a
reading; the run message names the meter.

## R3. Emphasis in the plot

**Decision**: `egui_plot`'s `Line::highlight(true)` on the traces of the active meter (and of the
signal pointed at in the list).

**Rationale**: it is what hovering a legend label does (`plot.rs`, `prepare_legend`): a stronger
stroke and the item moved to the front. The legend order does not change. It replaces today's
`width * 2.5`. AC traces are matched with `AcQuantity::strip`.

## R4. Legend labels

**Decision** (user, 2026-12-02): pointing at a meter's legend label makes its wires glow; click
keeps hiding the trace in the plot. The hovered item is read from the plot response
(`hovered_plot_item` covers legend hover); map item id to trace name. The task that does this
MUST first confirm in a test that the response reports legend hover; if not, compare the ids of
the legend entries in plot memory.

**Alternative rejected**: an own legend so that a click selects the meter.

## R5. Selected meter versus editor selection

**Decision**: the application keeps `active_meter: Option<ComponentId>`, separate from the
canvas selection. Only a click (not a drag, rubber band or Select All) changes it.

**Rationale**: pressing to drag already changes the editor selection; tying the toggle to it would
make a click after a drag uncheck a signal that was never checked.

Rules: click on another meter → it becomes active and is checked. Click on the active meter →
none active, signal unchecked. Click elsewhere or `Esc` → none active, check kept. A double click
selects the meter and opens the popup that changes its label (user, 2026-12-02).

## R6. Default display

**Decision**: `PlotView::on_new_results` skips meter signals when it picks a first signal to show.
Checks survive runs through the existing `Selection::retain`.

## R7. Stale and missing readings

**Decision**: value boxes are filled only when the shown plot is an operating point and the
drawing still generates the netlist that was run (compared once per drawing change, not per
frame). A meter with a pin on a net that holds nothing else gets no value, and the run message
names it.

## R8. File format

**Decision**: version 5 for files with meters. Placement annotation
`{"c":"AM1","k":"ammeter",...}` with `"el"` when the element name differs; the loader builds the
meter from the placement and consumes its element lines. Foreign netlist import does not detect
meters.

**Rationale**: older versions would show loose E, R and V elements, so they must refuse the file,
as they do for library parts.

## R9. Removal of the Probe tool

Delete `signal/probe.rs`, `src/app/probing.rs`, `src/ui/canvas/probe.rs`, the tool, `P`, the
`Probed` group, the withheld-vector and reveal parts of `HiddenSignals`, probed operating-point
rows, and the tests `probe_tool.rs`, `probe_perf.rs`, `probe_ngspice.rs`. Keep the bold font.

## R10. Version

0.4.10 → 0.5.0: removing a feature is incompatible before 1.0.0 (Principle VII).
