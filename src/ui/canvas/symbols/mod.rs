//! Drawing of schematic symbols, wires, labels, junctions and text-block frames (FR-011).

pub mod boxed;
mod controlled;
pub mod custom;
mod magnetic;
mod meter;
mod passive;
mod semiconductor;
mod source;

pub use meter::value_area;
pub(crate) use meter::{body_extent as meter_body_extent, extent as meter_extent};

use std::collections::HashSet;

use eframe::egui::{
    Align2, Color32, FontFamily, FontId, Painter, Pos2, Rect, Shape, Stroke, StrokeKind, Vec2, vec2,
};
use rigelspice_core::geometry::{GridPoint, Orientation, Rotation};
use rigelspice_core::schematic::component::OpAmpModel;
use rigelspice_core::schematic::label_layout::Area;
use rigelspice_core::schematic::{
    Component, ComponentParams, NodeLabel, TextBlock, TextOrigin, Wire,
};
use rigelspice_core::symbol::Align;

use super::{View, gv, labels, text};

// The size of each kind of text in grid units. Text follows the zoom without a smallest or a
// largest size, so that it keeps its proportion to the drawing and never covers more of it than
// at any other zoom.
/// Designators and values of components.
pub(crate) const COMPONENT_TEXT: f32 = 0.95;
/// Names of node labels.
pub(crate) const LABEL_TEXT: f32 = 0.9;
/// Lines of text blocks.
const BLOCK_TEXT: f32 = 0.95;
/// The mark on imported text blocks.
const MARK_TEXT: f32 = 0.7;
/// The width of a character of a text block, which is in a fixed-width font.
const BLOCK_CHARACTER: f32 = 0.58;
/// How many characters wide egui draws a tab.
const TAB_COLUMNS: usize = 4;
/// The height of a line of a text block.
const BLOCK_LINE: f32 = 1.15;
/// The smallest font of the text block editor, in points, so that what is typed stays readable.
const EDITOR_SMALLEST: f32 = 6.0;

/// The radius of the circle of a source or a meter, in grid units. Both share it, so that they
/// stay in proportion.
const CIRCLE_RADIUS: f32 = 0.9;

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

/// Draws in symbol-local grid units, at any screen position and scale, so that the canvas and
/// the component panel share one drawing of each symbol.
pub struct Pen<'a> {
    painter: &'a Painter,
    origin: Pos2,
    scale: f32,
    orientation: Orientation,
    stroke: Stroke,
}

impl<'a> Pen<'a> {
    /// Creates a pen whose symbol origin is at the screen position `origin`, with `scale` points
    /// per grid unit.
    pub fn new(
        painter: &'a Painter,
        origin: Pos2,
        scale: f32,
        orientation: Orientation,
        stroke: Stroke,
    ) -> Self {
        Self {
            painter,
            origin,
            scale,
            orientation,
            stroke,
        }
    }

