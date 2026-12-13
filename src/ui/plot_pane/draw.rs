//! Drawing the plot: traces, axes and cursor lines.

use eframe::egui::emath;
use eframe::egui::{Color32, Id, Rect, TextStyle, Ui, Vec2b, pos2, vec2};
use egui_plot::{
    AxisHints, Corner, GridMark, HPlacement, Legend, Line, Plot, PlotPoint, PlotPoints,
    PlotTransform, Points,
};
use rigelspice_core::measure::{AxisScale, XOrder, interpolate};
use rigelspice_core::signal::unit::Unit;
use rigelspice_core::sim::PlotData;
use rigelspice_core::units::format_engineering;

use super::axes::{AxisAssignment, PlotKey, PlotSlot, Side};
use super::cursor_marks::{CursorMarks, YMark, paint_cursor_marks};
use super::gestures::axis_gestures;
use super::labels::{ReadoutRow, paint_pointer_box, pointer_readout, x_label};
use super::log_grid::{LIMIT, log_label, log_marks};
use super::markers::{MARKER_RADIUS, markers};
use super::palette;
use super::traces::{Trace, TraceCache, TraceLines, axis_scale};
use super::view::{Pane, PlotView};
use crate::ui::theme;

/// Width of a trace in points: 1.5 points, but never under two physical pixels, below which the
/// brightness of a steep line varies with where it falls on the pixel grid.
pub(super) fn trace_width(pixels_per_point: f32) -> f32 {
    1.5f32.max(2.0 / pixels_per_point)
}

/// Pixel columns across a plot of `width` points: its drawing follows the screen's physical
/// pixels (spec 003, FR-004).
pub(super) fn pixel_columns(width: f32, pixels_per_point: f32) -> usize {
    (width * pixels_per_point).ceil().max(1.0) as usize
}

/// Where a plot is on screen and what it shows: when this changes, so does what to draw.
fn placement(transform: PlotTransform) -> (Rect, [f64; 2], [f64; 2]) {
    let bounds = transform.bounds();
    (*transform.frame(), bounds.min(), bounds.max())
}

/// The least height of a plot.
const MIN_PANE_HEIGHT: f32 = 50.0;
/// The longest label of an axis in engineering notation, with a sign.
const LONGEST_Y_LABEL: &str = "-999.9 µ";
/// Room in points that `egui_plot` keeps on both sides of an axis label.
const LABEL_MARGINS: f32 = 8.0;
/// What the title of an axis takes beside its labels, in lines of text.
const TITLE_LINES: f32 = 1.5;

/// The height that the X axis adds to the lowest of stacked plots: a line of labels and the
/// title.
fn x_axis_height(ui: &Ui) -> f32 {
    2.0 * ui.text_style_height(&TextStyle::Body)
}

/// The width of a Y axis with room for the longest label. Stacked plots get this width, so that
/// their plot areas line up.
fn y_axis_width(ui: &Ui) -> f32 {
    let font = TextStyle::Body.resolve(ui.style());
    let label = ui
        .painter()
        .layout_no_wrap(LONGEST_Y_LABEL.to_owned(), font, Color32::WHITE)
        .size()
        .x;
    label + LABEL_MARGINS + TITLE_LINES * ui.text_style_height(&TextStyle::Body)
}

/// What one plot of the pane shows.
pub(super) struct PaneSpec {
    /// How the plot is told apart from the others: its slot and the unit of its left axis.
    pub(super) key: PlotKey,
    /// Unit of its left axis.
    pub(super) unit: Unit,
    /// Its axes: a plot of the one-unit-per-plot layout has a left one only.
    pub(super) axes: AxisAssignment,
    /// The traces it draws, as indices into the cache.
    members: Vec<usize>,
    /// The axis of each member.
    sides: Vec<Side>,
}

