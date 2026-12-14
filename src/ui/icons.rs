//! Icons of the component panel. Component icons are the canvas symbols themselves, fitted
//! into the button (feature 002, FR-002); the tools and paintings have their own small
//! drawings.

use eframe::egui::epaint::EllipseShape;
use eframe::egui::{Align2, Color32, FontId, Painter, Pos2, Rect, Shape, Stroke, vec2};
use rigelspice_core::geometry::Orientation;
use rigelspice_core::painting::draft::PaintingTool;
use rigelspice_core::painting::geometry::flatten_arc;
use rigelspice_core::painting::{Area, FULL_TURN, PaintPoint};
use rigelspice_core::schematic::{ComponentKind, ComponentParams};
use rigelspice_core::symbol::{
    self,
    geometry::{self, Primitive},
};

use super::canvas::PlaceKind;
use super::canvas::symbols::{Pen, draw_shape, icon_center, icon_half_extent};
use super::component_bar::{PanelItem, ToolKind};
use super::symbol_editor::tools::SymbolTool;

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
        PanelItem::Paint(tool) => painting(painter, rect, tool, stroke),
    }
}

/// Draws the icon of a Symbol Editor tool inside `rect`. Tools that the component panel also
/// has share its icons.
pub fn symbol_tool(painter: &Painter, rect: Rect, tool: SymbolTool, color: Color32) {
    let stroke = Stroke::new(STROKE_WIDTH, color);
    let paint = |item| draw(painter, rect, PanelItem::Paint(item), color);
    let triangle = [(-0.3, 0.26), (0.3, 0.26), (0.0, -0.3)];
    match tool {
        SymbolTool::Select => draw(painter, rect, PanelItem::Tool(ToolKind::Select), color),
        SymbolTool::Line => paint(PaintingTool::Line),
        SymbolTool::Rectangle => paint(PaintingTool::Rectangle),
        SymbolTool::FilledRectangle => paint(PaintingTool::FilledRectangle),
        SymbolTool::Ellipse => paint(PaintingTool::Ellipse),
        SymbolTool::FilledEllipse => paint(PaintingTool::FilledEllipse),
        SymbolTool::Arc => paint(PaintingTool::Arc),
        SymbolTool::Text => paint(PaintingTool::Text),
        // A lead that ends at a connection dot.
        SymbolTool::Pin => {
            line(painter, rect, &[(-0.3, 0.0), (0.2, 0.0)], stroke);
            painter.circle_filled(
                rect.center() + vec2(0.26, 0.0) * rect.width(),
                0.08 * rect.width(),
                color,
            );
        }
        SymbolTool::Triangle => outline(painter, rect, &triangle, stroke),
        SymbolTool::FilledTriangle => {
            let points = triangle
                .iter()
                .map(|&(x, y)| rect.center() + vec2(x, y) * rect.width())
                .collect();
            painter.add(Shape::convex_polygon(points, color, stroke));
        }
        SymbolTool::Coil => wound(painter, rect, true, stroke),
        SymbolTool::Zigzag => wound(painter, rect, false, stroke),
    }
}

/// A coil or a zigzag as the editor draws it, across `rect`.
fn wound(painter: &Painter, rect: Rect, coil: bool, stroke: Stroke) {
    let (a, b) = (symbol::Point::new(-35, -14), symbol::Point::new(35, 14));
    let item = if coil {
        symbol::Item::Coil { a, b }
    } else {
        symbol::Item::Zigzag { a, b }
    };
    for primitive in geometry::primitives(&item) {
        if let Primitive::Line(points) = primitive {
            // A hundred symbol units, one grid unit, span the button.
            line(painter, rect, &points, stroke);
        }
    }
}

/// The screen origin and the points per grid unit that center a symbol in `rect`.
fn fit(rect: Rect, params: &ComponentParams) -> (Pos2, f32) {
    let o = Orientation::default();
    let half = icon_half_extent(params, o);
    let scale = (rect.width().min(rect.height()) - 2.0 * MARGIN) / (2.0 * half.max_elem());
    (rect.center() - icon_center(params, o) * scale, scale)
}

fn component(painter: &Painter, rect: Rect, kind: ComponentKind, stroke: Stroke) {
    if kind.is_file_component() {
        file_component(painter, rect, kind, stroke);
        return;
    }
    let params = ComponentParams::defaults(kind);
    let (origin, scale) = fit(rect, &params);
    let pen = Pen::new(painter, origin, scale, Orientation::default(), stroke);
    draw_shape(&pen, &params);
}

