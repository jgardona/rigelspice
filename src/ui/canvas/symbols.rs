//! Drawing of schematic symbols, wires, labels, junctions and text-block frames (FR-011).

use std::f32::consts::PI;

use eframe::egui::{
    Align2, Color32, FontId, Painter, Pos2, Rect, Shape, Stroke, StrokeKind, Vec2, vec2,
};
use rigelspice_core::geometry::{GridPoint, Orientation, Rotation};
use rigelspice_core::schematic::{
    Component, ComponentKind, NodeLabel, TextBlock, TextOrigin, Wire,
};

use super::{View, gv};

/// Colors used on the canvas.
#[derive(Clone, Copy, Debug)]
pub struct Palette {
    /// Background.
    pub background: Color32,
    /// Grid dots.
    pub grid: Color32,
    /// Symbol strokes.
    pub symbol: Color32,
    /// Wires.
    pub wire: Color32,
    /// Text.
    pub text: Color32,
    /// Selection highlight.
    pub selected: Color32,
    /// Node labels.
    pub label: Color32,
    /// Text block directives.
    pub directive: Color32,
}

impl Palette {
    /// Palette for the current light or dark visuals.
    pub fn for_dark_mode(dark: bool) -> Self {
        if dark {
            Self {
                background: Color32::from_rgb(28, 30, 34),
                grid: Color32::from_rgb(70, 74, 82),
                symbol: Color32::from_rgb(220, 210, 160),
                wire: Color32::from_rgb(110, 190, 240),
                text: Color32::from_rgb(225, 225, 225),
                selected: Color32::from_rgb(255, 120, 80),
                label: Color32::from_rgb(140, 230, 140),
                directive: Color32::from_rgb(150, 170, 255),
            }
        } else {
            Self {
                background: Color32::from_rgb(238, 238, 232),
                grid: Color32::from_rgb(180, 180, 172),
                symbol: Color32::from_rgb(120, 30, 30),
                wire: Color32::from_rgb(20, 60, 160),
                text: Color32::from_rgb(20, 20, 20),
                selected: Color32::from_rgb(230, 80, 20),
                label: Color32::from_rgb(20, 110, 20),
                directive: Color32::from_rgb(30, 50, 200),
            }
        }
    }
}

/// Applies an orientation to a fractional symbol-local vector (same rules as
/// [`Orientation::apply`] for grid points).
pub fn orient(o: Orientation, v: Vec2) -> Vec2 {
    let v = if o.mirrored { vec2(-v.x, v.y) } else { v };
    match o.rotation {
        Rotation::R0 => v,
        Rotation::R90 => vec2(-v.y, v.x),
        Rotation::R180 => vec2(-v.x, -v.y),
        Rotation::R270 => vec2(v.y, -v.x),
    }
}

/// Draws in symbol-local grid units.
struct Pen<'a> {
    painter: &'a Painter,
    view: View,
    canvas: Rect,
    origin: Vec2,
    orientation: Orientation,
    stroke: Stroke,
}

impl Pen<'_> {
    fn p(&self, local: Vec2) -> Pos2 {
        self.view
            .to_screen(self.canvas, self.origin + orient(self.orientation, local))
    }

    fn line(&self, a: (f32, f32), b: (f32, f32)) {
        self.painter.line_segment(
            [self.p(vec2(a.0, a.1)), self.p(vec2(b.0, b.1))],
            self.stroke,
        );
    }

    fn polyline(&self, points: &[(f32, f32)]) {
        let pts: Vec<Pos2> = points.iter().map(|&(x, y)| self.p(vec2(x, y))).collect();
        self.painter.add(Shape::line(pts, self.stroke));
    }

    fn circle(&self, center: (f32, f32), radius: f32) {
        self.painter.circle_stroke(
            self.p(vec2(center.0, center.1)),
            radius * self.view.zoom,
            self.stroke,
        );
    }

    fn dashed(&self, a: (f32, f32), b: (f32, f32)) {
        let dash = (self.view.zoom * 0.25).max(2.0);
        self.painter.extend(Shape::dashed_line(
            &[self.p(vec2(a.0, a.1)), self.p(vec2(b.0, b.1))],
            Stroke::new(self.stroke.width * 0.7, self.stroke.color),
            dash,
            dash,
        ));
    }
}

