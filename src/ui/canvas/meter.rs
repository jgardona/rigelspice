//! Meters on the canvas: the values in their boxes and the glow of the selected one (spec 018).
//!
//! The canvas knows nothing of results; the application hands it what to draw.

use std::collections::HashMap;

use eframe::egui::{Align2, Color32, FontId, Painter, Pos2, Rect, Shape, Stroke};
use rigelspice_core::geometry::GridPoint;
use rigelspice_core::schematic::{ComponentId, Schematic};

use super::symbols::value_area;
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
    /// The anchors of the node labels that lie on the net (spec 035).
    pub anchors: Vec<GridPoint>,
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
    /// The glow color of the net that a node label anchored at `anchor` lies on, if it glows.
    pub fn label_color(&self, anchor: GridPoint) -> Option<Color32> {
        self.net_glows
            .iter()
            .find(|g| g.anchors.contains(&anchor))
            .map(|g| g.color)
    }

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

/// Chains wire segments into polylines that run through the points where exactly two of them
/// meet. A polyline ends where a wire ends or a net branches. The flag tells a closed loop.
fn chain(segments: &[(GridPoint, GridPoint)]) -> Vec<(Vec<GridPoint>, bool)> {
    let mut edges: Vec<(GridPoint, GridPoint)> = Vec::new();
    for &(a, b) in segments {
        let e = if a <= b { (a, b) } else { (b, a) };
        if a != b && !edges.contains(&e) {
            edges.push(e);
        }
    }
    let mut at: HashMap<GridPoint, Vec<usize>> = HashMap::new();
    for (i, &(a, b)) in edges.iter().enumerate() {
        at.entry(a).or_default().push(i);
        at.entry(b).or_default().push(i);
    }
    let mut used = vec![false; edges.len()];
    // Walks from `start` along the unused edge `first` until a corner-free end is reached.
    let walk = |used: &mut Vec<bool>, start: GridPoint, first: usize| {
        let mut line = vec![start];
        let (mut here, mut edge) = (start, first);
        loop {
            used[edge] = true;
            let (a, b) = edges[edge];
            here = if a == here { b } else { a };
            line.push(here);
            let next = at[&here].iter().copied().find(|&e| !used[e]);
            match next {
                Some(e) if at[&here].len() == 2 => edge = e,
                _ => return line,
            }
        }
    };
    let mut lines = Vec::new();
    let mut starts: Vec<GridPoint> = at.keys().copied().filter(|p| at[p].len() != 2).collect();
    starts.sort();
    for p in starts {
        for &e in &at[&p] {
            if !used[e] {
                lines.push((walk(&mut used, p, e), false));
            }
        }
    }
    // What is left are loops, where every point has two edges.
    for e in 0..edges.len() {
        if !used[e] {
            let mut line = walk(&mut used, edges[e].0, e);
            line.pop();
            lines.push((line, true));
        }
    }
    lines
}

/// Rounds the corners of a path: each one is replaced by a curve that starts and ends `radius`
/// away from it, or half the way to the neighbor when that is closer.
fn rounded(pts: &[Pos2], closed: bool, radius: f32) -> Vec<Pos2> {
    const STEPS: usize = 6;
    let n = pts.len();
    let mut out = Vec::with_capacity(n * (STEPS + 1));
    for i in 0..n {
        let p = pts[i];
        if !closed && (i == 0 || i == n - 1) {
            out.push(p);
            continue;
        }
        let (a, b) = (pts[(i + n - 1) % n], pts[(i + 1) % n]);
        let (da, db) = (a - p, b - p);
        let (la, lb) = (da.length(), db.length());
        let r = radius.min(la / 2.0).min(lb / 2.0);
        if r <= f32::EPSILON || la <= f32::EPSILON || lb <= f32::EPSILON {
            out.push(p);
            continue;
        }
        let (s, e) = (p + da * (r / la), p + db * (r / lb));
        for k in 0..=STEPS {
            let t = k as f32 / STEPS as f32;
            // A quadratic curve with the corner as its control point.
            out.push(
                ((1.0 - t) * (1.0 - t)) * s.to_vec2().to_pos2()
                    + (2.0 * t * (1.0 - t)) * p.to_vec2()
                    + (t * t) * e.to_vec2(),
            );
        }
    }
    out
}