    fn p(&self, local: Vec2) -> Pos2 {
        self.origin + orient(self.orientation, local) * self.scale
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
            radius * self.scale,
            self.stroke,
        );
    }

    /// A filled convex polygon.
    fn fill(&self, points: &[(f32, f32)]) {
        self.painter.add(Shape::convex_polygon(
            points.iter().map(|&(x, y)| self.p(vec2(x, y))).collect(),
            self.stroke.color,
            Stroke::NONE,
        ));
    }

    /// Upright text inside the box side that faces `side` (-1 left, 1 right) before
    /// orientation.
    fn pin_name(&self, at: (f32, f32), side: f32, size: f32, name: &str) {
        text::draw(
            self.painter,
            self.p(vec2(at.0, at.1)),
            boxed::alignment(orient(self.orientation, vec2(side, 0.0))),
            name,
            FontFamily::Proportional,
            size * self.scale,
            self.stroke.color,
        );
    }

    /// A line from `from` to `tip` with a filled arrowhead at `tip`.
    fn arrow(&self, from: (f32, f32), tip: (f32, f32)) {
        self.line(from, tip);
        let tip = vec2(tip.0, tip.1);
        let along = (tip - vec2(from.0, from.1)).normalized();
        let across = vec2(-along.y, along.x) * 0.22;
        let base = tip - along * 0.45;
        self.painter.add(Shape::convex_polygon(
            [tip, base + across, base - across]
                .into_iter()
                .map(|p| self.p(p))
                .collect(),
            self.stroke.color,
            Stroke::NONE,
        ));
    }

    /// A fainter line, for outlines that frame a symbol.
    fn thin_polyline(&self, points: &[(f32, f32)]) {
        let pts: Vec<Pos2> = points.iter().map(|&(x, y)| self.p(vec2(x, y))).collect();
        let stroke = Stroke::new(
            self.stroke.width * 0.6,
            self.stroke.color.gamma_multiply(0.55),
        );
        self.painter.add(Shape::line(pts, stroke));
    }

    /// Upright text centered at `at`, whatever the orientation; `size` is in grid units.
    fn text(&self, at: (f32, f32), size: f32, text: &str) {
        text::draw(
            self.painter,
            self.p(vec2(at.0, at.1)),
            Align2::CENTER_CENTER,
            text,
            FontFamily::Proportional,
            size * self.scale,
            self.stroke.color,
        );
    }

    /// Upright text on the side of `at` that `align` names before orientation; `size` is in
    /// grid units.
    fn aligned_text(&self, at: (f32, f32), align: Align, size: f32, text: &str) {
        // The direction in which the text extends from its anchor.
        let extends = match align {
            Align::Center => Vec2::ZERO,
            Align::Left => vec2(1.0, 0.0),
            Align::Right => vec2(-1.0, 0.0),
            Align::Top => vec2(0.0, 1.0),
            Align::Bottom => vec2(0.0, -1.0),
        };
        let anchor = if extends == Vec2::ZERO {
            Align2::CENTER_CENTER
        } else {
            boxed::alignment(-orient(self.orientation, extends))
        };
        text::draw(
            self.painter,
            self.p(vec2(at.0, at.1)),
            anchor,
            text,
            FontFamily::Proportional,
            size * self.scale,
            self.stroke.color,
        );
    }

    fn dashed(&self, a: (f32, f32), b: (f32, f32)) {
        let dash = (self.scale * 0.25).max(2.0);
        self.painter.extend(Shape::dashed_line(
            &[self.p(vec2(a.0, a.1)), self.p(vec2(b.0, b.1))],
            Stroke::new(self.stroke.width * 0.7, self.stroke.color),
            dash,
            dash,
        ));
    }
}