/// Half extent of a component symbol in grid units, used for hit testing and text placement.
pub fn symbol_half_extent(kind: ComponentKind, o: Orientation) -> Vec2 {
    let local = match kind {
        ComponentKind::Resistor | ComponentKind::Capacitor | ComponentKind::Inductor => {
            vec2(2.0, 0.9)
        }
        ComponentKind::DcVoltageSource | ComponentKind::AcVoltageSource => vec2(1.0, 2.0),
        ComponentKind::VoltageSwitch => vec2(2.0, 2.4),
        ComponentKind::CurrentSwitch => vec2(2.0, 1.0),
        ComponentKind::Ground => vec2(0.8, 1.3),
    };
    let r = orient(o, local);
    vec2(r.x.abs(), r.y.abs())
}

/// Center offset of a symbol's hit box from its origin (in grid units).
pub fn symbol_center(kind: ComponentKind, o: Orientation) -> Vec2 {
    let local = match kind {
        ComponentKind::VoltageSwitch => vec2(0.0, 1.0),
        ComponentKind::Ground => vec2(0.0, 0.7),
        _ => vec2(0.0, 0.0),
    };
    orient(o, local)
}

/// Draws a component with its designator and main value.
pub fn draw_component(
    painter: &Painter,
    view: View,
    canvas: Rect,
    c: &Component,
    palette: &Palette,
    selected: bool,
) {
    let color = if selected {
        palette.selected
    } else {
        palette.symbol
    };
    let pen = Pen {
        painter,
        view,
        canvas,
        origin: gv(c.position),
        orientation: c.orientation,
        stroke: Stroke::new((view.zoom * 0.12).clamp(1.0, 3.0), color),
    };
    draw_shape(&pen, c.kind());
    // Terminal markers.
    for t in c.terminal_points() {
        painter.circle_stroke(
            view.point_to_screen(canvas, t),
            (view.zoom * 0.15).max(1.5),
            Stroke::new(1.0, color),
        );
    }
    if c.kind() == ComponentKind::Ground {
        return;
    }
    let font = FontId::proportional((view.zoom * 0.95).clamp(8.0, 28.0));
    let half = symbol_half_extent(c.kind(), c.orientation);
    let center = gv(c.position) + symbol_center(c.kind(), c.orientation);
    let horizontal = half.x >= half.y;
    let (anchor_pos, align) = if horizontal {
        (center - vec2(0.0, half.y + 0.3), Align2::CENTER_BOTTOM)
    } else {
        (center + vec2(half.x + 0.4, 0.0), Align2::LEFT_CENTER)
    };
    let designator = c
        .designator
        .as_ref()
        .map_or_else(String::new, ToString::to_string);
    let text = format!("{designator}\n{}", c.params.main_value());
    painter.text(
        view.to_screen(canvas, anchor_pos),
        align,
        text,
        font,
        if selected {
            palette.selected
        } else {
            palette.text
        },
    );
}

