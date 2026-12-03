# Contract: User Interface

## Tool bar

**Voltmeter** and **Ammeter** buttons replace **Probe**, with icons after the attached image.
They place a part like any component button. No shortcut; `P` becomes free.

## Symbol

- Circle with `V` or `A`; two short straight leads to the pins, as other two-pin parts have
  (user, 2026-12-02: the bent leads of the spec image looked like wires that do not exist).
- `+` beside the `p` pin. Meter name above the circle.
- Value box under the circle. Name, letter, `+` and value stay upright when rotated or mirrored;
  the value box stays horizontal.
- Op result: value and unit only, bold, engineering notation, shortened to fit the box.
  Otherwise empty.

## Selected meter

- Wire segments of the nets on both pins glow in the trace color (stroke 5, 45 % opacity, as
  today). A meter without a displayed trace uses the neutral color of today.
- The meter's traces are highlighted and drawn in front.
- State changes follow the table in [data-model.md](../data-model.md).

## Plot

- Meter signals are listed under **Voltages** and **Currents**; unchecked until checked.
- Pointing at a meter's legend label or signal list row: wires glow while the pointer is there.
- Clicking a legend label: unchanged.
