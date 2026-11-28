//! Drawing the plot: traces, axes and cursor lines.

use eframe::egui::{
    Align2, Color32, Id, Pos2, Rect, Response, Sense, TextStyle, Ui, Vec2b, pos2, vec2,
};
use egui_plot::{
    AxisHints, CoordinatesFormatter, Corner, HLine, HPlacement, Legend, Line, Plot, PlotPoint,
    PlotPoints, PlotTransform, Points, VLine,
};
use rigelspice_core::measure::AxisScale;
use rigelspice_core::signal::unit::Unit;
use rigelspice_core::sim::{AnalysisKind, PlotData, Quantity};
use rigelspice_core::units::format_engineering;

use super::axes::{
    AxisAssignment, AxisMap, RightView, YCursor, drag_zoom, scroll_zoom, zoomed_range,
};
use super::traces::{Trace, TraceCache, TraceLines, axis_scale};
use super::view::{Layout, Pane, PlotView};

/// Trace colors, assigned by the position of a vector in its plot.
pub(super) const COLORS: [Color32; 8] = [
    Color32::from_rgb(80, 200, 120),
    Color32::from_rgb(240, 200, 60),
    Color32::from_rgb(90, 160, 255),
    Color32::from_rgb(240, 90, 90),
    Color32::from_rgb(200, 120, 255),
    Color32::from_rgb(60, 220, 220),
    Color32::from_rgb(255, 150, 60),
    Color32::from_rgb(200, 200, 200),
];

/// The label of the X axis. A DC sweep is named after `source`, what its `.dc` line sweeps,
/// rather than after ngspice's internal name such as `v-sweep`.
fn x_label(plot: &PlotData, source: Option<&str>) -> String {
    if plot.analysis == AnalysisKind::DcSweep
        && let Some(label) = sweep_label(plot, source)
    {
        return label;
    }
    match plot.scale.quantity {
        Quantity::Time => "time (s)".to_owned(),
        Quantity::Frequency => "frequency (Hz)".to_owned(),
        _ => format!("{} ({})", plot.scale.name, plot.scale.quantity.unit()),
    }
}

/// The label of a sweep axis, for the kinds of sweep that ngspice has.
fn sweep_label(plot: &PlotData, source: Option<&str>) -> Option<String> {
    let (kind, unit) = match (&plot.scale.quantity, plot.scale.name.as_str()) {
        (Quantity::Voltage, _) => ("Voltage", "V"),
        (Quantity::Current, _) => ("Current", "A"),
        (_, "res-sweep") => ("Resistance", "Ω"),
        (_, "temp-sweep") => ("Temperature", "°C"),
        _ => return None,
    };
    // A source or resistor by its designator; the temperature has no name of its own.
    let subject = source
        .filter(|s| !s.eq_ignore_ascii_case("temp"))
        .map_or_else(
            || kind.to_owned(),
            |name| {
                let mut letters = name.chars();
                letters.next().map_or_else(String::new, |first| {
                    first.to_uppercase().chain(letters).collect()
                })
            },
        );
    Some(format!("{subject} sweep ({unit})"))
}

/// Width of a trace in points: 1.5 points, but never under two physical pixels, below which the
/// brightness of a steep line varies with where it falls on the pixel grid.
fn trace_width(pixels_per_point: f32) -> f32 {
    1.5f32.max(2.0 / pixels_per_point)
}

/// Samples closer than this on screen, in points, are not marked (spec 003, FR-005).
const MARKER_SPACING: f32 = 8.0;
/// Radius of a sample marker in points.
const MARKER_RADIUS: f32 = 2.5;

/// Pixel columns across a plot of `width` points: its drawing follows the screen's physical
/// pixels (spec 003, FR-004).
fn pixel_columns(width: f32, pixels_per_point: f32) -> usize {
    (width * pixels_per_point).ceil().max(1.0) as usize
}

/// Which of the samples at these screen positions get a marker: those at least
/// [`MARKER_SPACING`] away from both neighbors, or from the only one at an end.
fn marked_samples(positions: &[Pos2]) -> Vec<usize> {
    let apart = |a: usize, b: usize| positions[a].distance(positions[b]) >= MARKER_SPACING;
    (0..positions.len())
        .filter(|&i| {
            positions[i].is_finite()
                && (i == 0 || apart(i - 1, i))
                && (i + 1 == positions.len() || apart(i, i + 1))
        })
        .collect()
}

