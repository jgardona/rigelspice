//! Meters on the canvas: the values in their boxes and the glow of the selected one (spec 018).
//!
//! The canvas knows nothing of results; the application hands it what to draw.

use eframe::egui::{Align2, Color32, FontId, Painter, Rect, Stroke};
use rigelspice_core::geometry::GridPoint;
use rigelspice_core::schematic::{ComponentId, Schematic};

use super::symbols::value_box;
use super::{View, gv};
use crate::ui::theme::bold_family;

/// The wires of one meter that stand out.
#[derive(Clone, Debug, PartialEq)]
pub struct Glow {
    /// The meter, whose symbol takes the same color.
    pub meter: ComponentId,
    /// The color of its trace, or a neutral one when the trace is not displayed.
    pub color: Color32,
    /// The wire segments of the nets on its pins.
    pub wires: Vec<(GridPoint, GridPoint)>,
}

/// The wires of a net that a probe makes stand out (spec 028).
#[derive(Clone, Debug, PartialEq)]
pub struct NetGlow {
    /// The color of its trace, or a neutral one when the trace is not displayed.
    pub color: Color32,
    /// The wire segments of the net.
    pub wires: Vec<(GridPoint, GridPoint)>,
}

/// What the meters show, set by the application before every frame.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct MeterOverlay {
    /// The value of each meter that has one, with its unit.
    pub values: Vec<(ComponentId, String)>,
    /// The meters that stand out.
    pub glows: Vec<Glow>,
    /// The nets that a probe makes stand out.
    pub net_glows: Vec<NetGlow>,
}

impl MeterOverlay {
    /// The color of a meter that stands out.
    pub(super) fn color_of(&self, meter: ComponentId) -> Option<Color32> {
        self.glows
            .iter()
            .find(|g| g.meter == meter)
            .map(|g| g.color)
    }
}

/// A neutral color for a meter whose trace is not displayed.
pub fn neutral(dark_mode: bool) -> Color32 {
    if dark_mode {
        Color32::from_gray(150)
    } else {
        Color32::from_gray(110)
    }
}

/// The zoom at which strokes have their stated width.
const REFERENCE_ZOOM: f32 = 12.0;

/// Draws the glow under the wires.
pub(super) fn draw_glows(painter: &Painter, view: View, canvas: Rect, overlay: &MeterOverlay) {
    let k = (view.zoom / REFERENCE_ZOOM).clamp(0.6, 4.0);
    let meters = overlay.glows.iter().map(|g| (g.color, &g.wires));
    let nets = overlay.net_glows.iter().map(|g| (g.color, &g.wires));
    for (color, wires) in meters.chain(nets) {
        let stroke = Stroke::new(5.0 * k, color.gamma_multiply(0.45));
        for &(a, b) in wires {
            let line = [
                view.point_to_screen(canvas, a),
                view.point_to_screen(canvas, b),
            ];
            painter.line_segment(line, stroke);
        }
    }
}

/// Writes the values in the boxes of the meters, bold, made smaller where they would not fit.
pub(super) fn draw_values(
    painter: &Painter,
    view: View,
    canvas: Rect,
    s: &Schematic,
    overlay: &MeterOverlay,
    color: Color32,
) {
    for (id, value) in &overlay.values {
        let Some(c) = s.component(*id) else {
            continue;
        };
        let area = value_box(c.orientation).translate(gv(c.position));
        let screen = Rect::from_min_max(
            view.to_screen(canvas, area.min.to_vec2()),
            view.to_screen(canvas, area.max.to_vec2()),
        );
        let size = view.zoom * 0.9;
        let layout = |size: f32| {
            let font = FontId::new(size, bold_family());
            painter.layout_no_wrap(value.clone(), font, color)
        };
        let mut galley = layout(size);
        let room = screen.width() * 0.94;
        if galley.size().x > room {
            galley = layout(size * room / galley.size().x);
        }
        let at = Align2::CENTER_CENTER.anchor_size(screen.center(), galley.size());
        painter.galley(at.min, galley, color);
    }
}