fn draw_shape(pen: &Pen<'_>, kind: ComponentKind) {
    match kind {
        ComponentKind::Resistor => {
            pen.line((-2.0, 0.0), (-1.2, 0.0));
            pen.polyline(&[
                (-1.2, 0.0),
                (-1.0, -0.5),
                (-0.6, 0.5),
                (-0.2, -0.5),
                (0.2, 0.5),
                (0.6, -0.5),
                (1.0, 0.5),
                (1.2, 0.0),
            ]);
            pen.line((1.2, 0.0), (2.0, 0.0));
        }
        ComponentKind::Capacitor => {
            pen.line((-2.0, 0.0), (-0.25, 0.0));
            pen.line((-0.25, -0.8), (-0.25, 0.8));
            pen.line((0.25, -0.8), (0.25, 0.8));
            pen.line((0.25, 0.0), (2.0, 0.0));
        }
        ComponentKind::Inductor => {
            pen.line((-2.0, 0.0), (-1.5, 0.0));
            for i in 0..3 {
                let x0 = -1.5 + i as f32;
                let arc: Vec<(f32, f32)> = (0..=10)
                    .map(|k| {
                        let a = PI * k as f32 / 10.0;
                        (x0 + 0.5 - 0.5 * a.cos(), -0.5 * a.sin())
                    })
                    .collect();
                pen.polyline(&arc);
            }
            pen.line((1.5, 0.0), (2.0, 0.0));
        }
        ComponentKind::DcVoltageSource | ComponentKind::AcVoltageSource => {
            pen.line((0.0, -2.0), (0.0, -0.9));
            pen.circle((0.0, 0.0), 0.9);
            pen.line((0.0, 0.9), (0.0, 2.0));
            if kind == ComponentKind::DcVoltageSource {
                pen.line((-0.25, -0.45), (0.25, -0.45));
                pen.line((0.0, -0.7), (0.0, -0.2));
                pen.line((-0.25, 0.45), (0.25, 0.45));
            } else {
                let wave: Vec<(f32, f32)> = (0..=16)
                    .map(|k| {
                        let x = -0.55 + 1.1 * k as f32 / 16.0;
                        (x, -0.3 * (2.0 * PI * k as f32 / 16.0).sin())
                    })
                    .collect();
                pen.polyline(&wave);
                pen.line((-0.15, -0.65), (0.15, -0.65));
                pen.line((0.0, -0.8), (0.0, -0.5));
            }
        }
        ComponentKind::VoltageSwitch | ComponentKind::CurrentSwitch => {
            pen.line((-2.0, 0.0), (-0.9, 0.0));
            pen.circle((-0.9, 0.0), 0.12);
            pen.line((-0.8, -0.05), (0.9, -0.7));
            pen.circle((0.9, 0.0), 0.12);
            pen.line((0.9, 0.0), (2.0, 0.0));
            if kind == ComponentKind::VoltageSwitch {
                pen.line((-2.0, 2.0), (-0.6, 2.0));
                pen.line((0.6, 2.0), (2.0, 2.0));
                pen.polyline(&[
                    (-0.6, 1.6),
                    (0.6, 1.6),
                    (0.6, 2.4),
                    (-0.6, 2.4),
                    (-0.6, 1.6),
                ]);
                pen.dashed((0.0, 1.6), (0.0, -0.35));
            } else {
                // A small current arrow under the contact.
                pen.line((-0.5, 0.8), (0.5, 0.8));
                pen.polyline(&[(0.25, 0.6), (0.5, 0.8), (0.25, 1.0)]);
                pen.dashed((0.0, 0.8), (0.0, -0.35));
            }
        }
        ComponentKind::Ground => {
            pen.line((0.0, 0.0), (0.0, 0.6));
            pen.line((-0.7, 0.6), (0.7, 0.6));
            pen.line((-0.45, 0.9), (0.45, 0.9));
            pen.line((-0.2, 1.2), (0.2, 1.2));
        }
    }
}

/// Draws a wire.
pub fn draw_wire(
    painter: &Painter,
    view: View,
    canvas: Rect,
    w: &Wire,
    palette: &Palette,
    selected: bool,
) {
    let pts: Vec<Pos2> = w
        .points()
        .iter()
        .map(|&p| view.point_to_screen(canvas, p))
        .collect();
    let color = if selected {
        palette.selected
    } else {
        palette.wire
    };
    painter.add(Shape::line(
        pts,
        Stroke::new((view.zoom * 0.12).clamp(1.0, 3.0), color),
    ));
}