/// Draws the glow under the wires. The segments of a net are chained into polylines, so that
/// the band has no gaps at the corners. It is drawn first, under everything else.
pub(super) fn draw_glows(
    painter: &Painter,
    view: View,
    canvas: Rect,
    overlay: &MeterOverlay,
    background: Color32,
) {
    let k = (view.zoom / REFERENCE_ZOOM).clamp(0.6, 4.0);
    let meters = overlay.glows.iter().map(|g| (g.color, &g.wires));
    let nets = overlay.net_glows.iter().map(|g| (g.color, &g.wires));
    for (color, wires) in meters.chain(nets) {
        let width = 5.0 * k;
        // Blended with the background beforehand and opaque, so that where strokes overlap, as
        // at a junction, the band keeps one color.
        let stroke = Stroke::new(width, background.blend(color.gamma_multiply(0.45)));
        for (line, closed) in chain(wires) {
            let pts: Vec<Pos2> = line
                .iter()
                .map(|&p| view.point_to_screen(canvas, p))
                .collect();
            let pts = rounded(&pts, closed, width * 0.5);
            painter.add(if closed {
                Shape::closed_line(pts, stroke)
            } else {
                Shape::line(pts, stroke)
            });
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
        let area = value_area(c.orientation).translate(gv(c.position));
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

#[cfg(test)]
mod tests {
    use super::*;

    fn p(x: i32, y: i32) -> GridPoint {
        GridPoint::new(x, y)
    }

    #[test]
    fn a_label_takes_the_color_of_the_net_that_glows_and_no_other() {
        let red = Color32::RED;
        let overlay = MeterOverlay {
            net_glows: vec![NetGlow {
                color: red,
                wires: Vec::new(),
                anchors: vec![p(1, 1)],
            }],
            ..MeterOverlay::default()
        };
        assert_eq!(overlay.label_color(p(1, 1)), Some(red));
        assert_eq!(overlay.label_color(p(2, 2)), None);
        assert_eq!(MeterOverlay::default().label_color(p(1, 1)), None);
    }

    #[test]
    fn segments_around_a_corner_become_one_polyline() {
        let lines = chain(&[(p(0, 0), p(4, 0)), (p(4, 4), p(4, 0))]);
        assert_eq!(lines.len(), 1);
        let (line, closed) = &lines[0];
        assert!(!closed);
        assert_eq!(line.len(), 3);
        assert!(line.contains(&p(4, 0)));
    }

    #[test]
    fn a_branch_ends_the_polylines() {
        let lines = chain(&[(p(0, 0), p(2, 0)), (p(2, 0), p(4, 0)), (p(2, 0), p(2, 3))]);
        assert_eq!(lines.len(), 3);
    }

    #[test]
    fn a_loop_is_closed_and_duplicates_are_dropped() {
        let lines = chain(&[
            (p(0, 0), p(2, 0)),
            (p(2, 0), p(2, 2)),
            (p(2, 2), p(0, 2)),
            (p(0, 2), p(0, 0)),
            (p(0, 0), p(2, 0)),
        ]);
        assert_eq!(lines.len(), 1);
        assert!(lines[0].1);
        assert_eq!(lines[0].0.len(), 4);
    }

    #[test]
    fn a_rounded_corner_keeps_the_ends_and_cuts_the_corner() {
        let pts = [
            Pos2::new(0.0, 0.0),
            Pos2::new(10.0, 0.0),
            Pos2::new(10.0, 10.0),
        ];
        let out = rounded(&pts, false, 4.0);
        assert_eq!(out.first(), Some(&pts[0]));
        assert_eq!(out.last(), Some(&pts[2]));
        assert!(!out.contains(&pts[1]));
        assert!(out.iter().all(|q| q.x <= 10.0 && q.y >= 0.0));
    }
}