/// The plots to draw, from top to bottom (spec 026, FR-011b).
fn pane_specs(view: &PlotView, cache: &TraceCache) -> Vec<PaneSpec> {
    view.plot_plans(&cache.traces, &cache.plots)
        .into_iter()
        .map(|plan| {
            let slot = plan.key.slot;
            // The right axis of a plot is seen through its own zoom.
            let axes = plan.axes.viewed(view.right_view_of(slot));
            PaneSpec {
                key: plan.key,
                unit: plan.key.unit,
                axes,
                members: plan.members,
                sides: plan.sides,
            }
        })
        .collect()
}

/// The hints of the left axis of a plot that also has a right axis. In stacked plots its labels
/// are of bounded length and it is as wide as the others, so that the plot areas line up.
fn left_hints<'a>(label: &'a str, stacked: bool, width: f32) -> AxisHints<'a> {
    let hints = AxisHints::new_y().label(label);
    if stacked {
        hints.min_thickness(width).formatter(|mark, range| {
            let span = range.end() - range.start();
            let value = if mark.value.abs() <= span.abs() * 1e-9 {
                0.0
            } else {
                mark.value
            };
            format_engineering(value, "")
        })
    } else {
        hints.formatter(plain_tick)
    }
}

/// The label of a tick on an axis of unbounded label length: the library's plain decimals for
/// ordinary magnitudes, engineering or scientific notation for very large or very small ones,
/// which would otherwise be written as a long run of digits (`60000000000000000000`).
fn plain_tick(mark: GridMark, _range: &std::ops::RangeInclusive<f64>) -> String {
    let step = mark.step_size.abs();
    if mark.value.abs() <= step * 1e-9 {
        // Rounding residue around zero.
        return "0".to_owned();
    }
    if mark.value.abs() >= 1e6 || step < 1e-6 {
        return format_engineering(mark.value, "");
    }
    // As the library does: if the step to the next tick is `0.01`, two decimals.
    let decimals = (-step.log10().round()).max(0.0) as usize;
    emath::format_with_decimals_in_range(mark.value, decimals..=decimals)
}

/// What this frame asks of one plot.
struct PaneFrame {
    /// Show all data again.
    reset: bool,
    /// Fit the Y axis to the values again: the AC view changed.
    refit_y: bool,
    /// X range to show.
    zoom: Option<(f64, f64)>,
    /// Y range to show.
    y: Option<(f64, f64)>,
    /// How the plot was drawn in the last frame.
    previous: Option<PlotTransform>,
    /// Pixel columns across the plot area.
    columns: usize,
    /// One of several stacked plots.
    stacked: bool,
    /// The lowest plot, which carries the X axis.
    lowest: bool,
    /// The first plot of a stack, or the only plot: it names the X cursors.
    topmost: bool,
    /// Some plot of the stack has a right axis: every plot keeps room for one, so that the plot
    /// areas line up and the shared X cursors meet.
    right_gutter: bool,
    height: f32,
    width: f32,
}

