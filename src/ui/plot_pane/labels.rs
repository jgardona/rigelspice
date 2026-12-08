//! The texts drawn on and beside the plot: the X axis label, the pointer readout and the names of
//! the cursors.

use std::sync::Arc;

use eframe::egui::{Align2, Color32, Galley, Pos2, Stroke, TextStyle, Ui, pos2, vec2};
use egui_plot::{PlotPoint, PlotTransform};
use rigelspice_core::measure::AxisScale;
use rigelspice_core::sim::{AnalysisKind, PlotData, Quantity};
use rigelspice_core::units::format_engineering;

use super::axes::{AxisAssignment, YCursor};

/// The label of the X axis. A DC sweep is named after `source`, what its `.dc` line sweeps,
/// rather than after ngspice's internal name such as `v-sweep`.
pub(super) fn x_label(plot: &PlotData, source: Option<&str>) -> String {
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

/// The values under the pointer at a plot coordinate: X, and the value on each vertical axis
/// (spec 003, FR-011).
pub(super) fn pointer_readout(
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

/// Draws the cursor lines over the plot: a vertical line at each X position and a horizontal one at
/// each Y position that lies inside it.
///
/// The lines are painted rather than added to the plot as items, because an item takes part in the
/// automatic bounds of the plot: a vertical line would stretch the X range and a horizontal one the
/// Y range, and a cursor placed at the edge of a signal would move the view away from it (spec
/// 026, FR-012, research R1).
pub(super) fn paint_cursor_lines(
    ui: &Ui,
    transform: &PlotTransform,
    x_cursors: [Option<f64>; 2],
    y_cursors: [Option<f64>; 2],
    color: Color32,
) {
    let frame = *transform.frame();
    let painter = ui.painter().with_clip_rect(frame);
    let stroke = Stroke::new(1.0, color);
    for x in x_cursors.into_iter().flatten() {
        let at = transform.position_from_point_x(x);
        if frame.x_range().contains(at) {
            painter.vline(at, frame.y_range(), stroke);
        }
    }
    for y in y_cursors.into_iter().flatten() {
        let at = transform.position_from_point_y(y);
        if frame.y_range().contains(at) {
            painter.hline(frame.x_range(), at, stroke);
        }
    }
}

/// Names the cursor lines at the edges of the plot (spec 003, FR-008). The names are painted over
/// the plot rather than added to it, so that they neither enter the legend nor change its
/// automatic bounds.
pub(super) fn paint_cursor_labels(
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
    let layout = |text: String| painter.layout_no_wrap(text, font.clone(), color);
    let label = |galley: Arc<Galley>, position: Pos2, anchor: Align2| {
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
    // The second name of each pair is set off by the size of a name, so that close cursors stay
    // readable.
    for (i, x) in x_cursors.iter().enumerate() {
        if let Some(x) = x {
            let at = transform.position_from_point_x(*x);
            if frame.x_range().contains(at) {
                let name = layout(format!("X{}", i + 1));
                let down = (name.size().y + 2.0) * i as f32;
                label(name, pos2(at, frame.top() + 3.0 + down), Align2::CENTER_TOP);
            }
        }
    }
    for (i, cursor) in y_cursors.iter().enumerate() {
        if let Some(c) = cursor {
            let at = transform.position_from_point_y(c.y);
            if frame.y_range().contains(at) {
                let name = layout(format!("Y{}", i + 1));
                let across = (name.size().x + 6.0) * i as f32;
                label(
                    name,
                    pos2(frame.left() + 4.0 + across, at),
                    Align2::LEFT_CENTER,
                );
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use rigelspice_core::sim::{Vector, VectorData};

    use super::*;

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
