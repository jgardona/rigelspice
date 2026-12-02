//! The Probe tool on the canvas: what a click points at, the markers that stay on the drawing
//! and the switch between the Single and the Differential mode (spec 015).
//!
//! The canvas knows nothing of results. It reports what was clicked and draws the markers that
//! the application hands it.

use std::time::{Duration, Instant};

use eframe::egui::{
    self, Align2, Color32, CornerRadius, Painter, Pos2, Rect, Shape, Stroke, TextStyle, Ui, vec2,
};
use rigelspice_core::geometry::GridPoint;
use rigelspice_core::schematic::ComponentId;

use super::{View, gv};
use crate::ui::modal;

/// What a click of the Probe tool makes.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum ProbeMode {
    /// A click probes one net or one element.
    #[default]
    Single,
    /// Two clicks on two nets probe the voltage between them.
    Differential,
}

/// What a click of the Probe tool points at.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ProbeTarget {
    /// A net, by a point that belongs to it: a pin, a junction, a label or a corner of a wire.
    Net(GridPoint),
    /// The body of an element.
    Element {
        /// The element.
        component: ComponentId,
        /// Where it was clicked.
        at: GridPoint,
    },
    /// A marker, by the index of its probe.
    Marker(usize),
    /// Nothing that can be probed.
    Nothing,
}

/// A click of the Probe tool.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct ProbeClick {
    /// What was clicked.
    pub target: ProbeTarget,
    /// Whether this click belongs to a differential probe: the tool is in its Differential mode,
    /// or `Shift` was held.
    pub differential: bool,
}

/// How far from a marker, in grid units, a click still takes it.
const MARKER_REACH: f32 = 0.7;
/// Radius of a marker disc, in points, at the reference zoom.
const DISC: f32 = 5.0;
/// The zoom, in points per grid unit, at which markers have their base size: the default one.
const REFERENCE_ZOOM: f32 = 12.0;

/// Where a marker sits.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum MarkerShape {
    /// A disc on a net.
    Disc(GridPoint),
    /// An arrow on an element, from its first terminal to its second: the reference direction of
    /// the current.
    Arrow {
        /// The first terminal.
        from: GridPoint,
        /// The second terminal.
        to: GridPoint,
    },
    /// A differential probe: `+` on the first net, `−` on the second, joined by a line.
    Pair {
        /// The plus side.
        plus: GridPoint,
        /// The minus side.
        minus: GridPoint,
    },
    /// The first click of a differential probe, waiting for the second.
    Pending(GridPoint),
}

/// The text beside a marker (spec 016).
#[derive(Clone, Debug, PartialEq)]
pub enum LabelStyle {
    /// The name of the signal, in regular type.
    Named(String),
    /// Only the value of an operating point, with its unit, in bold type.
    ValueOnly(String),
}

impl LabelStyle {
    /// The text that is drawn.
    pub fn text(&self) -> &str {
        match self {
            Self::Named(s) | Self::ValueOnly(s) => s,
        }
    }
}

/// A probe as the canvas draws it.
#[derive(Clone, Debug, PartialEq)]
pub struct ProbeMarker {
    /// The probe, by index; `None` for the pending first click.
    pub probe: Option<usize>,
    /// Where and how it is drawn.
    pub shape: MarkerShape,
    /// The color of its trace, or a neutral one when the trace is not displayed.
    pub color: Color32,
    /// What its tag says.
    pub label: LabelStyle,
    /// Whether its trace is selected, so that its net or element stands out.
    pub highlighted: bool,
    /// The wire segments of its net, drawn thick while it is highlighted.
    pub net: Vec<(GridPoint, GridPoint)>,
}

impl ProbeMarker {
    /// The points a click can take this marker by.
    fn handles(&self) -> Vec<egui::Vec2> {
        match self.shape {
            MarkerShape::Disc(p) | MarkerShape::Pending(p) => vec![gv(p)],
            MarkerShape::Arrow { from, to } => vec![(gv(from) + gv(to)) / 2.0],
            MarkerShape::Pair { plus, minus } => vec![gv(plus), gv(minus)],
        }
    }
}

