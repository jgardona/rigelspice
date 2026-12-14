//! Draws a symbol of a symbol file (feature 034) on the schematic, in the gallery and in the
//! Symbol Editor.

use rigelspice_core::symbol::geometry::{self, Primitive, TEXT_HEIGHT};
use rigelspice_core::symbol::{Item, Pin, Point, Symbol};

use super::Pen;

/// Draws the items of `symbol` and the names of its pins.
pub fn draw(pen: &Pen<'_>, symbol: &Symbol) {
    for item in &symbol.items {
        draw_item(pen, item);
    }
    for pin in &symbol.pins {
        draw_pin_name(pen, pin);
    }
}

/// Draws one item.
pub fn draw_item(pen: &Pen<'_>, item: &Item) {
    for primitive in geometry::primitives(item) {
        match primitive {
            Primitive::Line(points) => pen.polyline(&points),
            Primitive::Fill(points) => pen.fill(&points),
            Primitive::Text {
                at,
                text,
                size,
                align,
            } => pen.aligned_text(at, align, size, &text),
        }
    }
}

/// Draws the name of a pin, when it is shown.
pub fn draw_pin_name(pen: &Pen<'_>, pin: &Pin) {
    if pin.show && !pin.name.is_empty() {
        let at = Point::new(pin.at.x + pin.label.x, pin.at.y + pin.label.y);
        pen.aligned_text(geometry::to_grid(at), pin.align, TEXT_HEIGHT, &pin.name);
    }
}