/// The icons of the file components: a chip over an open book, a written page with leads, and
/// boxes marked with the element letter.
fn file_component(painter: &Painter, rect: Rect, kind: ComponentKind, stroke: Stroke) {
    let draw = |points: &[(f32, f32)]| line(painter, rect, points, stroke);
    let framed = |x: f32, y: f32| {
        outline(painter, rect, &[(-x, -y), (x, -y), (x, y), (-x, y)], stroke);
    };
    let letter = |text: &str| {
        painter.text(
            rect.center(),
            Align2::CENTER_CENTER,
            text,
            FontId::proportional(rect.height() * 0.42),
            stroke.color,
        );
    };
    match kind {
        ComponentKind::SpiceLibrary => {
            // The chip.
            outline(
                painter,
                rect,
                &[(-0.2, -0.38), (0.2, -0.38), (0.2, -0.04), (-0.2, -0.04)],
                stroke,
            );
            for y in [-0.3, -0.21, -0.12] {
                draw(&[(-0.3, y), (-0.2, y)]);
                draw(&[(0.2, y), (0.3, y)]);
            }
            // The open book.
            draw(&[(0.0, 0.16), (-0.18, 0.08), (-0.36, 0.14), (-0.36, 0.36)]);
            draw(&[(-0.36, 0.36), (-0.18, 0.3), (0.0, 0.38), (0.18, 0.3)]);
            draw(&[(0.18, 0.3), (0.36, 0.36), (0.36, 0.14), (0.18, 0.08)]);
            draw(&[(0.18, 0.08), (0.0, 0.16), (0.0, 0.38)]);
        }
        ComponentKind::SpiceNetlist => {
            // A page with a folded corner, written lines and a lead on each side.
            outline(
                painter,
                rect,
                &[
                    (-0.24, -0.36),
                    (0.1, -0.36),
                    (0.24, -0.22),
                    (0.24, 0.36),
                    (-0.24, 0.36),
                ],
                stroke,
            );
            draw(&[(0.1, -0.36), (0.1, -0.22), (0.24, -0.22)]);
            for y in [-0.08, 0.06, 0.2] {
                draw(&[(-0.14, y), (0.14, y)]);
            }
            draw(&[(-0.38, 0.06), (-0.24, 0.06)]);
            draw(&[(0.24, 0.06), (0.38, 0.06)]);
        }
        _ => {
            framed(0.24, 0.32);
            for y in [-0.16, 0.16] {
                draw(&[(-0.38, y), (-0.24, y)]);
                draw(&[(0.24, y), (0.38, y)]);
            }
            letter(if kind == ComponentKind::SpiceGeneric {
                "Z"
            } else {
                "A"
            });
        }
    }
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

/// The opacity of the inside of a filled painting icon, relative to its lines.
const ICON_FILL: f32 = 0.35;

/// A small drawing of what a painting tool places.
fn painting(painter: &Painter, rect: Rect, tool: PaintingTool, stroke: Stroke) {
    let fill = stroke.color.gamma_multiply(ICON_FILL);
    match tool {
        PaintingTool::Line => line(painter, rect, &[(-0.28, 0.28), (0.28, -0.28)], stroke),
        PaintingTool::Arrow => {
            line(painter, rect, &[(-0.28, 0.28), (0.28, -0.28)], stroke);
            let head = [(0.04, -0.24), (0.28, -0.28), (0.24, -0.04)];
            line(painter, rect, &head, stroke);
        }
        PaintingTool::Ellipse | PaintingTool::FilledEllipse => {
            let side = rect.width().min(rect.height());
            let radius = vec2(0.32, 0.22) * side;
            let inside = if tool == PaintingTool::FilledEllipse {
                fill
            } else {
                Color32::TRANSPARENT
            };
            painter.add(Shape::Ellipse(EllipseShape {
                center: rect.center(),
                radius,
                fill: inside,
                stroke,
                angle: 0.0,
            }));
        }
        PaintingTool::Text => {
            line(
                painter,
                rect,
                &[(-0.24, 0.3), (0.0, -0.3), (0.24, 0.3)],
                stroke,
            );
            line(painter, rect, &[(-0.14, 0.08), (0.14, 0.08)], stroke);
        }
        PaintingTool::Arc => {
            // Three quarters of an ellipse, open at the lower right.
            let area = Area::new(PaintPoint::new(-310, -220), PaintPoint::new(310, 220));
            let points: Vec<(f32, f32)> = flatten_arc(area, FULL_TURN / 10, FULL_TURN * 3 / 4)
                .into_iter()
                .map(|(x, y)| (x / 1000.0, y / 1000.0))
                .collect();
            line(painter, rect, &points, stroke);
        }
        PaintingTool::Image => {
            let frame = [(-0.31, -0.25), (0.31, -0.25), (0.31, 0.25), (-0.31, 0.25)];
            outline(painter, rect, &frame, stroke);
            // The sun above two hills.
            let radius = rect.size().min_elem() * 0.065;
            painter.circle_filled(at(rect, &[(-0.14, -0.09)])[0], radius, stroke.color);
            let hills = [
                (-0.31, 0.19),
                (-0.1, 0.03),
                (0.0, 0.12),
                (0.14, -0.05),
                (0.31, 0.17),
            ];
            line(painter, rect, &hills, stroke);
        }
        PaintingTool::Rectangle | PaintingTool::FilledRectangle => {
            let corners = [(-0.31, -0.21), (0.31, -0.21), (0.31, 0.21), (-0.31, 0.21)];
            if tool == PaintingTool::FilledRectangle {
                painter.add(Shape::convex_polygon(
                    at(rect, &corners),
                    fill,
                    Stroke::NONE,
                ));
            }
            outline(painter, rect, &corners, stroke);
        }
    }
}

/// The icons of the bottom panel (feature 020).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Glyph {
    /// Simulate.
    Gear,
    /// Stop, and a stopped run.
    Square,
    /// A running simulation.
    Busy,
    /// A successful run.
    Check,
    /// A failed run.
    Cross,
    /// Retract.
    ChevronDown,
    /// Expand.
    ChevronUp,
}

