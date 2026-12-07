//! The polarized capacitor in the interface (feature 025): its panel item, and the `+` mark of
//! its symbol at pin 1 in every orientation.

mod common;

use common::fixture;
use eframe::egui::{self, Color32, Context, Pos2, RawInput, Stroke, vec2};
use rigelspice::ui::canvas::symbols::Pen;
use rigelspice::ui::canvas::symbols::{draw_shape, orient};
use rigelspice::ui::component_bar::{PanelGroup, PanelItem};
use rigelspice_core::geometry::{Orientation, Rotation};
use rigelspice_core::schematic::{ComponentKind, ComponentParams};

const SCALE: f32 = 20.0;
const ORIGIN: Pos2 = Pos2::new(100.0, 100.0);

/// The straight segments the symbol draws, in screen points.
fn segments(kind: ComponentKind, orientation: Orientation) -> Vec<[Pos2; 2]> {
    let ctx = Context::default();
    let input = RawInput {
        screen_rect: Some(egui::Rect::from_min_size(Pos2::ZERO, vec2(400.0, 400.0))),
        ..RawInput::default()
    };
    let mut out = ctx.run_ui(input, |ui| {
        let painter = ui.painter().clone();
        let pen = Pen::new(
            &painter,
            ORIGIN,
            SCALE,
            orientation,
            Stroke::new(1.0, Color32::WHITE),
        );
        draw_shape(&pen, &ComponentParams::defaults(kind));
    });
    // Nothing here uploads textures; the assertion in egui only wants the delta dropped.
    out.textures_delta.clear();
    out.shapes
        .into_iter()
        .filter_map(|clipped| match clipped.shape {
            egui::Shape::LineSegment { points, .. } => Some(points),
            _ => None,
        })
        .collect()
}

fn length(s: &[Pos2; 2]) -> f32 {
    (s[0] - s[1]).length()
}

#[test]
fn the_plus_mark_stays_at_pin_1_clear_of_the_wire_in_all_eight_orientations() {
    for mirrored in [false, true] {
        for rotation in [Rotation::R0, Rotation::R90, Rotation::R180, Rotation::R270] {
            let o = Orientation { rotation, mirrored };
            let pin1 = ORIGIN + orient(o, vec2(-2.0, 0.0)) * SCALE;
            let pin2 = ORIGIN + orient(o, vec2(2.0, 0.0)) * SCALE;
            let axis = (pin2 - pin1).normalized();
            // The mark is the two segments of length 0.4 grid units that the plain capacitor
            // does not draw.
            let mark: Vec<[Pos2; 2]> = segments(ComponentKind::PolarizedCapacitor, o)
                .into_iter()
                .filter(|s| (length(s) - 0.4 * SCALE).abs() < 0.01)
                .collect();
            assert_eq!(mark.len(), 2, "{o:?}: a plus is two strokes");
            let center = mark
                .iter()
                .flatten()
                .fold(Pos2::ZERO, |sum, p| sum + p.to_vec2() * 0.25);
            assert!(
                (center - pin1).length() < (center - pin2).length(),
                "{o:?}: the + is nearer pin 1"
            );
            let across = (center - pin1).dot(vec2(-axis.y, axis.x)).abs();
            assert!(across > 0.3 * SCALE, "{o:?}: clear of the lead, {across}");
            // Inside the box of the plain capacitor, so that selection and wiring are unchanged.
            let along = (center - ORIGIN).dot(axis).abs();
            assert!(along < 2.0 * SCALE && across < 0.9 * SCALE, "{o:?}");
        }
    }
}

#[test]
fn the_plain_capacitor_has_no_mark_and_the_polarized_one_has_a_curved_plate() {
    let o = Orientation::default();
    assert!(
        segments(ComponentKind::Capacitor, o)
            .iter()
            .all(|s| (length(s) - 0.4 * SCALE).abs() > 0.01)
    );
    // The curve is a path, so the polarized symbol has one segment fewer than the plain one's
    // two plates and two leads (three: lead, plate, lead) plus the two strokes of the plus.
    assert_eq!(segments(ComponentKind::PolarizedCapacitor, o).len(), 3 + 2);
    assert_eq!(segments(ComponentKind::Capacitor, o).len(), 4);
}

#[test]
fn the_panel_offers_the_polarized_capacitor_next_to_the_plain_one() {
    let items: Vec<&str> = PanelGroup::Passives
        .items()
        .into_iter()
        .map(PanelItem::name)
        .collect();
    let at = items.iter().position(|n| *n == "Capacitor").unwrap();
    assert_eq!(items[at + 1], "Polarized Capacitor", "{items:?}");
    let _ = fixture();
}