/// Half extent and center (from the symbol origin) of a symbol's box before orientation.
fn bounds(params: &ComponentParams) -> (Vec2, Vec2) {
    let centered = |x: f32, y: f32| (vec2(x, y), Vec2::ZERO);
    match params {
        ComponentParams::Resistor(_)
        | ComponentParams::Capacitor(_)
        | ComponentParams::PolarizedCapacitor(_)
        | ComponentParams::Inductor(_) => centered(2.0, 0.9),
        ComponentParams::DcVoltageSource(_)
        | ComponentParams::AcVoltageSource(_)
        | ComponentParams::DcCurrentSource(_) => centered(1.0, 2.0),
        // A waveform mark sits to the right of the circle.
        ComponentParams::PulseVoltageSource(_)
        | ComponentParams::AcCurrentSource(_)
        | ComponentParams::PulseCurrentSource(_) => (vec2(1.65, 2.0), vec2(0.65, 0.0)),
        ComponentParams::PwlVoltageSource(_) | ComponentParams::PwlCurrentSource(_) => {
            (vec2(2.1, 2.0), vec2(1.1, 0.0))
        }
        ComponentParams::BehavioralVoltageSource(_)
        | ComponentParams::BehavioralCurrentSource(_) => (vec2(1.55, 2.0), vec2(0.55, 0.0)),
        ComponentParams::Vcvs(_)
        | ComponentParams::Vccs(_)
        | ComponentParams::Cccs(_)
        | ComponentParams::Ccvs(_) => centered(2.0, 2.0),
        ComponentParams::OpAmp(OpAmpModel::Ideal(_)) => centered(2.0, 1.7),
        // The supply terminals reach above and below the triangle.
        ComponentParams::OpAmp(OpAmpModel::Library(_)) => centered(2.0, 2.0),
        ComponentParams::VoltageSwitch(..) => (vec2(2.0, 2.4), vec2(0.0, 1.0)),
        ComponentParams::CurrentSwitch(..) => centered(2.0, 1.0),
        ComponentParams::SpiceLibrary(_)
        | ComponentParams::SpiceNetlist(_)
        | ComponentParams::SpiceGeneric(_)
        | ComponentParams::XspiceGeneric(_) => boxed::bounds(params),
        ComponentParams::Ground
        | ComponentParams::ChassisGround
        | ComponentParams::DigitalGround => (vec2(0.8, 1.3), vec2(0.0, 0.7)),
        // The body; the value box, which stays horizontal, is added by `meter::extent`.
        ComponentParams::Voltmeter | ComponentParams::Ammeter => {
            centered(2.0, meter::BODY_HALF_HEIGHT)
        }
        ComponentParams::Diode(_)
        | ComponentParams::ZenerDiode(_)
        | ComponentParams::SchottkyDiode(_) => centered(2.0, 0.9),
        ComponentParams::Led(_) => (vec2(2.0, 1.15), vec2(0.0, -0.35)),
        ComponentParams::Npn(_) | ComponentParams::Pnp(_) => (vec2(1.0, 2.0), vec2(-1.0, 0.0)),
        ComponentParams::Njfet(_) | ComponentParams::Pjfet(_) => (vec2(1.0, 2.0), vec2(-1.0, 0.0)),
        ComponentParams::Transformer(_) | ComponentParams::MutualInductors(_) => centered(2.0, 2.0),
        ComponentParams::SymmetricTransformer(_) | ComponentParams::MutualInductors3(_) => {
            centered(2.0, 4.2)
        }
        ComponentParams::TransmissionLine(_) => centered(2.0, 0.9),
        ComponentParams::TransmissionLine4(_) => centered(2.0, 1.7),
        ComponentParams::Nmos(p) | ComponentParams::Pmos(p) => {
            if p.bulk_exposed {
                centered(2.0, 2.0)
            } else {
                (vec2(1.0, 2.0), vec2(-1.0, 0.0))
            }
        }
    }
}

/// Half extent of a component symbol in grid units, used for hit testing and text placement.
pub fn symbol_half_extent(params: &ComponentParams, o: Orientation) -> Vec2 {
    if params.kind().is_meter() {
        return meter::extent(o).size() / 2.0;
    }
    let r = orient(o, bounds(params).0);
    vec2(r.x.abs(), r.y.abs())
}

/// Center offset of a symbol's hit box from its origin (in grid units).
pub fn symbol_center(params: &ComponentParams, o: Orientation) -> Vec2 {
    if params.kind().is_meter() {
        return meter::extent(o).center().to_vec2();
    }
    orient(o, bounds(params).1)
}

/// Half extent of what the component panel centers in a button: the symbol without the area where
/// a meter writes its value. It equals [`symbol_half_extent`] for every other part.
pub fn icon_half_extent(params: &ComponentParams, o: Orientation) -> Vec2 {
    if params.kind().is_meter() {
        return meter::body_extent(o).size() / 2.0;
    }
    symbol_half_extent(params, o)
}

/// Center offset of the part of a symbol that the component panel centers in a button. It equals
/// [`symbol_center`] for every part but the meters.
pub fn icon_center(params: &ComponentParams, o: Orientation) -> Vec2 {
    if params.kind().is_meter() {
        return meter::body_extent(o).center().to_vec2();
    }
    symbol_center(params, o)
}

