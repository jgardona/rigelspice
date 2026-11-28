# Contract: Netlist Generation

`generate(&Schematic) -> Result<Netlist, GenerateError>` is a pure function in `rigelspice-core`.
`Netlist::text()` is what **Simulation → Show Netlist** displays and what is sent to ngspice
(FR-005, FR-025). The file writer ([file-format.md](file-format.md)) adds annotations around the
same lines.

## Element lines

Nodes are written in the terminal order given in [data-model.md](../data-model.md). Empty optional
values are omitted. All values are written exactly as typed (FR-014).

| Kind | Line |
|------|------|
| Resistor | `R<n> <p> <n> <r>[ tc1=<tc1>][ tc2=<tc2>]` |
| Capacitor | `C<n> <p> <n> <c>[ ic=<ic>]` |
| Inductor | `L<n> <p> <n> <l>[ ic=<ic>]` |
| DC source | `V<n> <p> <n> DC <dc>` |
| AC source | `V<n> <p> <n> DC <dc> AC <ac_mag> <ac_phase> SIN(<sin_offset> <sin_ampl> <sin_freq> <sin_delay> <sin_damping> <sin_phase>)` |
| Voltage switch | `S<n> <p> <n> <cp> <cn> sw_S<n> <ON\|OFF>` followed later by `.model sw_S<n> SW(VT=<vt> VH=<vh> RON=<ron> ROFF=<roff>)` |
| Current switch | `W<n> <p> <n> <control> csw_W<n> <ON\|OFF>` followed later by `.model csw_W<n> CSW(IT=<it> IH=<ih> RON=<ron> ROFF=<roff>)` |
| Ground | no line; its net is `0` |

(`<n>` in the designator column stands for the designator's number part.)

## Nodes

- A ground net is written as `0`.
- A labeled net uses the label name.
- Unlabeled nets are named `n001`, `n002`, … ordered by each net's smallest (y, x) grid point, and
  skip any name already used by a label or appearing as a token in a text block (R7).
- An unconnected terminal gets its own single-terminal net. Generation still succeeds; the check
  reports `UnconnectedTerminal`.

## Output order

Title, element lines (order as in file-format rule 6), switch model lines, text block contents in
reading order, `.end`. If a text block already ends with `.end`, that line is not duplicated, and
any text after it is dropped with a warning.

## Errors

`GenerateError::ConflictingLabels`. `GenerateError::InvalidValue { designator, param }` is raised
for an empty required value (it should be unreachable through the UI, but it is guarded).

## Verification

- Golden-text unit tests for each kind.
- The `ngspice-tests` feature runs each kind through ngspice and compares it with a hand-written
  equivalent netlist within 0.1 % (SC-002).

Source reference: `../qucs_s/qucs/components/{resistor,capacitor,inductor,volt_dc,volt_ac,switch}.cpp`
(the `spice_netlist` functions) informed the parameter sets. Output syntax follows the ngspice
manual, not Qucs-S.