/// The probe whose marker lies within reach of the grid position `g`, if any. The line that joins
/// the two markers of a difference counts as part of its marker.
pub(super) fn marker_at(markers: &[ProbeMarker], g: egui::Vec2) -> Option<usize> {
    markers
        .iter()
        .filter_map(|m| m.probe.map(|index| (m, index)))
        .find(|(m, _)| {
            m.handles()
                .iter()
                .any(|h| (*h - g).length() <= MARKER_REACH)
                || matches!(m.shape, MarkerShape::Pair { plus, minus }
                    if near_segment(g, gv(plus), gv(minus)))
        })
        .map(|(_, index)| index)
}

/// Whether `g` is within the reach of a marker of the segment from `a` to `b`.
fn near_segment(g: egui::Vec2, a: egui::Vec2, b: egui::Vec2) -> bool {
    let ab = b - a;
    let t = if ab.length_sq() > 0.0 {
        ((g - a).dot(ab) / ab.length_sq()).clamp(0.0, 1.0)
    } else {
        0.0
    };
    (a + ab * t - g).length() <= MARKER_REACH / 2.0
}

fn screen(view: &View, rect: Rect, p: GridPoint) -> Pos2 {
    view.point_to_screen(rect, p)
}

/// Draws the markers over the drawing. `outline` is a color that stands out from the markers on
/// the canvas background, so that they read in both themes.
pub(super) fn draw(
    painter: &Painter,
    view: &View,
    rect: Rect,
    markers: &[ProbeMarker],
    outline: Color32,
    text: Color32,
    font: egui::FontId,
) {
    // Markers grow and shrink with the drawing, so that they keep their place among its parts and
    // their text stays as large, compared to the circuit's own, as at the default zoom.
    let k = (view.zoom / REFERENCE_ZOOM).clamp(0.6, 4.0);
    let font = egui::FontId::new(font.size * k, font.family);
    let disc_radius = DISC * k;
    for m in markers.iter().filter(|m| m.highlighted) {
        for &(a, b) in &m.net {
            let line = [screen(view, rect, a), screen(view, rect, b)];
            painter.line_segment(line, Stroke::new(5.0 * k, m.color.gamma_multiply(0.45)));
        }
    }
    let ring = |p: Pos2, m: &ProbeMarker| {
        if m.highlighted {
            painter.circle_stroke(p, disc_radius + 4.0 * k, Stroke::new(2.0 * k, m.color));
        }
    };
    let disc = |p: Pos2, color: Color32| {
        painter.circle_filled(p, disc_radius, color);
        painter.circle_stroke(p, disc_radius, Stroke::new(1.5 * k, outline));
    };
    // A label on a pill of the canvas color, so that it reads over the circuit's own text.
    // Every tag is bold, so that it stands out from the circuit's own text.
    let tag = |anchor: Pos2, align: Align2, label: &LabelStyle| {
        let font = egui::FontId::new(font.size, crate::ui::theme::bold_family());
        let galley = painter.layout_no_wrap(label.text().to_owned(), font, text);
        let area = align.anchor_size(anchor, galley.size());
        painter.rect_filled(
            area.expand(2.0 * k),
            CornerRadius::same((3.0 * k) as u8),
            outline.gamma_multiply(0.85),
        );
        painter.galley(area.min, galley, text);
    };
    let beside = |p: Pos2| p + vec2(disc_radius + 3.0 * k, -disc_radius - 2.0 * k);
    for m in markers {
        match m.shape {
            MarkerShape::Disc(at) => {
                let p = screen(view, rect, at);
                ring(p, m);
                disc(p, m.color);
                tag(beside(p), Align2::LEFT_BOTTOM, &m.label);
            }
            MarkerShape::Pending(at) => {
                let p = screen(view, rect, at);
                painter.circle_stroke(p, disc_radius + k, Stroke::new(2.0 * k, m.color));
                painter.text(p, Align2::CENTER_CENTER, "+", font.clone(), m.color);
                tag(beside(p), Align2::LEFT_BOTTOM, &m.label);
            }
            MarkerShape::Pair { plus, minus } => {
                let (a, b) = (screen(view, rect, plus), screen(view, rect, minus));
                painter.line_segment([a, b], Stroke::new(k.max(1.0), m.color));
                ring(a, m);
                ring(b, m);
                for (p, sign) in [(a, "+"), (b, "\u{2212}")] {
                    disc(p, m.color);
                    painter.text(p, Align2::CENTER_CENTER, sign, font.clone(), outline);
                }
                // Above the plus side, away from the line and from the parts along the wires.
                let above = a + vec2(0.0, -disc_radius - 4.0 * k);
                tag(above, Align2::CENTER_BOTTOM, &m.label);
            }
            MarkerShape::Arrow { from, to } => {
                let (a, b) = (screen(view, rect, from), screen(view, rect, to));
                let mid = (a + b.to_vec2()) / 2.0;
                let dir = (b - a).normalized();
                let side = vec2(-dir.y, dir.x);
                let head = [
                    mid + dir * 7.0 * k,
                    mid - dir * 5.0 * k + side * 5.0 * k,
                    mid - dir * 5.0 * k - side * 5.0 * k,
                ];
                ring(mid, m);
                painter.add(Shape::convex_polygon(
                    head.to_vec(),
                    m.color,
                    Stroke::new(1.5 * k, outline),
                ));
                tag(beside(mid), Align2::LEFT_BOTTOM, &m.label);
            }
        }
    }
}

