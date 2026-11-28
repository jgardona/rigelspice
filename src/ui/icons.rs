//! Icons of the component panel. Component icons are the canvas symbols themselves, fitted
//! into the button (feature 002, FR-002); the tools have their own small drawings.

use eframe::egui::{Color32, Painter, Pos2, Rect, Shape, Stroke, vec2};
use rigelspice_core::geometry::Orientation;
use rigelspice_core::schematic::{ComponentKind, ComponentParams};

use super::canvas::PlaceKind;
use super::canvas::symbols::{Pen, draw_shape, symbol_center, symbol_half_extent};
use super::component_bar::{PanelItem, ToolKind};

/// Free space between a symbol and the button edge, in points.
const MARGIN: f32 = 4.0;

/// Width of icon strokes, in points.
const STROKE_WIDTH: f32 = 1.4;

/// Draws the icon of `item` inside `rect`.
pub fn draw(painter: &Painter, rect: Rect, item: PanelItem, color: Color32) {
    let stroke = Stroke::new(STROKE_WIDTH, color);
    match item {
        PanelItem::Place(PlaceKind::Component(kind)) => component(painter, rect, kind, stroke),
        PanelItem::Place(PlaceKind::TextBlock) => text_block(painter, rect, stroke),
        PanelItem::Tool(ToolKind::Select) => pointer(painter, rect, stroke),
        PanelItem::Tool(ToolKind::Wire) => wire(painter, rect, stroke),
        PanelItem::Tool(ToolKind::Label) => label(painter, rect, stroke),
    }
}

/// The screen origin and the points per grid unit that center a symbol in `rect`.
fn fit(rect: Rect, params: &ComponentParams) -> (Pos2, f32) {
    let o = Orientation::default();
    let half = symbol_half_extent(params, o);
    let scale = (rect.width().min(rect.height()) - 2.0 * MARGIN) / (2.0 * half.max_elem());
    (rect.center() - symbol_center(params, o) * scale, scale)
}

fn component(painter: &Painter, rect: Rect, kind: ComponentKind, stroke: Stroke) {
    let params = ComponentParams::defaults(kind);
    let (origin, scale) = fit(rect, &params);
    let pen = Pen::new(painter, origin, scale, Orientation::default(), stroke);
    draw_shape(&pen, &params);
}

/// Maps offsets given as fractions of the button side, from its center.
fn at(rect: Rect, points: &[(f32, f32)]) -> Vec<Pos2> {
    let side = rect.width().min(rect.height());
    points
        .iter()
        .map(|&(x, y)| rect.center() + vec2(x, y) * side)
        .collect()
}

fn line(painter: &Painter, rect: Rect, points: &[(f32, f32)], stroke: Stroke) {
    painter.add(Shape::line(at(rect, points), stroke));
}

fn outline(painter: &Painter, rect: Rect, points: &[(f32, f32)], stroke: Stroke) {
    painter.add(Shape::closed_line(at(rect, points), stroke));
}

/// A mouse pointer.
fn pointer(painter: &Painter, rect: Rect, stroke: Stroke) {
    outline(
        painter,
        rect,
        &[
            (-0.18, -0.32),
            (-0.18, 0.24),
            (-0.04, 0.11),
            (0.07, 0.34),
            (0.17, 0.29),
            (0.06, 0.07),
            (0.24, 0.06),
        ],
        stroke,
    );
}

/// A right-angled wire with a dot at each end.
fn wire(painter: &Painter, rect: Rect, stroke: Stroke) {
    let path = [(-0.28, 0.22), (0.0, 0.22), (0.0, -0.22), (0.28, -0.22)];
    line(painter, rect, &path, stroke);
    let radius = rect.size().min_elem() * 0.07;
    for p in at(rect, &[path[0], path[3]]) {
        painter.circle_filled(p, radius, stroke.color);
    }
}

/// A tag with a pointed end.
fn label(painter: &Painter, rect: Rect, stroke: Stroke) {
    outline(
        painter,
        rect,
        &[
            (-0.33, -0.19),
            (0.12, -0.19),
            (0.34, 0.0),
            (0.12, 0.19),
            (-0.33, 0.19),
        ],
        stroke,
    );
    let radius = rect.size().min_elem() * 0.045;
    painter.circle_stroke(at(rect, &[(0.13, 0.0)])[0], radius, stroke);
}

/// A page with lines of text.
fn text_block(painter: &Painter, rect: Rect, stroke: Stroke) {
    outline(
        painter,
        rect,
        &[(-0.24, -0.32), (0.24, -0.32), (0.24, 0.32), (-0.24, 0.32)],
        stroke,
    );
    for (y, end) in [(-0.18, 0.14), (-0.06, 0.06), (0.06, 0.14), (0.18, 0.0)] {
        line(painter, rect, &[(-0.14, y), (end, y)], stroke);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use eframe::egui::pos2;

    #[test]
    fn every_symbol_fits_its_button() {
        let rect = Rect::from_min_size(pos2(10.0, 20.0), vec2(40.0, 40.0));
        for kind in ComponentKind::ALL {
            let params = ComponentParams::defaults(kind);
            let (origin, scale) = fit(rect, &params);
            let o = Orientation::default();
            let half = symbol_half_extent(&params, o) * scale;
            let center = origin + symbol_center(&params, o) * scale;
            let bounds = Rect::from_center_size(center, 2.0 * half);
            assert!(rect.expand(0.01).contains_rect(bounds), "{kind:?}");
            assert!((center - rect.center()).length() < 0.01, "{kind:?}");
        }
    }
}
