//! Drawing the spectra and moving their cursors.

use eframe::egui::{self, Color32, Id, Key, Pos2, Rect, Ui, Vec2b, vec2};
use egui_plot::{
    CoordinatesFormatter, Corner, Legend, Line, Plot, PlotPoint, PlotPoints, PlotTransform,
};
use rigelspice_core::measure::decimate;
use rigelspice_core::signal::unit::Unit;
use rigelspice_core::units::format_engineering;

use super::axes::{PlotSlot, YCursor};
use super::cursors::CursorRef;
use super::draw::{pixel_columns, trace_width};
use super::labels::{paint_cursor_labels, paint_cursor_lines};
use super::log_grid::{log_label, log_marks};
use super::palette;
use super::spectrum_view::{SHOWN_DEPTH, Shown, SpectrumView, decibels, level_label};
use super::view::PlotView;
use crate::ui::theme;

pub(super) fn draw(ui: &mut Ui, view: &mut PlotView, shown: &[Shown], width: f32, height: f32) {
    let capturing = view.capturing;
    let state = &mut view.spectrum;
    let log = state.log_frequency;
    let to_plot = |f: f64| {
        if log {
            f.max(f64::MIN_POSITIVE).log10()
        } else {
            f
        }
    };
    let previous = state.last_transform;
    let columns = pixel_columns(
        previous.map_or(width, |t| t.frame().width()),
        ui.ctx().pixels_per_point(),
    );
    let range = previous.map(|t| (t.bounds().min()[0], t.bounds().max()[0]));
    let reset = std::mem::take(&mut state.reset) || previous.is_none();

    let pointer = ui.ctx().pointer_hover_pos();
    let pressed_at = ui.input(|i| i.pointer.press_origin());
    let cursors_x = state.x_cursors.map(|c| c.map(to_plot));
    let near = |p: Pos2| {
        let t = previous?;
        let close = |d: f32| d.abs() < 6.0;
        cursors_x
            .iter()
            .position(|c| c.is_some_and(|x| close(t.position_from_point_x(x) - p.x)))
            .map(CursorRef::X)
            .or_else(|| {
                state
                    .y_cursors
                    .iter()
                    .position(|c| c.is_some_and(|y| close(t.position_from_point_y(y) - p.y)))
                    .map(CursorRef::Y)
            })
    };
    let grabbed = pressed_at.or(pointer).and_then(near);

    let mut widget = Plot::new("spectrum_plot")
        .id(Id::unique("spectrum_plot"))
        .legend(Legend::default())
        .width(width)
        .height(height)
        .x_axis_label("frequency (Hz)")
        .y_axis_label(level_label(shown))
        .allow_drag(grabbed.is_none() && state.dragging.is_none())
        .allow_axis_zoom_drag(Vec2b::new(true, true));
    if capturing {
        // No pointer readout or rulers in a picture.
        widget = widget.show_x(false).show_y(false);
    } else {
        widget = widget.coordinates_formatter(
            Corner::LeftBottom,
            CoordinatesFormatter::new(move |point, _| {
                let f = if log { 10f64.powf(point.x) } else { point.x };
                format!(
                    "x  {}\ny  {}",
                    format_engineering(f, "Hz"),
                    decibels(point.y)
                )
            }),
        );
    }
    if log {
        // The grid of the decades, as in Qucs-S (spec 026, FR-001).
        widget = widget.x_grid_spacer(log_marks);
    }
    widget = widget.x_axis_formatter(move |mark, range| {
        if log {
            log_label(mark.value, range)
        } else {
            format_engineering(mark.value, "Hz")
        }
    });
    // The whole spectrum from side to side, and from just above its top downward.
    let (mut left, mut right, mut top) = (f64::MAX, f64::MIN, f64::MIN);
    for computed in shown.iter().filter_map(|s| s.computed.as_ref().ok()) {
        let (xs, ys) = computed.points(log);
        if let (Some(&first), Some(&last)) = (xs.first(), xs.last()) {
            (left, right) = (left.min(first), right.max(last));
        }
        top = ys
            .iter()
            .copied()
            .filter(|y| y.is_finite())
            .fold(top, f64::max);
    }
    let dark_mode = ui.visuals().dark_mode;
    let lines: Vec<(String, Vec<[f64; 2]>, Color32)> = shown
        .iter()
        .filter_map(|s| {
            let (xs, ys) = s.computed.as_ref().ok()?.points(log);
            let visible = range.filter(|_| !reset).unwrap_or((left, right));
            let points = decimate(xs, ys, visible, columns);
            let color = palette::color(s.color, dark_mode);
            Some((s.name.clone(), points, color))
        })
        .collect();
    view.plot_area = Some(Rect::from_min_size(ui.cursor().min, vec2(width, height)));
    let emphasized = view.emphasized.clone();
    let names: Vec<String> = lines.iter().map(|(name, ..)| name.clone()).collect();
    let state = &mut view.spectrum;
    let width = trace_width(ui.ctx().pixels_per_point());
    let cursors_y = state.y_cursors;
    let response = theme::with_stock_widgets(ui, |ui| {
        widget.show(ui, move |pui| {
            if reset && left < right && top.is_finite() {
                pui.set_plot_bounds_x(left..=right);
                pui.set_plot_bounds_y(top - SHOWN_DEPTH..=top + 10.0);
            }
            for (name, points, color) in lines {
                let highlighted = super::shows_any(&name, &emphasized);
                // A level that is not finite, as that of no amplitude at all, is a gap.
                for part in points.split(|p| !p[1].is_finite()) {
                    if !part.is_empty() {
                        pui.line(
                            Line::new(name.clone(), PlotPoints::new(part.to_vec()))
                                .color(color)
                                .width(width)
                                .highlight(highlighted)
                                .allow_hover(false)
                                .allow_band(false),
                        );
                    }
                }
            }
            pui.pointer_coordinate()
        })
    });
    let pointed = super::legend_signal(response.hovered_plot_item, &names);
    let transform = response.transform;
    // Painted, not added to the plot: items would take part in its automatic bounds.
    paint_cursor_lines(
        ui,
        &transform,
        cursors_x,
        cursors_y,
        palette::cursor(dark_mode),
    );
    paint_cursor_labels(
        ui,
        &transform,
        cursors_x,
        cursors_y.map(|c| {
            c.map(|y| YCursor {
                y,
                pane: Unit::Decibel,
                slot: PlotSlot::MAIN,
            })
        }),
    );
    let moved = previous.is_none_or(|p| {
        p.bounds().min() != transform.bounds().min()
            || p.bounds().max() != transform.bounds().max()
            || p.frame() != transform.frame()
    });
    state.last_transform = Some(transform);
    if moved {
        // The points were reduced for the previous view.
        ui.ctx().request_repaint();
    }
    input(
        ui,
        state,
        &response.response,
        response.inner,
        transform,
        grabbed,
    );
    if pointed.is_some() {
        view.legend_hover = pointed;
    }
}

