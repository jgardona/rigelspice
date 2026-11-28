//! Exporting the plot pane: the **Export** menu, the table of the displayed signals and the image
//! of the plot area (spec 003, FR-033 and FR-034).

use std::io;

use eframe::egui::{ColorImage, Rect, Ui};
use rigelspice_core::export::write_csv;
use rigelspice_core::measure::{AxisScale, Unavailable};
use rigelspice_core::signal::math::Expression;
use rigelspice_core::signal::unit::Unit;
use rigelspice_core::sim::{AnalysisKind, PlotData, VectorData};

use super::traces::axis_scale;
use super::view::{AcMode, PlotView};

/// What the user asked to export.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ExportRequest {
    /// The displayed signals as a table: every sample, or those of the measurement window.
    Data {
        /// Only the measurement window.
        window: bool,
    },
    /// The plot area as an image.
    Image,
}

/// The displayed signals, in the order in which the simulator gave their samples.
#[derive(Clone, Debug)]
pub struct Table {
    x_name: String,
    x: Vec<f64>,
    columns: Vec<(String, Vec<f64>)>,
    range: Option<(f64, f64)>,
}

impl Table {
    /// Writes the table as comma-separated text.
    ///
    /// # Errors
    ///
    /// The first error of the writer.
    pub fn write(&self, out: &mut impl io::Write) -> io::Result<()> {
        let columns: Vec<(String, &[f64])> = self
            .columns
            .iter()
            .map(|(name, values)| (name.clone(), values.as_slice()))
            .collect();
        write_csv(out, (&self.x_name, &self.x), &columns, self.range)
    }
}

/// A column heading: the name with its unit.
fn heading(name: &str, unit: &str) -> String {
    if unit.is_empty() {
        name.to_owned()
    } else {
        format!("{name} ({unit})")
    }
}

impl PlotView {
    /// The table of the displayed signals of `plot`; with `window` only the rows of the
    /// measurement window.
    ///
    /// # Errors
    ///
    /// The window cannot be told because nothing has been drawn yet.
    pub fn export_table(&self, plot: &PlotData, window: bool) -> Result<Table, Unavailable> {
        let range = window.then(|| self.measurement_window(plot)).transpose()?;
        let shown = |name: &str| self.selected.iter().any(|s| s.eq_ignore_ascii_case(name));
        // Result signals first, then math signals, as in the list above the plot.
        let results = plot
            .vectors
            .iter()
            .filter(|v| shown(&v.name))
            .map(|v| (v.name.clone(), Unit::from(&v.quantity), v.data.clone()));
        let calculated = self.math.iter().filter(|m| shown(&m.name)).filter_map(|m| {
            let (data, unit) = Expression::parse(&m.expression).ok()?.evaluate(plot).ok()?;
            Some((m.name.clone(), unit, data))
        });
        let mut columns = Vec::new();
        for (name, unit, data) in results.chain(calculated) {
            match data {
                VectorData::Real(values) => {
                    columns.push((heading(&name, unit.symbol()), values));
                }
                VectorData::Complex(values) => {
                    if matches!(self.ac_mode, AcMode::MagDb | AcMode::Both) {
                        columns.push((
                            format!("{name} magnitude (dB)"),
                            values
                                .iter()
                                .map(|&c| rigelspice_core::measure::to_db(c))
                                .collect(),
                        ));
                    }
                    if matches!(self.ac_mode, AcMode::Phase | AcMode::Both) {
                        columns.push((
                            format!("{name} phase (°)"),
                            values
                                .iter()
                                .map(|&c| rigelspice_core::measure::to_phase_deg(c))
                                .collect(),
                        ));
                    }
                }
            }
        }
        // X as simulated: the frequency itself, never its logarithm.
        let x_name = if plot.analysis == AnalysisKind::Ac || axis_scale(plot) == AxisScale::Log10 {
            heading("frequency", "Hz")
        } else {
            heading(&plot.scale.name, plot.scale.quantity.unit())
        };
        Ok(Table {
            x_name,
            x: plot.scale.data.real_parts(),
            columns,
            range,
        })
    }

    /// The part of the screen that the plots took in the last frame, axes and legends included.
    pub fn plot_area(&self) -> Option<Rect> {
        self.plot_area
    }
}