/// The samples of a trace to mark on a plot seen through `transform`, in plot coordinates: none
/// while more than `limit` of them are in view, which also bounds the work of finding them.
fn markers(
    trace: &Trace,
    map: Option<AxisMap>,
    transform: &PlotTransform,
    limit: usize,
) -> Vec<[f64; 2]> {
    let bounds = transform.bounds();
    let (lo, hi) = (bounds.min()[0], bounds.max()[0]);
    // Per run, the samples in view.
    let in_view: Vec<_> = trace
        .runs
        .iter()
        .map(|run| {
            let xs = &trace.xs[run.clone()];
            let first = run.start + xs.partition_point(|&x| x < lo);
            let end = run.start + xs.partition_point(|&x| x <= hi);
            (run.clone(), first..end)
        })
        .collect();
    if in_view.iter().map(|(_, view)| view.len()).sum::<usize>() > limit {
        return Vec::new();
    }
    let mut out = Vec::new();
    for (run, view) in in_view {
        // One more sample on each side, so that those at the edges know their neighbors.
        let first = view.start.saturating_sub(1).max(run.start);
        let end = (view.end + 1).min(run.end);
        let points: Vec<[f64; 2]> = (first..end)
            .map(|i| {
                let y = map.map_or(trace.ys[i], |m| m.to_primary(trace.ys[i]));
                [trace.xs[i], y]
            })
            .collect();
        let positions: Vec<Pos2> = points
            .iter()
            .map(|p| transform.position_from_point(&PlotPoint::new(p[0], p[1])))
            .collect();
        out.extend(
            marked_samples(&positions)
                .into_iter()
                .filter(|i| view.contains(&(first + i)))
                .map(|i| points[i]),
        );
    }
    out
}

/// The values under the pointer at a plot coordinate: X, and the value on each vertical axis
/// (spec 003, FR-011).
fn pointer_readout(
    point: &PlotPoint,
    visible_y: std::ops::RangeInclusive<f64>,
    x_unit: &str,
    scale: AxisScale,
    axes: &AxisAssignment,
) -> String {
    let mut text = format!(
        "x  {}\ny  {}",
        format_engineering(scale.to_real(point.x), x_unit),
        format_engineering(point.y, axes.left.symbol()),
    );
    if let Some(map) = axes.map {
        let right = format_engineering(
            map.tick_value(point.y, &visible_y),
            axes.right_unit().symbol(),
        );
        text.push_str(&format!("\ny right  {right}"));
    }
    text
}

/// Names the cursor lines at the edges of the plot (spec 003, FR-008). The names are painted over
/// the plot rather than added to it, so that they neither enter the legend nor change its
/// automatic bounds.
fn paint_cursor_labels(
    ui: &Ui,
    transform: &PlotTransform,
    x_cursors: [Option<f64>; 2],
    y_cursors: [Option<YCursor>; 2],
) {
    let frame = *transform.frame();
    let painter = ui.painter().with_clip_rect(frame);
    let font = TextStyle::Monospace.resolve(ui.style());
    let color = ui.visuals().strong_text_color();
    let background = ui.visuals().extreme_bg_color.gamma_multiply(0.8);
    let label = |text: String, position: Pos2, anchor: Align2| {
        let galley = painter.layout_no_wrap(text, font.clone(), color);
        let mut rect = anchor.anchor_size(position, galley.size());
        // A cursor at the very edge of the plot keeps its whole name visible.
        let inward = vec2(
            (frame.left() - rect.left()).max(0.0) - (rect.right() - frame.right()).max(0.0),
            (frame.top() - rect.top()).max(0.0) - (rect.bottom() - frame.bottom()).max(0.0),
        );
        rect = rect.translate(inward);
        painter.rect_filled(rect.expand(2.0), 2.0, background);
        painter.galley(rect.min, galley, color);
    };
    // The second name of each pair is set off, so that close cursors stay readable.
    for (i, x) in x_cursors.iter().enumerate() {
        if let Some(x) = x {
            let at = transform.position_from_point_x(*x);
            if frame.x_range().contains(at) {
                let position = pos2(at, frame.top() + 3.0 + 16.0 * i as f32);
                label(format!("X{}", i + 1), position, Align2::CENTER_TOP);
            }
        }
    }
    for (i, cursor) in y_cursors.iter().enumerate() {
        if let Some(c) = cursor {
            let at = transform.position_from_point_y(c.y);
            if frame.y_range().contains(at) {
                let position = pos2(frame.left() + 4.0 + 24.0 * i as f32, at);
                label(format!("Y{}", i + 1), position, Align2::LEFT_CENTER);
            }
        }
    }
}