/// Half extent and center, from the symbol origin, of what a symbol draws, which labels keep
/// clear of. Ground, and a two-terminal part with a flat body, draw less than their hit boxes hold.
pub(crate) fn drawn_extent(params: &ComponentParams, o: Orientation) -> (Vec2, Vec2) {
    if params.kind().is_ground() {
        // Down to y = 1.3, where the digital ground's triangle ends.
        let half = orient(o, vec2(0.7, 0.65));
        return (vec2(half.x.abs(), half.y.abs()), orient(o, vec2(0.0, 0.65)));
    }
    let flat = match params {
        ComponentParams::Resistor(_) | ComponentParams::Inductor(_) => Some(0.55),
        ComponentParams::Capacitor(_)
        | ComponentParams::PolarizedCapacitor(_)
        | ComponentParams::Diode(_)
        | ComponentParams::ZenerDiode(_)
        | ComponentParams::SchottkyDiode(_) => Some(0.8),
        _ => None,
    };
    match flat {
        Some(half_height) => {
            let half = orient(o, vec2(2.0, half_height));
            (vec2(half.x.abs(), half.y.abs()), Vec2::ZERO)
        }
        None => (symbol_half_extent(params, o), symbol_center(params, o)),
    }
}

/// Whether the designator and value go above a symbol, which suits leads along the x axis;
/// otherwise they go to its right. A box that is only slightly wider than tall, as a waveform
/// mark makes a source, still counts as upright.
pub(crate) fn text_above(params: &ComponentParams, o: Orientation) -> bool {
    let half = symbol_half_extent(params, o);
    half.x > half.y + 0.25
}

/// Draws the symbol of a placed component; its label is drawn by [`draw_component_label`]. Pins in `connected` get no marker.
pub fn draw_component(
    painter: &Painter,
    view: View,
    canvas: Rect,
    c: &Component,
    palette: &Palette,
    selected: bool,
    connected: &HashSet<GridPoint>,
) {
    let color = if selected {
        palette.selected
    } else {
        palette.symbol
    };
    let pen = Pen::new(
        painter,
        view.to_screen(canvas, gv(c.position)),
        view.zoom,
        c.orientation,
        Stroke::new((view.zoom * 0.12).clamp(1.0, 3.0), color),
    );
    draw_shape(&pen, &c.params);
    // Terminal markers, only on pins that nothing is attached to.
    for t in c
        .terminal_points()
        .into_iter()
        .filter(|t| !connected.contains(t))
    {
        painter.circle_stroke(
            view.point_to_screen(canvas, t),
            (view.zoom * 0.15).max(1.5),
            Stroke::new(1.0, color),
        );
    }
}

/// Writes the label of a component in the area it was given.
pub fn draw_component_label(
    painter: &Painter,
    view: View,
    canvas: Rect,
    c: &Component,
    area: Area,
    color: Color32,
) {
    let Some(text) = labels::component_text(c) else {
        return;
    };
    text::draw(
        painter,
        // The area holds what is inked; the line box starts a little higher.
        view.to_screen(canvas, vec2(area.min.0, area.min.1 - labels::LINE_INSET)),
        Align2::LEFT_TOP,
        &text,
        FontFamily::Proportional,
        view.zoom * COMPONENT_TEXT,
        color,
    );
}