/// Places cursors with the keys 1, 2 and Shift+1, Shift+2, and moves a dragged cursor.
fn input(
    ui: &Ui,
    state: &mut SpectrumView,
    response: &egui::Response,
    pointer: Option<PlotPoint>,
    transform: PlotTransform,
    grabbed: Option<CursorRef>,
) {
    let log = state.log_frequency;
    let real = |x: f64| if log { 10f64.powf(x) } else { x };
    if response.hovered()
        && !ui.ctx().egui_wants_keyboard_input()
        && let Some(at) = pointer
    {
        let (one, two, shift) = ui.input(|i| {
            (
                i.key_pressed(Key::Num1),
                i.key_pressed(Key::Num2),
                i.modifiers.shift,
            )
        });
        for (pressed, index) in [(one, 0), (two, 1)] {
            if pressed && shift {
                state.y_cursors[index] = Some(at.y);
            } else if pressed {
                state.x_cursors[index] = Some(real(at.x));
            }
        }
    }
    if response.drag_started() {
        state.dragging = grabbed;
    }
    if let (Some(which), Some(p)) = (state.dragging, response.interact_pointer_pos()) {
        let value = transform.value_from_position(p);
        match which {
            CursorRef::X(i) => state.x_cursors[i] = Some(real(value.x)),
            CursorRef::Y(i) => state.y_cursors[i] = Some(value.y),
        }
    }
    if response.drag_stopped() {
        state.dragging = None;
    }
}
