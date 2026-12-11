//! The oscilloscope-style plot pane with X and Y cursors (FR-034 to FR-040).
//!
//! [`show`] lays out the header, the plot and the readout. The state is [`PlotView`]; building the
//! traces, assigning the Y axes, drawing and the cursors each have their own module.

mod ac;
mod axes;
mod cursor_controls;
mod cursor_marks;
mod cursors;
mod draw;
mod export;
mod gestures;
mod hover;
mod labels;
mod log_grid;
mod markers;
mod math;
mod math_dialog;
mod measure_panel;
mod measurements;
mod palette;
mod placement;
mod signal_list;
mod spectrum_plot;
mod spectrum_view;
mod traces;
mod view;

#[cfg(test)]
mod fixtures;

use eframe::egui::{self, RichText, TextStyle, Ui};
use rigelspice_core::signal::unlabeled::HiddenSignals;
use rigelspice_core::sim::{AnalysisKind, PlotData, ResultSet, VectorData};
use rigelspice_core::units::format_engineering;

pub use ac::AcMode;
pub use axes::{
    AxisAssignment, AxisMap, Placement, PlotBuild, PlotKey, PlotSlot, RightView, Side, YCursor,
    secondary_axis,
};
pub use cursors::{Attach, Snap, XCursor};
pub use export::{ExportRequest, Table, write_png};
pub use math::MathSignal;
pub use math_dialog::MathDialog;
pub use measurements::MeasuredSignal;
pub use spectrum_view::SpectrumView;
pub use traces::{OVERVIEW_THRESHOLD, PlotX, Trace, TraceCache, axis_scale, plot_x};
pub use view::{Layout, Mode, Pane, PlotView};

use cursors::{CursorRef, cursor_button};
use draw::draw_plot;
use measurements::Measurements;

/// Whether the spectrum is on show: it is chosen, and the result is a transient one.
fn shows_spectrum(view: &PlotView, plot: &PlotData) -> bool {
    view.mode == Mode::Spectrum && plot.analysis == AnalysisKind::Transient
}

/// Room in points that the plot keeps beside two readout columns.
const MIN_PLOT: f32 = 400.0;

