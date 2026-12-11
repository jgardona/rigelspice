//! The texts drawn on and beside the plot: the X axis label and the pointer readout. The cursor
//! marks are in `cursor_marks`.

use eframe::egui::text::{LayoutJob, TextFormat};
use eframe::egui::{Color32, Pos2, Rect, StrokeKind, TextStyle, Ui, Vec2, pos2};
use egui_plot::PlotPoint;
use rigelspice_core::measure::AxisScale;
use rigelspice_core::sim::{AnalysisKind, PlotData, Quantity};
use rigelspice_core::units::format_engineering;

use super::axes::AxisAssignment;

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

/// One row of the pointer box: a name, such as `x` or a signal, and its value.
#[derive(Clone, Debug, PartialEq)]
pub(super) struct ReadoutRow {
    /// What the value is of.
    pub name: String,
    /// The value with its unit.
    pub value: String,
    /// The color of the name: a signal's trace color, or none for the axes.
    pub color: Option<Color32>,
}

impl ReadoutRow {
    fn axis(name: &str, value: String) -> Self {
        Self {
            name: name.to_owned(),
            value,
            color: None,
        }
    }
}

/// The values under the pointer at a plot coordinate: X, and the value on each vertical axis
/// (spec 003, FR-011). The signals' values at that X follow them in the box (spec 027).
pub(super) fn pointer_readout(
    point: &PlotPoint,
    visible_y: std::ops::RangeInclusive<f64>,
    x_unit: &str,
    scale: AxisScale,
    axes: &AxisAssignment,
) -> Vec<ReadoutRow> {
    let mut rows = vec![
        ReadoutRow::axis("x", format_engineering(scale.to_real(point.x), x_unit)),
        ReadoutRow::axis("y", format_engineering(point.y, axes.left.symbol())),
    ];
    if let Some(map) = axes.map {
        let right = format_engineering(
            map.tick_value(point.y, &visible_y),
            axes.right_unit().symbol(),
        );
        rows.push(ReadoutRow::axis("y right", right));
    }
    rows
}

/// How far the pointer box keeps from the pointer.
const BOX_OFFSET: f32 = 12.0;
/// The room between the text of the pointer box and its border.
const BOX_PADDING: f32 = 5.0;

/// Where a pointer box of `size` goes for a pointer at `pointer`: below and to the right of it,
/// on the other side where the plot would cut it, and never outside the plot.
pub(super) fn pointer_box_rect(frame: Rect, pointer: Pos2, size: Vec2) -> Rect {
    let x = if pointer.x + BOX_OFFSET + size.x <= frame.right() {
        pointer.x + BOX_OFFSET
    } else {
        pointer.x - BOX_OFFSET - size.x
    };
    let y = if pointer.y + BOX_OFFSET + size.y <= frame.bottom() {
        pointer.y + BOX_OFFSET
    } else {
        pointer.y - BOX_OFFSET - size.y
    };
    let x = x.clamp(frame.left(), (frame.right() - size.x).max(frame.left()));
    let y = y.clamp(frame.top(), (frame.bottom() - size.y).max(frame.top()));
    Rect::from_min_size(pos2(x, y), size)
}

/// Paints the values under the pointer in a box beside it, over the plot (spec 027): the names in
/// one column, a signal's in its trace color, and the values aligned in the next.
pub(super) fn paint_pointer_box(ui: &Ui, frame: Rect, pointer: Pos2, rows: &[ReadoutRow]) {
    if rows.is_empty() || !frame.contains(pointer) {
        return;
    }
    let font = TextStyle::Monospace.resolve(ui.style());
    let visuals = ui.visuals();
    let (dim, strong) = (visuals.weak_text_color(), visuals.strong_text_color());
    let width = rows
        .iter()
        .map(|r| r.name.chars().count())
        .max()
        .unwrap_or(0);
    let mut job = LayoutJob::default();
    for (i, row) in rows.iter().enumerate() {
        let format = |color| TextFormat::simple(font.clone(), color);
        let pad = width - row.name.chars().count();
        let name = format!("{}{}  ", row.name, " ".repeat(pad));
        job.append(&name, 0.0, format(row.color.unwrap_or(dim)));
        let end = if i + 1 < rows.len() { "\n" } else { "" };
        job.append(&format!("{}{end}", row.value), 0.0, format(strong));
    }
    let painter = ui.painter().with_clip_rect(frame);
    let galley = painter.layout_job(job);
    let size = galley.size() + Vec2::splat(2.0 * BOX_PADDING);
    let rect = pointer_box_rect(frame, pointer, size);
    painter.rect(
        rect,
        3.0,
        visuals.extreme_bg_color,
        visuals.widgets.noninteractive.bg_stroke,
        StrokeKind::Inside,
    );
    painter.galley(rect.min + Vec2::splat(BOX_PADDING), galley, strong);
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

    fn plot_frame() -> Rect {
        Rect::from_min_max(pos2(0.0, 0.0), pos2(400.0, 300.0))
    }

    #[test]
    fn the_pointer_box_sits_below_right_of_the_pointer() {
        let rect = pointer_box_rect(plot_frame(), pos2(100.0, 100.0), Vec2::new(80.0, 40.0));
        assert_eq!(rect.min, pos2(112.0, 112.0));
    }

    #[test]
    fn the_pointer_box_flips_at_the_right_and_bottom_edges() {
        let rect = pointer_box_rect(plot_frame(), pos2(380.0, 290.0), Vec2::new(80.0, 40.0));
        assert_eq!(rect.max, pos2(368.0, 278.0));
    }

    #[test]
    fn the_pointer_box_stays_inside_a_small_plot() {
        let frame = Rect::from_min_max(pos2(0.0, 0.0), pos2(100.0, 50.0));
        let rect = pointer_box_rect(frame, pos2(50.0, 25.0), Vec2::new(80.0, 40.0));
        assert!(frame.contains_rect(rect), "{rect:?}");
    }
}
