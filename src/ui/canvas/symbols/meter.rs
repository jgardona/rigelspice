//! The voltmeter and the ammeter: a circle with a letter between two straight leads, a `+` at
//! the first pin and a box for the value under the circle (spec 018).

use eframe::egui::{
    Align2, Color32, CornerRadius, FontFamily, Painter, Rect, StrokeKind, Vec2, vec2,
};
use rigelspice_core::geometry::Orientation;
use rigelspice_core::schematic::Component;

use super::{COMPONENT_TEXT, Pen, orient};
use crate::ui::canvas::{View, gv, text};

/// The radius of the circle, in grid units.
const RADIUS: f32 = 1.2;
/// Half the size of the value box. It stays horizontal in every orientation.
const BOX_HALF: Vec2 = Vec2::new(2.0, 0.55);
/// The gap between the circle and the value box.
const GAP: f32 = 0.2;

/// The value box, relative to the symbol origin: on the side of the circle that is below it in
/// the default orientation.
pub fn value_box(o: Orientation) -> Rect {
    let down = orient(o, vec2(0.0, 1.0));
    let reach = down.x.abs() * BOX_HALF.x + down.y.abs() * BOX_HALF.y;
    let center = down * (RADIUS + GAP + reach);
    Rect::from_center_size(center.to_pos2(), 2.0 * BOX_HALF)
}

/// The box around the whole symbol, relative to its origin.
pub(super) fn extent(o: Orientation) -> Rect {
    let a = orient(o, vec2(-2.0, -RADIUS)).to_pos2();
    let b = orient(o, vec2(2.0, RADIUS)).to_pos2();
    Rect::from_two_pos(a, b).union(value_box(o))
}

/// Draws the symbol with `letter` in its circle.
pub(super) fn draw(pen: &Pen<'_>, letter: &str) {
    pen.circle((0.0, 0.0), RADIUS);
    pen.line((-2.0, 0.0), (-RADIUS, 0.0));
    pen.line((RADIUS, 0.0), (2.0, 0.0));
    pen.text((0.0, 0.0), 1.5, letter);
    pen.text((-1.7, -0.7), 0.9, "+");
    let area = value_box(pen.orientation);
    let screen = Rect::from_min_max(
        pen.origin + area.min.to_vec2() * pen.scale,
        pen.origin + area.max.to_vec2() * pen.scale,
    );
    pen.painter.rect_stroke(
        screen,
        CornerRadius::same(2),
        pen.stroke,
        StrokeKind::Middle,
    );
}

/// Writes the name of the meter above the symbol.
pub(super) fn name(painter: &Painter, view: View, canvas: Rect, c: &Component, color: Color32) {
    let area = extent(c.orientation);
    let top = gv(c.position) + vec2(0.0, area.top() - 0.2);
    let designator = c
        .designator
        .as_ref()
        .map_or_else(String::new, ToString::to_string);
    text::draw(
        painter,
        view.to_screen(canvas, top),
        Align2::CENTER_BOTTOM,
        &designator,
        FontFamily::Proportional,
        view.zoom * COMPONENT_TEXT,
        color,
    );
}
