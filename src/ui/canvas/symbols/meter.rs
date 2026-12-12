//! The voltmeter and the ammeter: a circle with a letter between two straight leads, a `+` at
//! the first pin and a box for the value under the circle (spec 018).

use eframe::egui::{Align2, Color32, FontFamily, Painter, Rect, Vec2, vec2};
use rigelspice_core::geometry::Orientation;
use rigelspice_core::schematic::Component;

use super::{CIRCLE_RADIUS, COMPONENT_TEXT, Pen, orient};
use crate::ui::canvas::{View, gv, text};

/// The radius of the circle, in grid units: that of the sources.
const RADIUS: f32 = CIRCLE_RADIUS;
/// Half the height of the symbol without its value box. It reaches beyond the circle to hold the
/// `+`.
pub(super) const BODY_HALF_HEIGHT: f32 = 1.05;
/// Where the `+` of the first pin is written.
const PLUS: Vec2 = Vec2::new(-1.6, -0.6);
/// Half the size of the value box. It stays horizontal in every orientation.
const BOX_HALF: Vec2 = Vec2::new(2.0, 0.55);
/// The gap between the circle and the value box.
const GAP: f32 = 0.2;

/// The area where the value is written, relative to the symbol origin: on the side of the circle
/// that is below it in the default orientation. It is not drawn.
pub fn value_area(o: Orientation) -> Rect {
    let down = orient(o, vec2(0.0, 1.0));
    let reach = down.x.abs() * BOX_HALF.x + down.y.abs() * BOX_HALF.y;
    let center = down * (RADIUS + GAP + reach);
    Rect::from_center_size(center.to_pos2(), 2.0 * BOX_HALF)
}

/// The box around the symbol without its value area, relative to its origin: what the component
/// panel centers in a button.
pub(super) fn body_extent(o: Orientation) -> Rect {
    let a = orient(o, vec2(-2.0, -BODY_HALF_HEIGHT)).to_pos2();
    let b = orient(o, vec2(2.0, BODY_HALF_HEIGHT)).to_pos2();
    Rect::from_two_pos(a, b)
}

/// The box around the whole symbol and its value area, relative to its origin: what the canvas
/// uses to select the meter.
pub(super) fn extent(o: Orientation) -> Rect {
    body_extent(o).union(value_area(o))
}

/// Draws the symbol with `letter` in its circle.
pub(super) fn draw(pen: &Pen<'_>, letter: &str) {
    pen.circle((0.0, 0.0), RADIUS);
    pen.line((-2.0, 0.0), (-RADIUS, 0.0));
    pen.line((RADIUS, 0.0), (2.0, 0.0));
    pen.text((0.0, 0.0), 1.15, letter);
    pen.text((PLUS.x, PLUS.y), 0.9, "+");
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

#[cfg(test)]
mod tests {
    use eframe::egui::{Pos2, pos2};
    use rigelspice_core::geometry::Rotation;

    use super::*;

    fn orientations() -> impl Iterator<Item = Orientation> {
        [Rotation::R0, Rotation::R90, Rotation::R180, Rotation::R270]
            .into_iter()
            .flat_map(|rotation| [false, true].map(|mirrored| Orientation { rotation, mirrored }))
    }

    fn at(o: Orientation, x: f32, y: f32) -> Pos2 {
        orient(o, vec2(x, y)).to_pos2()
    }

    #[test]
    fn meters_have_the_circle_of_the_sources() {
        assert_eq!(RADIUS, super::super::CIRCLE_RADIUS);
    }

    #[test]
    fn the_value_area_keeps_its_size_and_gap() {
        for o in orientations() {
            let area = value_area(o);
            assert!((area.size() - vec2(4.0, 1.1)).length() < 1e-4, "{o:?}");
            let gap = area.distance_to_pos(pos2(0.0, 0.0));
            assert!((gap - (RADIUS + 0.2)).abs() < 1e-4, "{o:?}: {gap}");
        }
    }

    #[test]
    fn a_meter_draws_no_rectangle() {
        use eframe::egui::{Context, RawInput, Shape, Stroke};
        let ctx = Context::default();
        let mut output = ctx.run_ui(RawInput::default(), |ui| {
            let ctx = ui.ctx();
            let painter = ctx.layer_painter(eframe::egui::LayerId::background());
            for o in orientations() {
                let pen = Pen::new(
                    &painter,
                    pos2(100.0, 100.0),
                    10.0,
                    o,
                    Stroke::new(1.0, Color32::RED),
                );
                draw(&pen, "V");
            }
        });
        output.textures_delta.clear();
        let shapes: Vec<_> = output.shapes.iter().map(|s| &s.shape).collect();
        assert!(!shapes.is_empty());
        assert!(shapes.iter().all(|s| !matches!(s, Shape::Rect(_))));
    }

    #[test]
    fn the_body_extent_leaves_out_the_value_area() {
        for o in orientations() {
            let body = body_extent(o);
            assert!(!body.intersects(value_area(o)), "{o:?}");
            assert!(extent(o).contains_rect(body), "{o:?}");
        }
    }

    #[test]
    fn the_extent_holds_the_whole_symbol() {
        for o in orientations() {
            let area = extent(o).expand(1e-4);
            let plus = at(o, PLUS.x, PLUS.y);
            for p in [plus, at(o, -2.0, 0.0), at(o, 2.0, 0.0)] {
                assert!(area.contains(p), "{o:?}: {p:?}");
            }
            assert!(area.contains_rect(value_area(o)), "{o:?}");
            assert!(plus.distance(Pos2::ZERO) > RADIUS, "{o:?}");
            assert!(!value_area(o).contains(plus), "{o:?}");
        }
    }
}