/// Where a plot is on screen and what it shows: when this changes, so does what to draw.
fn placement(transform: PlotTransform) -> (Rect, [f64; 2], [f64; 2]) {
    let bounds = transform.bounds();
    (*transform.frame(), bounds.min(), bounds.max())
}

/// Height that the X axis adds to the lowest of stacked plots, and the least height of a plot.
const X_AXIS_HEIGHT: f32 = 34.0;
const MIN_PANE_HEIGHT: f32 = 50.0;
/// Width of the Y axis of stacked plots, so that their plot areas line up: room for the longest
/// label in engineering notation, such as `-999.9 µ`.
const STACKED_AXIS_WIDTH: f32 = 76.0;

/// What one plot of the pane shows.
struct PaneSpec {
    /// Unit of its left axis.
    unit: Unit,
    /// Its axes: stacked plots have a left one only.
    axes: AxisAssignment,
    /// The traces it draws, as indices into the cache.
    members: Vec<usize>,
}

/// The plots to draw, from top to bottom.
fn pane_specs(view: &PlotView, cache: &TraceCache) -> Vec<PaneSpec> {
    let units = view.pane_units(&cache.traces);
    if view.layout == Layout::Combined || units.is_empty() {
        let axes = cache.axes.clone().viewed(view.right_view);
        return vec![PaneSpec {
            unit: axes.left,
            axes,
            members: (0..cache.traces.len()).collect(),
        }];
    }
    units
        .into_iter()
        .map(|unit| PaneSpec {
            unit,
            axes: AxisAssignment {
                left: unit,
                ..AxisAssignment::default()
            },
            members: (0..cache.traces.len())
                .filter(|&i| cache.traces[i].unit == unit)
                .collect(),
        })
        .collect()
}