/// Draws `glyph` inside `rect`. They are drawn rather than written, so that they do not depend
/// on the installed fonts.
pub fn glyph(painter: &Painter, rect: Rect, glyph: Glyph, color: Color32) {
    let stroke = Stroke::new(STROKE_WIDTH, color);
    let side = rect.width().min(rect.height());
    match glyph {
        Glyph::Gear => {
            painter.circle_stroke(rect.center(), 0.27 * side, Stroke::new(0.14 * side, color));
            for tooth in 0..8u8 {
                let angle = f32::from(tooth) * std::f32::consts::TAU / 8.0;
                let out = vec2(angle.cos(), angle.sin()) * side;
                let ends = [rect.center() + out * 0.3, rect.center() + out * 0.47];
                painter.line_segment(ends, Stroke::new(0.15 * side, color));
            }
        }
        Glyph::Square => {
            let square = Rect::from_center_size(rect.center(), vec2(0.62, 0.62) * side);
            painter.rect_filled(square, 1.0, color);
        }
        Glyph::Busy => {
            for x in [-0.3, 0.0, 0.3] {
                painter.circle_filled(rect.center() + vec2(x, 0.0) * side, 0.09 * side, color);
            }
        }
        Glyph::Check => line(
            painter,
            rect,
            &[(-0.35, 0.02), (-0.1, 0.27), (0.35, -0.25)],
            Stroke::new(2.0 * STROKE_WIDTH, color),
        ),
        Glyph::Cross => {
            let stroke = Stroke::new(2.0 * STROKE_WIDTH, color);
            line(painter, rect, &[(-0.27, -0.27), (0.27, 0.27)], stroke);
            line(painter, rect, &[(-0.27, 0.27), (0.27, -0.27)], stroke);
        }
        Glyph::ChevronDown => line(
            painter,
            rect,
            &[(-0.25, -0.12), (0.0, 0.13), (0.25, -0.12)],
            stroke,
        ),
        Glyph::ChevronUp => line(
            painter,
            rect,
            &[(-0.25, 0.12), (0.0, -0.13), (0.25, 0.12)],
            stroke,
        ),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use eframe::egui::pos2;

    #[test]
    fn meter_buttons_have_the_scale_of_the_source_buttons() {
        let rect = Rect::from_min_size(pos2(10.0, 20.0), vec2(40.0, 40.0));
        let scale = |kind| fit(rect, &ComponentParams::defaults(kind)).1;
        let source = scale(ComponentKind::DcVoltageSource);
        for kind in [ComponentKind::Voltmeter, ComponentKind::Ammeter] {
            assert!((scale(kind) - source).abs() < 1e-4, "{kind:?}");
        }
    }

    #[test]
    fn meter_icons_are_centered_and_draw_no_rectangle() {
        use eframe::egui::{Context, RawInput};
        let rect = Rect::from_min_size(pos2(10.0, 20.0), vec2(40.0, 40.0));
        for kind in [ComponentKind::Voltmeter, ComponentKind::Ammeter] {
            let params = ComponentParams::defaults(kind);
            let (origin, scale) = fit(rect, &params);
            let o = Orientation::default();
            let center = origin + icon_center(&params, o) * scale;
            assert!((center - rect.center()).length() < 0.01, "{kind:?}");
            let ctx = Context::default();
            let mut output = ctx.run_ui(RawInput::default(), |ui| {
                let ctx = ui.ctx();
                let painter = ctx.layer_painter(eframe::egui::LayerId::background());
                component(&painter, rect, kind, Stroke::new(1.0, Color32::RED));
            });
            output.textures_delta.clear();
            assert!(
                output
                    .shapes
                    .iter()
                    .all(|s| !matches!(s.shape, Shape::Rect(_))),
                "{kind:?}"
            );
        }
    }

    #[test]
    fn every_symbol_fits_its_button() {
        let rect = Rect::from_min_size(pos2(10.0, 20.0), vec2(40.0, 40.0));
        for kind in ComponentKind::ALL {
            let params = ComponentParams::defaults(kind);
            let (origin, scale) = fit(rect, &params);
            let o = Orientation::default();
            let half = icon_half_extent(&params, o) * scale;
            let center = origin + icon_center(&params, o) * scale;
            let bounds = Rect::from_center_size(center, 2.0 * half);
            assert!(rect.expand(0.01).contains_rect(bounds), "{kind:?}");
            assert!((center - rect.center()).length() < 0.01, "{kind:?}");
        }
    }
}