/// Draws the plots with their traces and cursors, and handles zooming, cursor placement and
/// dragging.
pub(super) fn draw_plot(
    ui: &mut Ui,
    view: &mut PlotView,
    plot: &PlotData,
    cache: &TraceCache,
    width: f32,
    height: f32,
) {
    // The plot area is narrower than the widget by its axes; before the first frame only the
    // widget width is known.
    let plot_width = view.last_transform.map_or(width, |t| t.frame().width());
    let columns = pixel_columns(plot_width, ui.ctx().pixels_per_point());
    let reset = std::mem::take(&mut view.reset);
    if reset {
        view.reset_right_views();
    }
    let refit_y = std::mem::take(&mut view.refit_y);
    let zoom = view.zoom_request.take();
    if zoom.is_some() {
        // Reduce the points for the range that is about to be shown.
        view.last_x_range = zoom;
    }
    let y_request = view.y_request.take();
    let drawn_range = view.last_x_range;
    let mut lines = view.decimated(cache, columns);

    let specs = pane_specs(view, cache);
    let previous = view.panes.clone();
    let count = specs.len() as f32;
    let stacked = specs.len() > 1;
    let right_gutter = stacked
        && specs
            .iter()
            .any(|s| s.axes.map.is_some() && s.axes.right_label().is_some());
    // The plots share the height; the lowest one is taller by its X axis.
    let axis = if stacked { x_axis_height(ui) } else { 0.0 };
    let spacing = ui.spacing().item_spacing.y * (count - 1.0);
    let each = ((height - spacing - axis) / count).max(MIN_PANE_HEIGHT);
    let mut panes = Vec::with_capacity(specs.len());
    let top_left = ui.cursor().min;
    let mut moved = previous.len() != specs.len();
    for (k, spec) in specs.iter().enumerate() {
        let lowest = k + 1 == specs.len();
        let last = previous
            .iter()
            .find(|p| p.slot == spec.key.slot && p.unit == spec.key.unit);
        // A plot whose left axis changed its unit, as when the last voltage is hidden, or that
        // has just appeared, cannot keep its Y range: the values would be off the screen.
        let new_unit = !previous.is_empty() && last.is_none();
        let frame = PaneFrame {
            reset,
            refit_y: refit_y || new_unit,
            // Fitting resets both axes, so the X range is asked for again.
            zoom: zoom.or(drawn_range.filter(|_| new_unit && !reset)),
            y: y_request
                .filter(|(key, _)| *key == spec.key)
                .map(|(_, y)| y),
            previous: last.map(|p| p.transform),
            columns,
            stacked,
            lowest,
            topmost: k == 0,
            right_gutter,
            height: if lowest { each + axis } else { each },
            width,
        };
        let drawn = spec
            .members
            .iter()
            .map(|&i| (i, std::mem::take(&mut lines[i])))
            .collect();
        let transform = draw_pane(ui, view, plot, cache, spec, drawn, &frame);
        moved |= frame.previous.map(placement) != Some(placement(transform));
        panes.push(Pane {
            unit: spec.unit,
            slot: spec.key.slot,
            transform,
        });
    }
    view.plot_area = Some(Rect::from_min_max(
        top_left,
        pos2(top_left.x + width, ui.min_rect().bottom()),
    ));
    // The X axes are linked, and the lowest plot is drawn last, so it shows the newest range.
    view.last_transform = panes.first().map(|p| p.transform);
    view.last_x_range = panes.last().map(|p| {
        let bounds = p.transform.bounds();
        (bounds.min()[0], bounds.max()[0])
    });
    view.panes = panes;
    // This frame was prepared for the last frame's view; draw once more when it has changed.
    if moved || view.last_x_range != drawn_range {
        ui.ctx().request_repaint();
    }
}