/// What this frame asks of one plot.
struct PaneFrame {
    /// Show all data again.
    reset: bool,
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
        view.right_view = RightView::default();
    }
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
    // The plots share the height; the lowest one is taller by its X axis.
    let axis = if stacked { X_AXIS_HEIGHT } else { 0.0 };
    let spacing = ui.spacing().item_spacing.y * (count - 1.0);
    let each = ((height - spacing - axis) / count).max(MIN_PANE_HEIGHT);
    let mut panes = Vec::with_capacity(specs.len());
    let mut moved = previous.len() != specs.len();
    for (k, spec) in specs.iter().enumerate() {
        let lowest = k + 1 == specs.len();
        let last = previous.iter().find(|p| p.unit == spec.unit);
        let frame = PaneFrame {
            reset,
            zoom,
            y: y_request
                .filter(|(unit, _)| *unit == spec.unit)
                .map(|(_, y)| y),
            previous: last.map(|p| p.transform),
            columns,
            stacked,
            lowest,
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
            transform,
        });
    }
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
    let scale = axis_scale(plot);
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
    let id = if frame.stacked {
        Id::unique(("results_plot", y_unit))
    } else {
        Id::unique("results_plot")
    };
    let mut plot_widget = Plot::new("results_plot")
        .id(id)
        .legend(Legend::default())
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
            .y_axis_min_width(STACKED_AXIS_WIDTH);
    }
    // Automatic bounds must cover every sample, not only the points reduced for the last view:
    // those follow from the bounds, and the two would otherwise shrink each other.
    for (lo, hi) in traces.iter().filter_map(Trace::x_extent) {
        plot_widget = plot_widget.include_x(lo).include_x(hi);
    }
    let (axes, x_unit) = (spec.axes.clone(), plot.scale.quantity.unit());
    plot_widget = plot_widget.coordinates_formatter(
        Corner::LeftBottom,
        CoordinatesFormatter::new(move |point, bounds| {
            let visible = bounds.min()[1]..=bounds.max()[1];
            pointer_readout(point, visible, x_unit, scale, &axes)
        }),
    );
    plot_widget = match secondary.zip(right_label) {
        None => plot_widget.y_axis_label(y_label),
        Some((map, label)) => plot_widget.custom_y_axes(vec![
            AxisHints::new_y().label(y_label),
            AxisHints::new_y()
                .label(label)
                .placement(HPlacement::Right)
                .min_thickness(72.0)
                .formatter(move |mark, range| {
                    format_engineering(map.tick_value(mark.value, range), "")
                }),
        ]),
    };
    if scale == AxisScale::Log10 {
        plot_widget = plot_widget
            .x_axis_formatter(|mark, _| format_engineering(10f64.powf(mark.value), "Hz"));
    }
    let cursors_x = view.x_positions();
    // Only the cursors of this plot.
    let cursors_y = view.y_cursors.map(|c| c.filter(|c| c.pane == y_unit));
    let plotted: Vec<(String, TraceLines, Vec<[f64; 2]>, Color32)> = lines
        .into_iter()
        .map(|(i, mut lines)| {
            let t = &traces[i];
            let color = plot
                .vectors
                .iter()
                .position(|v| t.name.starts_with(&v.name))
                .map_or(COLORS[i % COLORS.len()], |k| COLORS[k % COLORS.len()]);
            let mut name = t.name.clone();
            let map = secondary.filter(|_| t.unit != y_unit);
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
    // The area the widget is about to take, axes included.
    let widget = Rect::from_min_size(ui.cursor().min, vec2(frame.width, frame.height));
    let (reset, zoom, y) = (frame.reset, frame.zoom, frame.y);
    let response = plot_widget.show(ui, move |pui| {
        if reset {
            pui.set_auto_bounds(true);
        }
        if let Some((lo, hi)) = zoom {
            pui.set_plot_bounds_x(lo..=hi);
        }
        if let Some((lo, hi)) = y {
            pui.set_plot_bounds_y(lo..=hi);
        }
        for (name, lines, marked, color) in plotted {
            // One line per run, all under the same name and so one legend entry.
            for points in lines {
                // No band: for dense data the library would otherwise fill one-point-wide
                // buckets instead of stroking the line, which breaks steep edges into bright
                // dashes and draws noise away from its samples (spec 003, research R1).
                pui.line(
                    Line::new(name.clone(), PlotPoints::new(points))
                        .color(color)
                        .width(width)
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
                        .allow_hover(false),
                );
            }
        }
        let cursor_color = Color32::from_rgb(255, 255, 255).gamma_multiply(0.8);
        // Without names: they are painted by paint_cursor_labels, outside the legend.
        for x in cursors_x.into_iter().flatten() {
            pui.add(VLine::new("", x).color(cursor_color).allow_hover(false));
        }
        for c in cursors_y.into_iter().flatten() {
            pui.add(HLine::new("", c.y).color(cursor_color).allow_hover(false));
        }
        (pui.pointer_coordinate(), pui.plot_bounds())
    });
    let (pointer_coord, _) = response.inner;
    let transform = response.transform;
    paint_cursor_labels(ui, &transform, cursors_x, cursors_y);
    if response.response.double_clicked() {
        view.right_view = RightView::default();
    }
    view.handle_cursor_input(ui, &response.response, transform, pointer_coord, y_unit);
    axis_gestures(ui, view, spec, id, widget, transform);
    transform
}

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
fn axis_gestures(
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
        view.y_request = Some((spec.unit, zoomed_range(y_bounds, factor, pivot)));
        // The right signals are drawn in left coordinates: move them against the zoom, so that
        // they stay where they are on the screen.
        if spec.axes.map.is_some() {
            view.right_view = view.right_view.zoomed(1.0 / factor, pivot);
        }
        ui.ctx().request_repaint();
    }
    if spec.axes.map.is_some() {
        let right = Rect::from_x_y_ranges(area.right()..=widget.right(), area.y_range());
        let response = ui.interact(right, id.with("right_axis"), Sense::drag());
        if let Some((factor, at)) = gesture(ui, &response) {
            let pivot = transform.value_from_position(at).y;
            view.right_view = view.right_view.zoomed(factor, pivot);
            // Keep the left axis from following the moved signals.
            view.y_request = Some((spec.unit, y_bounds));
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

#[cfg(test)]
mod tests {
    use eframe::egui::pos2;
    use rigelspice_core::sim::{Vector, VectorData};

    use super::*;

    fn at(xs: &[f32]) -> Vec<Pos2> {
        xs.iter().map(|&x| pos2(x, 0.0)).collect()
    }

    #[test]
    fn samples_are_marked_when_both_neighbors_are_far_enough() {
        assert_eq!(marked_samples(&at(&[0.0, 8.0, 16.0, 24.0])), [0, 1, 2, 3]);
        assert!(marked_samples(&at(&[0.0, 7.9, 15.8])).is_empty());
        // Uneven spacing: only the samples with room on both sides are marked; an end sample
        // has one neighbor.
        assert_eq!(
            marked_samples(&at(&[0.0, 20.0, 40.0, 41.0, 42.0, 60.0, 80.0])),
            [0, 1, 5, 6]
        );
    }

    #[test]
    fn distance_is_measured_on_screen_in_both_directions() {
        // 6 across and 6 up is more than 8 points apart.
        let steep = [pos2(0.0, 0.0), pos2(6.0, 6.0), pos2(12.0, 0.0)];
        assert_eq!(marked_samples(&steep), [0, 1, 2]);
    }

    #[test]
    fn a_lone_sample_is_marked_and_missing_positions_are_not() {
        assert!(marked_samples(&[]).is_empty());
        assert_eq!(marked_samples(&at(&[3.0])), [0]);
        assert_eq!(marked_samples(&at(&[0.0, f32::NAN, 40.0, 80.0])), [3]);
    }

    /// A DC sweep result whose X vector has this name and quantity.
    fn swept(name: &str, quantity: Quantity) -> PlotData {
        PlotData {
            name: "DC transfer characteristic".into(),
            analysis: AnalysisKind::DcSweep,
            scale: Vector {
                name: name.into(),
                quantity,
                data: VectorData::Real(vec![0.0, 1.0]),
            },
            vectors: Vec::new(),
        }
    }

    #[test]
    fn a_sweep_axis_is_named_after_what_is_swept() {
        // The names are those of ngspice-47.
        let volts = swept("v(v-sweep)", Quantity::Voltage);
        assert_eq!(x_label(&volts, Some("v1")), "V1 sweep (V)");
        assert_eq!(x_label(&volts, None), "Voltage sweep (V)");
        let amperes = swept("i(i-sweep)", Quantity::Current);
        assert_eq!(x_label(&amperes, Some("I2")), "I2 sweep (A)");
        assert_eq!(x_label(&amperes, None), "Current sweep (A)");
        let ohms = swept("res-sweep", Quantity::Other("res-sweep".into()));
        assert_eq!(x_label(&ohms, Some("r1")), "R1 sweep (Ω)");
        assert_eq!(x_label(&ohms, None), "Resistance sweep (Ω)");
        let degrees = swept("temp-sweep", Quantity::Other("temp-sweep".into()));
        assert_eq!(x_label(&degrees, Some("temp")), "Temperature sweep (°C)");
        assert_eq!(x_label(&degrees, None), "Temperature sweep (°C)");
    }

    #[test]
    fn other_axes_keep_their_labels() {
        let time = PlotData {
            analysis: AnalysisKind::Transient,
            ..swept("time", Quantity::Time)
        };
        assert_eq!(x_label(&time, None), "time (s)");
        // A sweep of a kind that is not known keeps ngspice's name.
        let odd = swept("odd-sweep", Quantity::Other("odd".into()));
        assert_eq!(x_label(&odd, None), "odd-sweep ()");
    }
}