/// Shows the plot pane.
pub fn show(ui: &mut Ui, results: Option<&ResultSet>, view: &mut PlotView) {
    let Some(results) = results.filter(|r| !r.plots.is_empty()) else {
        ui.centered_and_justified(|ui| {
            ui.label("Run a simulation to see results.");
        });
        return;
    };
    if view.plot_index >= results.plots.len() {
        view.plot_index = 0;
    }

    // Header.
    ui.horizontal_wrapped(|ui| {
        if results.plots.len() > 1 {
            egui::ComboBox::from_id_salt("plot_select")
                .selected_text(&results.plots[view.plot_index].name)
                .show_ui(ui, |ui| {
                    for (i, p) in results.plots.iter().enumerate() {
                        if ui
                            .selectable_value(&mut view.plot_index, i, &p.name)
                            .changed()
                        {
                            view.reset = true;
                            view.last_x_range = None;
                        }
                    }
                });
        }
        let plot = &results.plots[view.plot_index];
        if is_operating_point(plot) {
            // A single point per signal: no signal selection, view or cursors (FR-036).
            return;
        }
        signal_list::button(ui, view, plot);
        if ui.button("Math…").clicked() {
            view.math_dialog = Some(MathDialog::default());
        }
        if plot.analysis.is_frequency_domain() {
            ac::selector(ui, view);
        }
        if plot.analysis == AnalysisKind::Spectrum {
            let mut log = view.log_frequency;
            if ui
                .checkbox(&mut log, "Log X")
                .on_hover_text("Logarithmic frequency axis; clear it for a linear one")
                .changed()
            {
                view.set_log_frequency(log);
            }
        }
        if plot.analysis == AnalysisKind::Transient {
            let mut spectrum = view.mode == Mode::Spectrum;
            if ui.toggle_value(&mut spectrum, "Spectrum").changed() {
                view.mode = if spectrum {
                    Mode::Spectrum
                } else {
                    Mode::Waveform
                };
            }
        }
        // The AC view list is spaced like the buttons beside it, so no line sets it apart.
        if !plot.analysis.is_frequency_domain() {
            ui.separator();
        }
        if shows_spectrum(view, plot) {
            // The controls of the waveform view do not apply to a spectrum.
            spectrum_view::header(ui, view);
            export::menu(ui, view, false);
            return;
        }
        if ui.button("Reset view").clicked() {
            view.reset = true;
            view.last_x_range = None;
        }
        if ui.button("Clear cursors").clicked() {
            view.x_cursors = [None, None];
            view.y_cursors = [None; 2];
        }
        if let Some(t) = view.last_transform {
            let b = t.bounds();
            let cx = (b.min()[0] + b.max()[0]) / 2.0;
            let cy = (b.min()[1] + b.max()[1]) / 2.0;
            let w = b.max()[0] - b.min()[0];
            let h = b.max()[1] - b.min()[1];
            for (i, label, offset, hover) in [
                (0, "X1", -1.0, "Add or remove X cursor 1 (key 1 places it)"),
                (1, "X2", 1.0, "Add or remove X cursor 2 (key 2 places it)"),
            ] {
                let placed = view.x_cursors[i].is_some();
                if cursor_button(ui, label, placed, hover) {
                    if placed {
                        view.remove_cursor(CursorRef::X(i));
                    } else {
                        view.place_x(i, cx + offset * w / 6.0);
                    }
                }
            }
            for (i, label, offset, hover) in [
                (
                    0,
                    "Y1",
                    -1.0,
                    "Add or remove Y cursor 1 (Shift+1 places it)",
                ),
                (1, "Y2", 1.0, "Add or remove Y cursor 2 (Shift+2 places it)"),
            ] {
                let placed = view.y_cursors[i].is_some();
                if cursor_button(ui, label, placed, hover) {
                    if placed {
                        view.remove_cursor(CursorRef::Y(i));
                    } else {
                        view.place_y(i, cy + offset * h / 6.0);
                    }
                }
            }
        }
        ui.menu_button("View", |ui| {
            let mut stacked = view.layout == Layout::Stacked;
            if ui.checkbox(&mut stacked, "Stacked plots").changed() {
                view.set_layout(if stacked {
                    Layout::Stacked
                } else {
                    Layout::Combined
                });
            }
            ui.checkbox(&mut view.markers, "Sample markers");
        });
        measure_panel::menu(ui, view, plot);
        export::menu(ui, view, true);
    });

    let plot = &results.plots[view.plot_index];
    if is_operating_point(plot) {
        show_operating_point(ui, plot, view);
        return;
    }
    math_dialog::show(ui, view, plot);
    let cache = view.cached_traces(plot);
    let traces = &cache.traces;
    if shows_spectrum(view, plot) {
        spectrum_view::show(ui, view, plot, &cache);
        return;
    }
    // The layout decides which plots there are, and may have changed since the traces were built.
    let y_cursors = view.y_cursors;
    view.retain_y_cursors(traces, &cache.plots);
    // The header is drawn already: another frame brings its buttons up to date.
    if view.y_cursors != y_cursors {
        ui.ctx().request_repaint();
    }
    let readout = view.readout(plot, traces);
    let blocks = view.measurements(plot, &cache);
    // The lines of the measurement section, to size it. A heading spans both of its columns, so
    // it counts as a line without a value.
    let rows: Vec<(String, String)> = blocks.iter().flat_map(|b| b.rows.clone()).collect();
    let headings: Vec<(String, String)> = blocks
        .iter()
        .map(|b| (b.heading.clone(), String::new()))
        .collect();
    let measured_lines = rows.len() + headings.len();
    let has_both = !readout.is_empty() && !blocks.is_empty();
    let digit = digit_width(ui);
    let widths = [
        readout_width(&readout, digit).max(cursor_controls::width(view)),
        readout_width(&rows, digit).max(readout_width(&headings, digit)),
    ];
    // Cursors and measurements get a column each when the plot keeps enough room, so that
    // neither pushes the other out of sight.
    let two_columns = has_both && ui.available_width() - widths[0] - widths[1] - 16.0 >= MIN_PLOT;
    let area_width = if blocks.is_empty() {
        widths[0]
    } else if readout.is_empty() {
        widths[1]
    } else {
        widths[0].max(widths[1])
    };
    let any = !readout.is_empty() || !blocks.is_empty();
    // Beside the plot whenever the plot keeps enough room: below it there are only a few lines.
    let side_by_side = two_columns || (any && ui.available_width() - area_width - 8.0 >= MIN_PLOT);
    if side_by_side {
        let height = ui.available_height().max(80.0);
        ui.horizontal_top(|ui| {
            let taken = if two_columns {
                widths[0] + widths[1] + 16.0
            } else {
                area_width + 8.0
            };
            let width = (ui.available_width() - taken).max(100.0);
            ui.vertical(|ui| {
                ui.set_width(width);
                draw_plot(ui, view, plot, &cache, width, height);
            });
            if two_columns {
                ui.vertical(|ui| {
                    ui.set_width(widths[0]);
                    show_readout(ui, view, "cursor_column", &readout, &[], height);
                });
                ui.vertical(|ui| {
                    show_readout(ui, view, "measure_column", &[], &blocks, height);
                });
            } else {
                ui.vertical(|ui| show_readout(ui, view, "readout", &readout, &blocks, height));
            }
        });
    } else {
        // A heading per section, and the copy button of each block.
        let cursor_lines =
            readout.len() + usize::from(!readout.is_empty()) + cursor_controls::lines(view);
        let measure_lines = measured_lines + usize::from(!blocks.is_empty()) + blocks.len();
        let columns_below = has_both && ui.available_width() >= widths[0] + widths[1] + 16.0;
        let lines = if columns_below {
            cursor_lines.max(measure_lines)
        } else {
            cursor_lines + measure_lines
        };
        let area_height = if any {
            (ui.available_height() * 0.35).min(lines as f32 * row_height(ui) + 8.0)
        } else {
            0.0
        };
        let height = (ui.available_height() - area_height).max(80.0);
        let width = ui.available_width().max(100.0);
        draw_plot(ui, view, plot, &cache, width, height);
        if columns_below {
            ui.horizontal_top(|ui| {
                ui.vertical(|ui| {
                    ui.set_width(widths[0]);
                    show_readout(ui, view, "cursor_column", &readout, &[], area_height);
                });
                ui.vertical(|ui| {
                    show_readout(ui, view, "measure_column", &[], &blocks, area_height);
                });
            });
        } else if any {
            show_readout(ui, view, "readout", &readout, &blocks, area_height);
        }
    }
}

