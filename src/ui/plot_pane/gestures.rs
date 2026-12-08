//! Zooming one axis alone by dragging or scrolling over it (spec 003, FR-025).

use eframe::egui::{Id, Pos2, Rect, Response, Sense, Ui};
use egui_plot::PlotTransform;

use super::axes::{drag_zoom, scroll_zoom, zoomed_range};
use super::draw::PaneSpec;
use super::view::PlotView;

/// The magnification asked for over an axis, and where: by dragging it or by scrolling.
fn gesture(ui: &Ui, response: &Response) -> Option<(f64, Pos2)> {
    if response.dragged() {
        let down = response.drag_delta().y;
        let from = ui.input(|i| i.pointer.press_origin());
        if down != 0.0 {
            return from.map(|from| (drag_zoom(down), from));
        }
    }
    let scrolled = ui.input(|i| i.smooth_scroll_delta().y);
    response
        .hover_pos()
        .filter(|_| scrolled != 0.0)
        .map(|at| (scroll_zoom(scrolled), at))
}

/// Zooms one axis alone when it is dragged or scrolled over (spec 003, FR-025). The areas of
/// the axes are those of the widget around the plot area. Dragging the X axis is the library's.
pub(super) fn axis_gestures(
    ui: &mut Ui,
    view: &mut PlotView,
    spec: &PaneSpec,
    id: Id,
    widget: Rect,
    transform: PlotTransform,
) {
    let area = *transform.frame();
    let bounds = transform.bounds();
    let y_bounds = (bounds.min()[1], bounds.max()[1]);

    let left = Rect::from_x_y_ranges(widget.left()..=area.left(), area.y_range());
    let response = ui.interact(left, id.with("left_axis"), Sense::drag());
    if let Some((factor, at)) = gesture(ui, &response) {
        let pivot = transform.value_from_position(at).y;
        view.y_request = Some((spec.key, zoomed_range(y_bounds, factor, pivot)));
        // The right signals are drawn in left coordinates: move them against the zoom, so that
        // they stay where they are on the screen.
        if spec.axes.map.is_some() {
            let zoomed = view
                .right_view_of(spec.key.slot)
                .zoomed(1.0 / factor, pivot);
            view.set_right_view(spec.key.slot, zoomed);
        }
        ui.ctx().request_repaint();
    }
    if spec.axes.map.is_some() {
        let right = Rect::from_x_y_ranges(area.right()..=widget.right(), area.y_range());
        let response = ui.interact(right, id.with("right_axis"), Sense::drag());
        if let Some((factor, at)) = gesture(ui, &response) {
            let pivot = transform.value_from_position(at).y;
            let zoomed = view.right_view_of(spec.key.slot).zoomed(factor, pivot);
            view.set_right_view(spec.key.slot, zoomed);
            // Keep the left axis from following the moved signals.
            view.y_request = Some((spec.key, y_bounds));
            ui.ctx().request_repaint();
        }
    }
    let below = Rect::from_x_y_ranges(area.x_range(), area.bottom()..=widget.bottom());
    // Only the wheel: a drag on the X axis stays with the library.
    let response = ui.interact(below, id.with("x_axis"), Sense::hover());
    let scrolled = ui.input(|i| i.smooth_scroll_delta().y);
    if let Some(at) = response.hover_pos()
        && scrolled != 0.0
    {
        let pivot = transform.value_from_position(at).x;
        let x_bounds = (bounds.min()[0], bounds.max()[0]);
        let (lo, hi) = zoomed_range(x_bounds, scroll_zoom(scrolled), pivot);
        view.zoom_x(lo, hi);
        ui.ctx().request_repaint();
    }
}