/// The switch between the two modes, over the bottom right of the canvas. It returns whether the
/// mode changed.
pub(super) fn mode_switch(ui: &mut Ui, mode: &mut ProbeMode, rect: Rect) -> bool {
    let before = *mode;
    egui::Area::new(egui::Id::unique("probe_mode_switch"))
        .order(egui::Order::Foreground)
        // The bottom right: the top holds the hint and the notes, and a circuit seldom reaches
        // this corner.
        .pivot(Align2::RIGHT_BOTTOM)
        .fixed_pos(rect.right_bottom() + vec2(-8.0, -8.0))
        .show(ui.ctx(), |ui| {
            modal::frame(&ui.ctx().global_style()).show(ui, |ui| {
                ui.horizontal(|ui| {
                    ui.selectable_value(mode, ProbeMode::Single, "Single");
                    ui.selectable_value(mode, ProbeMode::Differential, "Differential");
                });
            });
        });
    *mode != before
}

/// The text of the status line while the Probe tool is in use.
pub fn hint(mode: ProbeMode, pending: bool) -> &'static str {
    match (mode, pending) {
        (_, true) => "Probe, difference \u{2014} click the second net, Esc to cancel",
        (ProbeMode::Single, false) => {
            "Probe \u{2014} click a net or pin for a voltage, an element for a current; \
             Shift+click for a difference, right-click a marker to remove it, Esc to stop"
        }
        (ProbeMode::Differential, false) => {
            "Probe, difference \u{2014} click the first net, then the second; right-click a \
             marker to remove it, Esc to stop"
        }
    }
}

/// How long a note about a refused click stays on the canvas.
pub const NOTE_TIME: Duration = Duration::from_secs(10);

/// The reason why a click of the Probe tool added nothing, shown on the canvas as long as it is
/// useful. The status bar shows the same text on one line, which is too short for the longest.
#[derive(Clone, Debug)]
pub struct ProbeNote {
    /// What to tell.
    pub text: String,
    /// When it was told.
    pub since: Instant,
}

impl ProbeNote {
    /// A note told now.
    pub fn new(text: String) -> Self {
        Self {
            text,
            since: Instant::now(),
        }
    }
}

/// Draws a note over the top of the canvas, below the hint, with the text wrapped to the width
/// of the canvas.
pub(super) fn draw_note(ui: &Ui, painter: &Painter, rect: Rect, text: &str, color: Color32) {
    let width = (rect.width() - 24.0).max(40.0);
    let galley = painter.layout(
        text.to_owned(),
        TextStyle::Body.resolve(ui.style()),
        color,
        width,
    );
    let top_left = rect.left_top() + vec2(8.0, 30.0);
    let frame = Rect::from_min_size(top_left, galley.size()).expand(6.0);
    painter.rect_filled(frame, CornerRadius::same(4), ui.visuals().window_fill());
    painter.rect_stroke(
        frame,
        CornerRadius::same(4),
        Stroke::new(1.0, ui.visuals().window_stroke().color),
        egui::StrokeKind::Inside,
    );
    painter.galley(top_left, galley, color);
}

/// A neutral color for a probe whose trace is not displayed.
pub fn neutral(dark_mode: bool) -> Color32 {
    if dark_mode {
        Color32::from_gray(150)
    } else {
        Color32::from_gray(110)
    }
}

/// The style of marker text.
pub(super) fn font(ui: &Ui) -> egui::FontId {
    TextStyle::Small.resolve(ui.style())
}