/// The width of a digit of the fixed-width text in which readouts are written.
fn digit_width(ui: &Ui) -> f32 {
    let font = TextStyle::Monospace.resolve(ui.style());
    ui.ctx().fonts_mut(|f| f.glyph_width(&font, '0'))
}

/// The height that a line of a readout takes.
fn row_height(ui: &Ui) -> f32 {
    ui.text_style_height(&TextStyle::Monospace) + ui.spacing().item_spacing.y
}

/// Width of the readout column, estimated from its longest key and value so that no value is
/// cut off; `char_width` is the width of one character.
fn readout_width(readout: &[(String, String)], char_width: f32) -> f32 {
    let key = readout
        .iter()
        .map(|(k, _)| k.chars().count())
        .max()
        .unwrap_or(0);
    let value = readout
        .iter()
        .map(|(_, v)| v.chars().count())
        .max()
        .unwrap_or(0);
    ((key + value) as f32 * char_width + 40.0).clamp(200.0, 560.0)
}

/// A part of the readout area: cursor lines, and below them measurements.
fn show_readout(
    ui: &mut Ui,
    view: &mut PlotView,
    id: &str,
    readout: &[(String, String)],
    blocks: &[Measurements],
    max_height: f32,
) {
    egui::ScrollArea::both()
        .id_salt(id)
        .max_height(max_height)
        // The whole width of its column, which the cursor controls may need.
        .auto_shrink([false, true])
        .show(ui, |ui| {
            if !readout.is_empty() {
                ui.strong("Cursors");
                cursor_controls::show(ui, view);
                egui::Grid::new("readout_grid")
                    // Lines of text, not of controls, so that more values stay in sight.
                    .min_row_height(ui.text_style_height(&TextStyle::Monospace))
                    .num_columns(2)
                    .striped(true)
                    .show(ui, |ui| {
                        for (k, v) in readout {
                            ui.monospace(k);
                            ui.monospace(v);
                            ui.end_row();
                        }
                    });
            }
            measure_panel::show(ui, blocks);
        });
}