/// The header menu. Data cannot be exported from a spectrum, only its image.
pub(super) fn menu(ui: &mut Ui, view: &mut PlotView, data: bool) {
    ui.menu_button("Export", |ui| {
        if data {
            if ui.button("Data (whole result)…").clicked() {
                view.export_request = Some(ExportRequest::Data { window: false });
            }
            if ui.button("Data (measurement window)…").clicked() {
                view.export_request = Some(ExportRequest::Data { window: true });
            }
        }
        if ui.button("Image…").clicked() {
            view.export_request = Some(ExportRequest::Image);
        }
    });
}

/// Writes the part `area`, in points, of a picture of the screen as a PNG image.
///
/// # Errors
///
/// Nothing of the area is on the screen, or the writer fails.
pub fn write_png(
    screen: &ColorImage,
    area: Rect,
    pixels_per_point: f32,
    out: impl io::Write,
) -> io::Result<()> {
    let [width, height] = screen.size;
    let pixel = |points: f32, limit: usize| {
        ((points * pixels_per_point).round().max(0.0) as usize).min(limit)
    };
    let (left, right) = (pixel(area.left(), width), pixel(area.right(), width));
    let (top, bottom) = (pixel(area.top(), height), pixel(area.bottom(), height));
    if left >= right || top >= bottom {
        return Err(io::Error::other("the plot is not on the screen"));
    }
    let bytes: Vec<u8> = (top..bottom)
        .flat_map(|y| &screen.pixels[y * width + left..y * width + right])
        .flat_map(|color| color.to_array())
        .collect();
    let size = |pixels: usize| u32::try_from(pixels).map_err(io::Error::other);
    let mut encoder = png::Encoder::new(out, size(right - left)?, size(bottom - top)?);
    encoder.set_color(png::ColorType::Rgba);
    encoder.set_depth(png::BitDepth::Eight);
    let mut writer = encoder.write_header().map_err(io::Error::other)?;
    writer.write_image_data(&bytes).map_err(io::Error::other)?;
    writer.finish().map_err(io::Error::other)
}

#[cfg(test)]
mod tests {
    use eframe::egui::{Color32, pos2};

    use super::*;

    /// A screen picture in which every pixel tells where it is.
    fn screen(width: usize, height: usize) -> ColorImage {
        let pixels = (0..height)
            .flat_map(|y| (0..width).map(move |x| Color32::from_rgb(x as u8, y as u8, 7)))
            .collect();
        ColorImage::new([width, height], pixels)
    }

    fn png_of(area: Rect, pixels_per_point: f32) -> (u32, u32, Vec<u8>) {
        let mut out = Vec::new();
        write_png(&screen(200, 100), area, pixels_per_point, &mut out).unwrap();
        let decoder = png::Decoder::new(io::Cursor::new(out));
        let mut reader = decoder.read_info().unwrap();
        let mut pixels = vec![0; reader.output_buffer_size().unwrap()];
        let info = reader.next_frame(&mut pixels).unwrap();
        (info.width, info.height, pixels)
    }

    #[test]
    fn the_image_is_exactly_the_area_in_physical_pixels() {
        let area = Rect::from_min_max(pos2(10.0, 5.0), pos2(40.0, 25.0));
        for (scale, size, first, last) in [
            (1.0, (30, 20), [10, 5], [39, 24]),
            (2.0, (60, 40), [20, 10], [79, 49]),
        ] {
            let (width, height, pixels) = png_of(area, scale);
            assert_eq!((width, height), size);
            assert_eq!(&pixels[..4], &[first[0], first[1], 7, 255]);
            assert_eq!(&pixels[pixels.len() - 4..], &[last[0], last[1], 7, 255]);
        }
    }

    #[test]
    fn an_area_reaching_past_the_screen_is_cut_there() {
        let area = Rect::from_min_max(pos2(-10.0, 90.0), pos2(500.0, 500.0));
        let (width, height, _) = png_of(area, 1.0);
        assert_eq!((width, height), (200, 10));
    }

    #[test]
    fn an_area_off_the_screen_or_a_failing_writer_is_an_error() {
        let off = Rect::from_min_max(pos2(300.0, 0.0), pos2(400.0, 50.0));
        assert!(write_png(&screen(200, 100), off, 1.0, Vec::new()).is_err());
        let area = Rect::from_min_max(pos2(0.0, 0.0), pos2(10.0, 10.0));
        let mut full: [u8; 4] = [0; 4];
        let error = write_png(&screen(200, 100), area, 1.0, &mut full[..]);
        assert!(error.is_err());
    }
}