/// Draws the symbol of a component, without designator, value or terminal markers.
pub fn draw_shape(pen: &Pen<'_>, params: &ComponentParams) {
    match params {
        ComponentParams::Resistor(_) => passive::resistor(pen),
        ComponentParams::Capacitor(_) => passive::capacitor(pen),
        ComponentParams::PolarizedCapacitor(_) => passive::polarized_capacitor(pen),
        ComponentParams::Inductor(_) => passive::inductor(pen),
        ComponentParams::DcVoltageSource(_) => source::dc_voltage(pen),
        ComponentParams::AcVoltageSource(_) => source::ac_voltage(pen),
        ComponentParams::VoltageSwitch(..) => passive::voltage_switch(pen),
        ComponentParams::CurrentSwitch(..) => passive::current_switch(pen),
        ComponentParams::Ground => passive::ground(pen),
        ComponentParams::ChassisGround => passive::chassis_ground(pen),
        ComponentParams::DigitalGround => passive::digital_ground(pen),
        ComponentParams::Diode(_) => semiconductor::diode(pen),
        ComponentParams::ZenerDiode(_) => semiconductor::zener(pen),
        ComponentParams::SchottkyDiode(_) => semiconductor::schottky(pen),
        ComponentParams::Led(_) => semiconductor::led(pen),
        ComponentParams::Npn(_) => semiconductor::bjt(pen, true),
        ComponentParams::Pnp(_) => semiconductor::bjt(pen, false),
        ComponentParams::Njfet(_) => magnetic::jfet(pen, true),
        ComponentParams::Pjfet(_) => magnetic::jfet(pen, false),
        ComponentParams::Transformer(_) => magnetic::transformer(pen),
        ComponentParams::SymmetricTransformer(_) => magnetic::symmetric_transformer(pen),
        ComponentParams::MutualInductors(_) => magnetic::mutual(pen),
        ComponentParams::MutualInductors3(_) => magnetic::mutual3(pen),
        ComponentParams::TransmissionLine(_) => magnetic::line(pen),
        ComponentParams::TransmissionLine4(_) => magnetic::line4(pen),
        ComponentParams::Nmos(p) => semiconductor::mosfet(pen, true, p.bulk_exposed),
        ComponentParams::Pmos(p) => semiconductor::mosfet(pen, false, p.bulk_exposed),
        ComponentParams::PulseVoltageSource(_) => source::pulse_voltage(pen),
        ComponentParams::PwlVoltageSource(_) => source::pwl_voltage(pen),
        ComponentParams::DcCurrentSource(_) => source::dc_current(pen),
        ComponentParams::AcCurrentSource(_) => source::ac_current(pen),
        ComponentParams::PulseCurrentSource(_) => source::pulse_current(pen),
        ComponentParams::PwlCurrentSource(_) => source::pwl_current(pen),
        ComponentParams::Vcvs(_) => controlled::vcvs(pen),
        ComponentParams::Vccs(_) => controlled::vccs(pen),
        ComponentParams::Cccs(_) => controlled::cccs(pen),
        ComponentParams::Ccvs(_) => controlled::ccvs(pen),
        ComponentParams::OpAmp(model) => {
            controlled::op_amp(pen);
            if matches!(model, OpAmpModel::Library(_)) {
                controlled::op_amp_supplies(pen);
            }
        }
        ComponentParams::BehavioralVoltageSource(_) => source::behavioral_voltage(pen),
        ComponentParams::BehavioralCurrentSource(_) => source::behavioral_current(pen),
        ComponentParams::SpiceLibrary(_)
        | ComponentParams::SpiceNetlist(_)
        | ComponentParams::SpiceGeneric(_)
        | ComponentParams::XspiceGeneric(_) => boxed::draw(pen, params),
        ComponentParams::Voltmeter => meter::draw(pen, "V"),
        ComponentParams::Ammeter => meter::draw(pen, "A"),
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

/// Draws a node label: the dot at its anchor and its name in the area it was given.
#[allow(clippy::too_many_arguments)] // reason: the same drawing context as the other items.
pub fn draw_label(
    painter: &Painter,
    view: View,
    canvas: Rect,
    l: &NodeLabel,
    area: Area,
    palette: &Palette,
    selected: bool,
    glow: Option<Color32>,
) {
    let color = match glow {
        Some(glow) => glow,
        None if selected => palette.selected,
        None => palette.label,
    };
    let at = view.point_to_screen(canvas, l.anchor);
    painter.circle_filled(at, (view.zoom * 0.18).max(2.0), color);
    // A name far from its dot is tied to it by a line.
    let dot = Area {
        min: (l.anchor.x as f32, l.anchor.y as f32),
        max: (l.anchor.x as f32, l.anchor.y as f32),
    };
    if area.distance(&dot) > 1.0 {
        let near = vec2(
            (l.anchor.x as f32).clamp(area.min.0, area.max.0),
            (l.anchor.y as f32).clamp(area.min.1, area.max.1),
        );
        painter.line_segment(
            [at, view.to_screen(canvas, near)],
            Stroke::new(1.0, color.gamma_multiply(0.6)),
        );
    }
    // Reserved now so that the fill lies under the text it is measured from.
    let fill = painter.add(Shape::Noop);
    let rect = text::draw(
        painter,
        view.to_screen(
            canvas,
            vec2(area.min.0, area.min.1) + Vec2::splat(labels::NODE_PAD),
        ),
        Align2::LEFT_TOP,
        l.name.as_str(),
        FontFamily::Monospace,
        view.zoom * LABEL_TEXT,
        color,
    );
    let frame = rect.expand((view.zoom * 0.2).min(2.0));
    if glow.is_some() {
        painter.set(fill, Shape::rect_filled(frame, 2.0, label_fill(color)));
    }
    painter.rect_stroke(frame, 2.0, Stroke::new(1.0, color), StrokeKind::Outside);
}

/// The translucent fill of a node label on a net that glows: its glow color, mostly see-through,
/// so that the text stays readable.
fn label_fill(glow: Color32) -> Color32 {
    glow.gamma_multiply(0.25)
}

/// Size of a text block in grid units (approximate, used for drawing and hit testing).
pub fn text_block_size(t: &TextBlock) -> Vec2 {
    let lines = t.text.lines().count().max(1) as f32;
    let columns = |c| if c == '\t' { TAB_COLUMNS } else { 1 };
    let width = t
        .text
        .lines()
        .map(|l| l.chars().map(columns).sum::<usize>())
        .max()
        .unwrap_or(0)
        .max(10) as f32;
    vec2(width * BLOCK_CHARACTER + 1.0, lines * BLOCK_LINE + 0.6)
}

/// Font of the text block editor at a zoom: that of the block, but never too small to type in.
pub fn text_block_editor_font(view: &View) -> FontId {
    FontId::monospace((view.zoom * BLOCK_TEXT).max(EDITOR_SMALLEST))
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
        text::draw(
            painter,
            rect.right_top() + vec2(0.0, -view.zoom * 0.15),
            Align2::RIGHT_BOTTOM,
            "imported",
            FontFamily::Proportional,
            view.zoom * MARK_TEXT,
            color.gamma_multiply(0.8),
        );
    }
    let line_height = view.zoom * BLOCK_LINE;
    for (i, line) in t.text.lines().enumerate() {
        text::draw(
            painter,
            rect.min + vec2(view.zoom * 0.4, view.zoom * 0.3 + i as f32 * line_height),
            Align2::LEFT_TOP,
            line,
            FontFamily::Monospace,
            view.zoom * BLOCK_TEXT,
            color,
        );
    }
}

#[cfg(test)]
mod tests {
    #[test]
    fn the_fill_of_a_glowing_label_is_its_color_made_translucent() {
        let glow = super::Color32::from_rgb(200, 80, 40);
        let fill = super::label_fill(glow);
        assert!(fill.a() < glow.a(), "see-through");
        assert!(fill.a() > 0, "but visible");
        assert_ne!(fill, glow);
    }

    use super::*;
    use rigelspice_core::schematic::ComponentKind;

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
    fn text_goes_beside_upright_symbols() {
        use ComponentKind::*;
        let above = |kind, rotation| {
            text_above(
                &ComponentParams::defaults(kind),
                Orientation {
                    rotation,
                    mirrored: false,
                },
            )
        };
        assert!(above(Resistor, Rotation::R0));
        assert!(!above(Resistor, Rotation::R90));
        assert!(above(Diode, Rotation::R180));
        for kind in [PulseVoltageSource, PwlVoltageSource, PwlCurrentSource, Nmos] {
            assert!(!above(kind, Rotation::R0), "{kind:?}");
        }
    }

    #[test]
    fn extents_are_positive() {
        for kind in ComponentKind::ALL {
            let params = ComponentParams::defaults(kind);
            let e = symbol_half_extent(&params, Orientation::default());
            assert!(e.x > 0.0 && e.y > 0.0);
        }
    }
}