/// An operating-point result: one value per signal, shown as a table.
pub fn is_operating_point(plot: &PlotData) -> bool {
    plot.is_operating_point()
}

/// Every offered vector of an operating-point plot, including the first one, which ngspice stores
/// as the plot's scale and which can therefore still be among the `hidden` ones.
pub fn operating_point_rows(plot: &PlotData, hidden: &HiddenSignals) -> Vec<(String, String)> {
    std::iter::once(&plot.scale)
        .chain(&plot.vectors)
        .filter(|v| !hidden.contains(&v.name))
        .map(|v| {
            let value = match &v.data {
                VectorData::Real(d) => d.first().map(|x| format_engineering(*x, v.quantity.unit())),
                VectorData::Complex(d) => d
                    .first()
                    .map(|c| format_engineering(c.abs(), v.quantity.unit())),
            };
            (
                v.name.clone(),
                value.unwrap_or_else(|| "no data".to_owned()),
            )
        })
        .collect()
}

/// The signal that the trace named `trace` shows: the name without the mark of the right axis
/// or the quantity of an AC trace.
fn signal_of_trace(trace: &str) -> &str {
    let name = trace.strip_suffix(" (right)").unwrap_or(trace);
    ac::AcQuantity::strip(name).unwrap_or(name)
}

/// Whether the trace named `trace` shows one of `signals`.
fn shows_any(trace: &str, signals: &[String]) -> bool {
    let signal = signal_of_trace(trace);
    signals
        .iter()
        .any(|s| s.eq_ignore_ascii_case(signal) || s.eq_ignore_ascii_case(trace))
}

/// The signal of the legend entry under the pointer, among the traces `names`.
fn legend_signal<'a>(
    hovered: Option<egui_plot::ItemId>,
    names: impl IntoIterator<Item = &'a String>,
) -> Option<String> {
    let hovered = hovered?;
    names
        .into_iter()
        .find(|name| egui_plot::ItemId::new(*name) == hovered)
        .map(|name| signal_of_trace(name).to_owned())
}

fn show_operating_point(ui: &mut Ui, plot: &PlotData, view: &PlotView) {
    ui.label(RichText::new(&plot.name).strong());
    let rows = operating_point_rows(plot, &view.hidden);
    if rows.is_empty() {
        ui.label("No signal to show: give the nodes labels and run again.");
        return;
    }
    egui::ScrollArea::vertical()
        .id_salt("op_table")
        .show(ui, |ui| {
            egui::Grid::new("op_grid")
                .num_columns(2)
                .striped(true)
                .show(ui, |ui| {
                    for (name, value) in rows {
                        ui.monospace(name);
                        ui.monospace(value);
                        ui.end_row();
                    }
                });
        });
}

#[cfg(test)]
mod tests {
    use super::*;
    use rigelspice_core::sim::{Quantity, Vector};

    #[test]
    fn operating_point_rows_include_the_first_vector() {
        let op = PlotData {
            name: "Operating Point".into(),
            analysis: AnalysisKind::Op,
            scale: Vector {
                name: "v(in)".into(),
                quantity: Quantity::Voltage,
                data: VectorData::Real(vec![1.0]),
            },
            vectors: vec![Vector {
                name: "i(v1)".into(),
                quantity: Quantity::Current,
                data: VectorData::Real(vec![-0.001]),
            }],
        };
        assert!(is_operating_point(&op));
        assert_eq!(
            operating_point_rows(&op, &HiddenSignals::default()),
            vec![
                ("v(in)".to_owned(), "1 V".to_owned()),
                ("i(v1)".to_owned(), "-1 mA".to_owned()),
            ]
        );
    }

    #[test]
    fn readout_column_fits_its_longest_line() {
        let short = vec![("X1".to_owned(), "1 ms".to_owned())];
        assert_eq!(readout_width(&short, 10.0), 200.0);
        let long = vec![("  v(out) @X1".to_owned(), "-1.333 mA".to_owned())];
        assert!(readout_width(&long, 10.0) >= 21.0 * 10.0);
    }
}
