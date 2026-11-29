//! What the canvas does with paintings: placing them and finding them (contracts/ui.md of
//! feature 007).

use std::collections::BTreeSet;

use eframe::egui::{Color32, CornerRadius, Painter, Pos2, Rect, Vec2, vec2};
use rigelspice_core::document::Document;
use rigelspice_core::geometry::GridPoint;
use rigelspice_core::painting::draft::{Draft, PaintingTool, Step};
use rigelspice_core::painting::geometry::{Handle, handles, resized};
use rigelspice_core::painting::hit::{TextMetrics, bounds};
use rigelspice_core::painting::{PaintPoint, PaintingId, Shape, UNITS_PER_GRID};
use rigelspice_core::schematic::Schematic;
use rigelspice_core::schematic::edit::{Selection, add_painting, set_painting};

use super::View;
use crate::ui::painting::to_screen;

/// Side of a resize handle, in points.
const HANDLE_SIZE: f32 = 8.0;
/// How far from the middle of a handle, in points, a press still takes it.
const HANDLE_REACH: f32 = 6.0;

/// The exact position of a screen point in drawing units.
pub(super) fn units(view: View, canvas: Rect, screen: Pos2) -> (f32, f32) {
    let p = view.to_grid(canvas, screen) * UNITS_PER_GRID as f32;
    (p.x, p.y)
}

/// Takes a click of a painting tool. A finished painting is one undo step and becomes the
/// selection. Returns the point of a painting that a dialog has to describe first.
pub(super) fn click(
    draft: &mut Draft,
    doc: &mut Document,
    selection: &mut Selection,
    at: GridPoint,
    pointer: (f32, f32),
) -> Option<PaintPoint> {
    match draft.click(PaintPoint::from_grid(at), pointer) {
        Step::Continue => {}
        Step::OpenDialog(point) => return Some(point),
        Step::Finished(shape) => {
            // A finished draft is a valid shape, so adding it succeeds.
            if let Ok(id) = doc.apply(|s| add_painting(s, shape)) {
                *selection = Selection {
                    paintings: [id].into(),
                    ..Selection::default()
                };
            }
        }
    }
    None
}

/// The shapes to show while a painting is being placed, with identifiers that no painting of a
/// document has.
pub(super) fn preview(
    draft: &Draft,
    at: GridPoint,
    pointer: (f32, f32),
) -> Vec<(PaintingId, Shape)> {
    draft
        .preview(PaintPoint::from_grid(at), pointer)
        .into_iter()
        .zip((0..).map(|n| PaintingId(u64::MAX - n)))
        .map(|(shape, id)| (id, shape))
        .collect()
}

/// The hint shown above the canvas.
pub(super) fn hint(draft: &Draft) -> String {
    let tool = draft.tool();
    let steps = match tool {
        PaintingTool::Line | PaintingTool::Arrow => "click the start, then the end",
        PaintingTool::Ellipse
        | PaintingTool::FilledEllipse
        | PaintingTool::Rectangle
        | PaintingTool::FilledRectangle => "click one corner, then the opposite one",
        PaintingTool::Arc => "click two corners, then where the arc starts and ends",
        PaintingTool::Text | PaintingTool::Image => "click where it goes",
    };
    format!("{} — {steps}, Esc to stop", tool.name())
}

/// The bounds of a shape in grid units.
fn grid_bounds(shape: &Shape, metrics: &dyn TextMetrics) -> (Vec2, Vec2) {
    let b = bounds(shape, metrics);
    let units = UNITS_PER_GRID as f32;
    (
        vec2(b.min.0, b.min.1) / units,
        vec2(b.max.0, b.max.1) / units,
    )
}

/// The paintings that lie entirely inside the grid rectangle `[min, max]`.
pub(super) fn inside(
    s: &Schematic,
    min: Vec2,
    max: Vec2,
    metrics: &dyn TextMetrics,
) -> BTreeSet<PaintingId> {
    s.paintings
        .iter()
        .filter(|p| {
            let (low, high) = grid_bounds(&p.shape, metrics);
            low.x >= min.x && low.y >= min.y && high.x <= max.x && high.y <= max.y
        })
        .map(|p| p.id)
        .collect()
}

/// `content`, in grid units, widened to hold every painting.
pub(super) fn with_paintings(
    content: Option<(Vec2, Vec2)>,
    s: &Schematic,
    metrics: &dyn TextMetrics,
) -> Option<(Vec2, Vec2)> {
    s.paintings
        .iter()
        .map(|p| grid_bounds(&p.shape, metrics))
        .chain(content)
        .reduce(|(low, high), (min, max)| (low.min(min), high.max(max)))
}

fn handle_position(view: View, canvas: Rect, p: PaintPoint) -> Pos2 {
    to_screen(view, canvas, p.to_f32())
}

/// The handle of a selected painting at a screen position, with the shape it belongs to; the
/// topmost painting wins.
pub(super) fn handle_at(
    s: &Schematic,
    selection: &Selection,
    view: View,
    canvas: Rect,
    screen: Pos2,
) -> Option<(PaintingId, Handle, Shape)> {
    s.paintings
        .iter()
        .rev()
        .filter(|p| selection.paintings.contains(&p.id))
        .find_map(|p| {
            handles(&p.shape)
                .into_iter()
                .map(|(handle, at)| (handle, handle_position(view, canvas, at).distance(screen)))
                .filter(|&(_, distance)| distance <= HANDLE_REACH)
                .min_by(|a, b| a.1.total_cmp(&b.1))
                .map(|(handle, _)| (p.id, handle, p.shape.clone()))
        })
}

/// Drags `handle` to the grid point `to`. A position that would make an invalid shape keeps the
/// last valid one.
pub(super) fn resize(
    s: &mut Schematic,
    id: PaintingId,
    handle: Handle,
    original: &Shape,
    to: GridPoint,
) {
    if let Some(shape) = resized(original, handle, PaintPoint::from_grid(to)) {
        // A resized shape has been validated.
        let _ = set_painting(s, id, shape);
    }
}

/// Draws the resize handles of a selected shape.
pub(super) fn draw_handles(
    painter: &Painter,
    view: View,
    canvas: Rect,
    shape: &Shape,
    color: Color32,
) {
    for (_, at) in handles(shape) {
        let center = handle_position(view, canvas, at);
        let square = Rect::from_center_size(center, Vec2::splat(HANDLE_SIZE));
        painter.rect_filled(square, CornerRadius::ZERO, color);
    }
}