/// Draws one plot and returns how it maps to the screen.
fn draw_pane(
    ui: &mut Ui,
    view: &mut PlotView,
    plot: &PlotData,
    cache: &TraceCache,
    spec: &PaneSpec,
    lines: Vec<(usize, TraceLines)>,
    frame: &PaneFrame,
) -> PlotTransform {
    let traces = &cache.traces;
    let scale = axis_scale(plot, view.log_frequency);
    let pointer = ui.ctx().pointer_hover_pos();
    // While the button is down, what counts is where it was pressed: a fast pointer is already
    // far from the cursor it grabbed when the drag is recognized.
    let pressed_at = ui.input(|i| i.pointer.press_origin());
    let near = pressed_at.or(pointer).and_then(|p| view.near_cursor(p));
    let allow_drag = near.is_none() && view.dragging.is_none();
    let y_unit = spec.axes.left;
    let y_label = y_unit.symbol();
    let secondary = spec.axes.map;
    let right_label = spec.axes.right_label();
    // Fixed ids: a plot keeps its view when the readout area appears and the plot moves within
    // the layout.
    let id = if frame.stacked && spec.key.slot == PlotSlot::MAIN {
        Id::unique(("results_plot", y_unit))
    } else if frame.stacked {
        // A plot that the user stacked keeps its view when its unit changes: it is refitted.
        Id::unique(("results_plot", spec.key.slot.number()))
    } else {
        Id::unique("results_plot")
    };
    let mut plot_widget = Plot::new("results_plot")
        .id(id)
        .legend(Legend::default().position(if frame.stacked {
            Corner::LeftTop
        } else {
            Corner::RightTop
        }))
        .height(frame.height)
        .width(frame.width)
        .allow_drag(allow_drag)
        .allow_double_click_reset(true)
        // Dragging a Y axis is handled here, one axis at a time; the library would apply it to
        // both.
        .allow_axis_zoom_drag(Vec2b::new(true, false))
        .show_axes(Vec2b::new(frame.lowest, true));
    if frame.lowest {
        let source = view.sweep_source();
        plot_widget = plot_widget.x_axis_label(x_label(plot, source));
    }
    if frame.stacked {
        let shared = Vec2b::new(true, false);
        plot_widget = plot_widget
            .link_axis(Id::unique("plot_x"), shared)
            .link_cursor(Id::unique("plot_cursor"), shared)
            // Labels of bounded length, so that no axis outgrows the shared width.
            .y_axis_formatter(|mark, range| {
                let span = range.end() - range.start();
                // Rounding residue around zero would otherwise be labelled.
                let value = if mark.value.abs() <= span.abs() * 1e-9 {
                    0.0
                } else {
                    mark.value
                };
                format_engineering(value, "")
            })
            .y_axis_min_width(y_axis_width(ui));
    }
    // Automatic bounds must cover every sample, not only the points reduced for the last view:
    // those follow from the bounds, and the two would otherwise shrink each other.
    for (lo, hi) in traces.iter().filter_map(Trace::x_extent) {
        plot_widget = plot_widget.include_x(lo).include_x(hi);
    }
    if view.capturing {
        // No pointer readout or rulers in a picture.
        plot_widget = plot_widget.show_x(false).show_y(false);
    }
    let right_width = y_axis_width(ui);
    plot_widget = match secondary.zip(right_label) {
        // No right axis here, but another plot has one: an empty axis as wide as that one.
        None if frame.stacked && frame.right_gutter => plot_widget.custom_y_axes(vec![
            left_hints(y_label, true, right_width),
            AxisHints::new_y()
                .placement(HPlacement::Right)
                .min_thickness(right_width)
                .formatter(|_, _| String::new()),
        ]),
        None if frame.stacked => plot_widget.y_axis_label(y_label),
        None => plot_widget
            .y_axis_label(y_label)
            .y_axis_formatter(plain_tick),
        Some((map, label)) => plot_widget.custom_y_axes(vec![
            left_hints(y_label, frame.stacked, right_width),
            AxisHints::new_y()
                .label(label)
                .placement(HPlacement::Right)
                .min_thickness(right_width)
                .formatter(move |mark, range| {
                    format_engineering(map.tick_value(mark.value, range), "")
                }),
        ]),
    };
    if scale == AxisScale::Log10 {
        // The grid of the decades, as in Qucs-S (spec 026, FR-001).
        plot_widget = plot_widget
            .x_grid_spacer(log_marks)
            .x_axis_formatter(|mark, range| log_label(mark.value, range));
    } else {
        plot_widget = plot_widget.x_axis_formatter(plain_tick);
    }
    let cursors_x = view.x_positions();
    // Only the cursors of this plot.
    let cursors_y = view.y_cursors.map(|c| c.filter(|c| c.key() == spec.key));
    let dark_mode = ui.visuals().dark_mode;
    let plotted: Vec<(String, TraceLines, Vec<[f64; 2]>, Color32)> = lines
        .into_iter()
        .enumerate()
        .map(|(position, (i, mut lines))| {
            let t = &traces[i];
            let color = palette::color(t.color, dark_mode);
            let mut name = t.name.clone();
            // On the right axis by the side that the plot gave it (spec 026, FR-006).
            let map = secondary.filter(|_| spec.sides[position] == Side::Right);
            if let Some(map) = map {
                for p in lines.iter_mut().flatten() {
                    p[1] = map.to_primary(p[1]);
                }
                name.push_str(" (right)");
            }
            // Where the samples fall on screen is known from the last frame.
            let marked = frame
                .previous
                .filter(|_| view.markers)
                .map_or_else(Vec::new, |tf| markers(t, map, &tf, frame.columns / 4));
            (name, lines, marked, color)
        })
        .collect();
    let width = trace_width(ui.ctx().pixels_per_point());
    // The traces of the selected meter and of the signal pointed at stand out, in front.
    let emphasized = view.emphasized.clone();
    let names: Vec<String> = plotted.iter().map(|(name, ..)| name.clone()).collect();
    // The area the widget is about to take, axes included.
    let widget = Rect::from_min_size(ui.cursor().min, vec2(frame.width, frame.height));
    // A refit shows everything and then asks for the X range again, which the zoom holds.
    let (fit, zoom, y) = (frame.reset || frame.refit_y, frame.zoom, frame.y);
    let response = theme::with_stock_widgets(ui, |ui| {
        plot_widget.show(ui, move |pui| {
            // The trace nearest to the pointer, for the drawing to show where it is.
            let mut nearest = super::hover::Nearest::default();
            let pointed = pui.pointer_coordinate().zip(pointer);
            if fit {
                pui.set_auto_bounds(true);
            }
            if let Some((lo, hi)) = zoom {
                pui.set_plot_bounds_x(lo..=hi);
            }
            if let Some((lo, hi)) = y {
                pui.set_plot_bounds_y(lo..=hi);
            }
            for (name, lines, marked, color) in plotted {
                if let Some((at, pointer)) = pointed
                    && let Some(y) = super::hover::y_at(&lines, at.x)
                {
                    let on_screen = pui
                        .transform()
                        .position_from_point(&PlotPoint::new(at.x, y));
                    nearest.offer(&name, (on_screen.y - pointer.y).abs());
                }
                // One line per run, all under the same name and so one legend entry.
                let highlighted = super::shows_any(&name, &emphasized);
                for points in lines {
                    // No band: for dense data the library would otherwise fill one-point-wide
                    // buckets instead of stroking the line, which breaks steep edges into bright
                    // dashes and draws noise away from its samples (spec 003, research R1).
                    pui.line(
                        Line::new(name.clone(), PlotPoints::new(points))
                            .color(color)
                            .width(width)
                            // As when the pointer is over its legend entry.
                            .highlight(highlighted)
                            // The library would report the reduced drawing points; the pointer
                            // readout and the cursors give the values.
                            .allow_hover(false)
                            .allow_band(false),
                    );
                }
                if !marked.is_empty() {
                    pui.points(
                        Points::new(name, PlotPoints::new(marked))
                            .color(color)
                            .radius(MARKER_RADIUS)
                            .highlight(highlighted)
                            .allow_hover(false),
                    );
                }
            }
            (pui.pointer_coordinate(), pui.plot_bounds(), nearest.name())
        })
    });
    if let Some(signal) = super::legend_signal(response.hovered_plot_item, &names) {
        view.legend_hover = Some(signal);
    }
    let (pointer_coord, _, on_trace) = response.inner;
    // A trace under the pointer is pointed at as its legend entry is.
    if view.legend_hover.is_none()
        && let Some(name) = on_trace
    {
        view.legend_hover = Some(super::signal_of_trace(&name).to_owned());
    }
    let transform = response.transform;
    if scale == AxisScale::Log10 {
        keep_log_range(view, &transform);
    }
    let marks = CursorMarks {
        x: cursors_x,
        // Read as the readout reads them: in the unit of the plot's left axis.
        y: [0, 1].map(|i| {
            cursors_y[i].map(|c| YMark {
                level: c.y,
                label: format!("Y{} {}", i + 1, format_engineering(c.y, c.pane.symbol())),
            })
        }),
        delta_y: match cursors_y {
            [Some(a), Some(b)] => {
                let mut text = format!("ΔY {}", format_engineering(b.y - a.y, a.pane.symbol()));
                // The change on the right axis, when the plot has one.
                if let Some(map) = secondary {
                    let delta = map.to_secondary(b.y) - map.to_secondary(a.y);
                    text.push_str(&format!(
                        "\nΔY right {}",
                        format_engineering(delta, spec.axes.right_unit().symbol())
                    ));
                }
                Some(text)
            }
            _ => None,
        },
        x_tabs: frame.topmost,
        colors: palette::cursor_colors(dark_mode),
    };
    if let Some((lo, hi)) = paint_cursor_marks(ui, &transform, &marks, id) {
        view.zoom_x(lo, hi);
    }
    if !view.capturing
        && let (Some(point), Some(pointer)) = (pointer_coord, response.response.hover_pos())
    {
        let bounds = transform.bounds();
        let visible = bounds.min()[1]..=bounds.max()[1];
        let mut rows = pointer_readout(
            &point,
            visible,
            plot.scale.quantity.unit(),
            scale,
            &spec.axes,
        );
        // Each signal of this plot at the pointer's X, as the cursor readout reads it.
        for &i in &spec.members {
            let t = &traces[i];
            if t.order == XOrder::Unordered {
                continue;
            }
            if let Some(value) = interpolate(&t.xs, &t.ys, point.x).filter(|v| v.is_finite()) {
                rows.push(ReadoutRow {
                    name: t.name.clone(),
                    value: format_engineering(value, t.unit.symbol()),
                    color: Some(palette::color(t.color, dark_mode)),
                });
            }
        }
        paint_pointer_box(ui, *transform.frame(), pointer, &rows);
    }
    if response.response.double_clicked() {
        view.reset_right_views();
    }
    if frame.stacked {
        if response.response.clicked() {
            view.selected_plot = Some(spec.key);
        }
        super::plot_names::show(ui, view, spec.key, &transform);
    }
    view.handle_cursor_input(ui, &response.response, transform, pointer_coord, spec.key);
    axis_gestures(ui, view, spec, id, widget, transform);
    transform
}

