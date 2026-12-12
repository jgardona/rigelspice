# UI Contract: Meters Without the Value Box

## Canvas

1. A Voltmeter or Ammeter draws only: circle, letter, `+`, two leads. No rectangle in any orientation or state (normal, selected, hovered, glowing).
2. After a successful `.op` run each meter shows its value as bold text centered in the value area: same position, size and shrink rule as before. Before a run, after other analyses and after a failed run nothing is drawn there.
3. Clicking where the value text goes still selects the meter; the name stays above the symbol.

## Component panel

1. The Voltmeter and Ammeter buttons show the symbol without a rectangle, centered in the button, with the circle at the scale of the source buttons.
2. Buttons keep their tooltips and behavior.