/// Draws a polyline preview (wire being drawn).
pub fn draw_preview(
    painter: &Painter,
    view: View,
    canvas: Rect,
    points: &[GridPoint],
    color: Color32,
) {
    let pts: Vec<Pos2> = points
        .iter()
        .map(|&p| view.point_to_screen(canvas, p))
        .collect();
    painter.extend(Shape::dashed_line(&pts, Stroke::new(1.5, color), 6.0, 4.0));
}

/// Draws a junction dot.
pub fn draw_junction(painter: &Painter, view: View, canvas: Rect, p: GridPoint, color: Color32) {
    painter.circle_filled(
        view.point_to_screen(canvas, p),
        (view.zoom * 0.25).max(2.5),
        color,
    );
}

/// Draws a node label.
pub fn draw_label(
    painter: &Painter,
    view: View,
    canvas: Rect,
    l: &NodeLabel,
    palette: &Palette,
    selected: bool,
) {
    let color = if selected {
        palette.selected
    } else {
        palette.label
    };
    let at = view.point_to_screen(canvas, l.anchor);
    painter.circle_filled(at, (view.zoom * 0.18).max(2.0), color);
    let font = FontId::monospace((view.zoom * 0.9).clamp(8.0, 26.0));
    let rect = painter.text(
        at + vec2(view.zoom * 0.3, -view.zoom * 0.3),
        Align2::LEFT_BOTTOM,
        l.name.as_str(),
        font,
        color,
    );
    painter.rect_stroke(
        rect.expand(2.0),
        2.0,
        Stroke::new(1.0, color),
        StrokeKind::Outside,
    );
}

/// Size of a text block in grid units (approximate, used for drawing and hit testing).
pub fn text_block_size(t: &TextBlock) -> Vec2 {
    let lines = t.text.lines().count().max(1) as f32;
    let width = t
        .text
        .lines()
        .map(|l| l.chars().count())
        .max()
        .unwrap_or(0)
        .max(10) as f32;
    vec2(width * 0.56 + 1.0, lines * 1.15 + 0.6)
}

/// Font used for text blocks at a zoom.
pub fn text_block_font(view: &View) -> FontId {
    FontId::monospace((view.zoom * 0.95).clamp(6.0, 30.0))
}

/// Draws a text block.
pub fn draw_text_block(
    painter: &Painter,
    view: View,
    canvas: Rect,
    t: &TextBlock,
    palette: &Palette,
    selected: bool,
) {
    let size = text_block_size(t);
    let rect = super::grid_rect(&view, canvas, gv(t.position), gv(t.position) + size);
    let color = if selected {
        palette.selected
    } else {
        palette.directive
    };
    painter.rect_stroke(
        rect,
        3.0,
        Stroke::new(1.0, color.gamma_multiply(0.6)),
        StrokeKind::Inside,
    );
    if t.origin == TextOrigin::Imported {
        painter.text(
            rect.right_top() + vec2(0.0, -2.0),
            Align2::RIGHT_BOTTOM,
            "imported",
            FontId::proportional((view.zoom * 0.7).clamp(7.0, 18.0)),
            color.gamma_multiply(0.8),
        );
    }
    let font = text_block_font(&view);
    let line_height = view.zoom * 1.15;
    for (i, line) in t.text.lines().enumerate() {
        painter.text(
            rect.min + vec2(view.zoom * 0.4, view.zoom * 0.3 + i as f32 * line_height),
            Align2::LEFT_TOP,
            line,
            font.clone(),
            color,
        );
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn orient_matches_core_orientation() {
        for rotation in [Rotation::R0, Rotation::R90, Rotation::R180, Rotation::R270] {
            for mirrored in [false, true] {
                let o = Orientation { rotation, mirrored };
                let p = GridPoint::new(2, -1);
                let core = o.apply(p);
                let ui = orient(o, vec2(2.0, -1.0));
                assert_eq!((ui.x as i32, ui.y as i32), (core.x, core.y));
            }
        }
    }

    #[test]
    fn extents_are_positive() {
        for kind in ComponentKind::ALL {
            let e = symbol_half_extent(kind, Orientation::default());
            assert!(e.x > 0.0 && e.y > 0.0);
        }
    }
}