/// Brings the X range of a logarithmic axis back within the powers of ten that exist. Zooming out
/// further would show values that are 0 or infinite, and a grid and labels that mean nothing.
fn keep_log_range(view: &mut PlotView, transform: &PlotTransform) {
    let bounds = transform.bounds();
    let (lo, hi) = (bounds.min()[0], bounds.max()[0]);
    if lo < -LIMIT || hi > LIMIT {
        let (lo, hi) = (lo.max(-LIMIT), hi.min(LIMIT));
        if lo < hi {
            view.zoom_x(lo, hi);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn tick(value: f64, step_size: f64) -> String {
        plain_tick(GridMark { value, step_size }, &(0.0..=1.0))
    }

    #[test]
    fn ordinary_ticks_keep_plain_decimals() {
        assert_eq!(tick(0.25, 0.01), "0.25");
        assert_eq!(tick(1.8, 0.1), "1.8");
        assert_eq!(tick(200.0, 100.0), "200");
    }

    #[test]
    fn huge_and_tiny_ticks_are_not_long_runs_of_digits() {
        assert_eq!(tick(6e19, 1e19), "6e19");
        assert_eq!(tick(2e6, 1e6), "2 M");
        assert_eq!(tick(3e-9, 1e-9), "3 n");
        assert_eq!(tick(1e-25, 1e19), "0");
    }
}
