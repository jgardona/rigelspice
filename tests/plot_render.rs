//! Pixel tests of the waveform drawing (spec 003, SC-001 to SC-003; research R1).
//!
//! The plot pane is rendered offscreen by the real renderer, so these tests need a graphics adapter
//! (hardware or software). Run them with `cargo test --features render-tests --test plot_render`.

#![cfg(feature = "render-tests")]

mod common;

use std::f64::consts::TAU;

use common::{FakeBrowser, FakeDialogs, FakeSimulator, Fixture, simulate, tran_results};
use eframe::egui::{self, Theme, vec2};
use egui_kittest::Harness;
use egui_kittest::kittest::Queryable;
use rigelspice::app::RigelApp;
use rigelspice::settings::{Settings, ThemeChoice};
use rigelspice::ui::plot_pane::{self, PlotView};
use rigelspice_core::sim::{AnalysisKind, PlotData, Quantity, ResultSet, Vector, VectorData};

/// How much more green than red a pixel must be to belong to the trace. The first trace is green
/// (6, 210, 100), while the background and the grid are gray, so the difference is 204 times the
/// part of the pixel that the trace covers, whatever lies below it.
const FULL_COVERAGE: f32 = 204.0;

/// A rendered plot pane: the coverage of every pixel by the trace, and where the plot is.
struct Shot {
    width: usize,
    coverage: Vec<f32>,
    pixels_per_point: f32,
    transform: egui_plot::PlotTransform,
}

impl Shot {
    fn coverage(&self, x: usize, y: usize) -> f32 {
        self.coverage[y * self.width + x]
    }

    /// Pixel position of a data point.
    fn pixel(&self, x: f64, y: f64) -> (f32, f32) {
        (
            self.transform.position_from_point_x(x) * self.pixels_per_point,
            self.transform.position_from_point_y(y) * self.pixels_per_point,
        )
    }

    /// First and last pixel row inside the plot frame.
    fn rows(&self) -> std::ops::Range<usize> {
        let frame = self.transform.frame();
        let top = (frame.top() * self.pixels_per_point).ceil() as usize;
        let bottom = (frame.bottom() * self.pixels_per_point).floor() as usize;
        top..bottom
    }
}

/// Renders the plot pane showing one transient signal, zoomed to `zoom` when given.
fn render(
    name: &str,
    xs: &[f64],
    ys: &[f64],
    pixels_per_point: f32,
    zoom: Option<(f64, f64)>,
) -> Shot {
    let results = ResultSet {
        plots: vec![PlotData {
            name: "Transient Analysis".into(),
            analysis: AnalysisKind::Transient,
            scale: Vector {
                name: "time".into(),
                quantity: Quantity::Time,
                data: VectorData::Real(xs.to_vec()),
            },
            vectors: vec![Vector {
                name: name.into(),
                quantity: Quantity::Voltage,
                data: VectorData::Real(ys.to_vec()),
            }],
        }],
    };
    let mut view = PlotView::default();
    view.on_new_results(&results);
    if let Some((low, high)) = zoom {
        view.zoom_x(low, high);
    }
    let mut harness = Harness::builder()
        .with_size(vec2(1703.0, 420.0))
        .with_pixels_per_point(pixels_per_point)
        .wgpu()
        .build_ui_state(
            |ui: &mut egui::Ui, (results, view): &mut (ResultSet, PlotView)| {
                plot_pane::show(ui, Some(results), view);
            },
            (results, view),
        );
    harness.run_steps(4);
    let image = harness.render().expect("offscreen rendering");
    let coverage = image
        .pixels()
        .map(|p| (f32::from(p[1]) - f32::from(p[0])).max(0.0) / FULL_COVERAGE)
        .collect();
    Shot {
        width: image.width() as usize,
        coverage,
        pixels_per_point,
        transform: harness.state().1.transform().expect("plot drawn"),
    }
}

/// SC-001: the half-wave rectifier of the defect report keeps an even brightness on its steep
/// edges.
#[test]
fn steep_edges_have_even_brightness() {
    // Analytical stand-in for the reported circuit: 1 kHz, clipped below zero, 10 ms.
    let xs: Vec<f64> = (0..10_000).map(|i| i as f64 * 1e-6).collect();
    let ys: Vec<f64> = xs
        .iter()
        .map(|t| (0.4 * (TAU * 1000.0 * t).sin() - 0.03).max(0.0))
        .collect();
    for scale in [1.0, 2.0] {
        let shot = render("v(rectified)", &xs, &ys, scale, None);
        // The first eight pulses, which stay clear of the legend.
        let left = shot.pixel(0.0, 0.0).0 as usize - 3;
        let right = shot.pixel(8e-3, 0.0).0 as usize;
        let top = shot.pixel(0.0, 0.28).1.ceil() as usize;
        let bottom = shot.pixel(0.0, 0.08).1.floor() as usize;
        let (mut dimmest, mut brightest) = (f32::MAX, 0.0f32);
        for y in top..bottom {
            // The peak of every group of touched pixels: one group per edge.
            let mut peaks = Vec::new();
            let mut peak = 0.0f32;
            for x in left..=right {
                let c = shot.coverage(x, y);
                if c > 0.1 {
                    peak = peak.max(c);
                } else if peak > 0.0 {
                    peaks.push(peak);
                    peak = 0.0;
                }
            }
            assert_eq!(peaks.len(), 16, "scale {scale}, row {y}: edges {peaks:?}");
            for p in peaks {
                dimmest = dimmest.min(p);
                brightest = brightest.max(p);
            }
        }
        let variation = (brightest - dimmest) / brightest;
        assert!(
            variation <= 0.20,
            "scale {scale}: peak coverage {dimmest:.2}..{brightest:.2}, variation {:.0} %",
            100.0 * variation
        );
    }
}

/// A sine with noise and seven single-sample spikes over one second, the same on every run.
fn noisy(n: usize) -> (Vec<f64>, Vec<f64>) {
    let mut state = 12_345u64;
    let xs: Vec<f64> = (0..n).map(|i| i as f64 / n as f64).collect();
    let ys = xs
        .iter()
        .enumerate()
        .map(|(i, x)| {
            state = state
                .wrapping_mul(6_364_136_223_846_793_005)
                .wrapping_add(1);
            let noise = (state >> 40) as f64 / (1u64 << 24) as f64 - 0.5;
            let spike = if i % (n / 7) == n / 14 { 1.2 } else { 0.0 };
            (x * 31.4).sin() + 0.3 * noise + spike
        })
        .collect();
    (xs, ys)
}

/// Vertical pixel extent, per pixel column, of the straight lines through every sample.
fn reference_extent(shot: &Shot, xs: &[f64], ys: &[f64]) -> Vec<Option<(f32, f32)>> {
    let mut extent: Vec<Option<(f32, f32)>> = vec![None; shot.width];
    let points: Vec<(f32, f32)> = xs.iter().zip(ys).map(|(x, y)| shot.pixel(*x, *y)).collect();
    for segment in points.windows(2) {
        let (a, b) = (segment[0], segment[1]);
        let first = a.0.floor().max(0.0) as usize;
        let last = (b.0.floor() as usize).min(shot.width - 1);
        for (column, slot) in extent.iter_mut().enumerate().take(last + 1).skip(first) {
            for x in [a.0.max(column as f32), b.0.min(column as f32 + 1.0)] {
                let along = if b.0 > a.0 {
                    ((x - a.0) / (b.0 - a.0)).clamp(0.0, 1.0)
                } else {
                    0.0
                };
                let y = a.1 + along * (b.1 - a.1);
                let e = slot.get_or_insert((y, y));
                *e = (e.0.min(y), e.1.max(y));
            }
        }
    }
    extent
}

/// SC-003: in every pixel column the drawing covers the same vertical extent as drawing every
/// sample would, within one pixel. Noise and spikes are neither lost nor exaggerated.
#[test]
fn noise_is_drawn_to_its_true_extent() {
    let mut failures = Vec::new();
    for scale in [1.0f32, 1.25, 2.0] {
        for samples in [5_000, 20_000, 1_000_000] {
            let (xs, ys) = noisy(samples);
            let shot = render("v(noise)", &xs, &ys, scale, None);
            let reference = reference_extent(&shot, &xs, &ys);
            let rows = shot.rows();
            // Half the line width in pixels (research R1: max(1.5 points, 2 pixels)).
            let half = (1.5 * scale).max(2.0) / 2.0;
            let reach = half.ceil() as usize + 1;
            // First and last pixel center that the drawing covers by at least a quarter.
            let lit: Vec<Option<(f32, f32)>> = (0..shot.width)
                .map(|x| {
                    let mut ys = rows.clone().filter(|&y| shot.coverage(x, y) >= 0.25);
                    let top = ys.next()?;
                    let bottom = ys.next_back().unwrap_or(top);
                    Some((top as f32 + 0.5, bottom as f32 + 0.5))
                })
                .collect();
            let union = |parts: &[Option<(f32, f32)>]| {
                parts
                    .iter()
                    .flatten()
                    .copied()
                    .reduce(|a, b| (a.0.min(b.0), a.1.max(b.1)))
            };
            // Away from the plot edges and from the legend in the top right corner.
            let left = shot.pixel(0.01, 0.0).0 as usize;
            let right = shot.pixel(0.8, 0.0).0 as usize;
            let (mut columns, mut worst_missing, mut worst_excess) = (0, 0.0f32, 0.0f32);
            for x in left..right {
                let Some((low, high)) = reference[x] else {
                    continue;
                };
                let (Some(here), Some(around)) = (lit[x], union(&lit[x - 1..=x + 1])) else {
                    columns += 1;
                    worst_missing = f32::INFINITY;
                    continue;
                };
                let missing = (around.0 - low).max(high - around.1);
                let near = union(&reference[x - reach..=x + reach]).expect("column has samples");
                let excess = (near.0 - half - here.0).max(here.1 - near.1 - half);
                worst_missing = worst_missing.max(missing);
                worst_excess = worst_excess.max(excess);
                if missing > 1.0 || excess > 1.0 {
                    columns += 1;
                }
            }
            if columns > 0 {
                failures.push(format!(
                    "scale {scale}, {samples} samples: {columns} columns off, \
                     missing {worst_missing:.1} px, excess {worst_excess:.1} px"
                ));
            }
        }
    }
    assert!(failures.is_empty(), "{}", failures.join("\n"));
}

/// SC-002: a single-sample spike in a million samples is visible at its position and full height at
/// every zoom level that includes it.
#[test]
fn a_single_sample_spike_is_visible_at_every_zoom_level() {
    let n = 1_000_000;
    let xs: Vec<f64> = (0..n).map(|i| i as f64 / n as f64).collect();
    let mut ys: Vec<f64> = xs.iter().map(|x| 0.1 * (TAU * 5.0 * x).sin()).collect();
    let spike = 637_123;
    ys[spike] = 1.0;
    for scale in [1.0, 2.0] {
        for part in [1.0, 10.0, 100.0, 1_000.0, 10_000.0] {
            // The whole result first; then ever narrower ranges with the spike off center.
            let zoom = (part > 1.0).then(|| {
                let width = 1.0 / part;
                let low = xs[spike] - 0.3 * width;
                (low, low + width)
            });
            let shot = render("v(spike)", &xs, &ys, scale, zoom);
            if let Some((low, high)) = zoom {
                let bounds = shot.transform.bounds();
                assert!(
                    (bounds.min()[0] - low).abs() < 1e-9 && (bounds.max()[0] - high).abs() < 1e-9,
                    "zoomed to {low}..{high}, not {bounds:?}"
                );
            }
            let (x, y) = shot.pixel(xs[spike], 1.0);
            // The highest touched pixel in the columns next to the spike.
            let top = shot
                .rows()
                .find(|&row| {
                    (x as usize - 1..=x as usize + 1).any(|c| shot.coverage(c, row) >= 0.25)
                })
                .map(|row| row as f32 + 0.5);
            assert!(
                top.is_some_and(|top| top <= y + 1.0),
                "scale {scale}, 1/{part} of the data: spike at row {y:.1}, drawn from {top:?}"
            );
        }
    }
}

/// The application with a simulated result in a tall plot pane.
fn rendered_app(theme: ThemeChoice) -> Fixture {
    let sim = FakeSimulator::default();
    let dialogs = FakeDialogs::default();
    let settings = Settings {
        plot_size: 500.0,
        theme,
        ..Settings::default()
    };
    let app = RigelApp::new(Box::new(sim.clone()), Box::new(dialogs.clone()), settings);
    let harness = Harness::builder()
        .with_size(vec2(1280.0, 820.0))
        .with_pixels_per_point(1.0)
        .with_accessibility_check(false)
        .wgpu()
        .build_ui_state(|ui: &mut egui::Ui, app: &mut RigelApp| app.show(ui), app);
    let mut f = Fixture {
        harness,
        sim,
        dialogs,
        browser: FakeBrowser::default(),
    };
    f.frames(2);
    simulate(&mut f, tran_results());
    f
}

/// The pixel columns of the plot that are a line standing out sharply from what lies beside it,
/// over most of the height.
fn sharp_columns(f: &mut Fixture) -> Vec<f32> {
    f.frames(3);
    let area = *f.app().plot.transform().expect("plot drawn").frame();
    let image = f.harness.render().expect("offscreen rendering");
    let light = |x: u32, y: u32| {
        let [r, g, b, _] = image.get_pixel(x, y).0;
        (u32::from(r) * 2126 + u32::from(g) * 7152 + u32::from(b) * 722) / 10_000
    };
    let rows = area.top().ceil() as u32 + 50..area.bottom().floor() as u32 - 5;
    (area.left().ceil() as u32 + 5..area.right().floor() as u32 - 5)
        .filter(|&x| {
            let sharp = rows
                .clone()
                .filter(|&y| {
                    let here = light(x, y);
                    [x - 4, x + 4]
                        .into_iter()
                        .all(|beside| here.abs_diff(light(beside, y)) > 100)
                })
                .count();
            sharp * 10 > rows.len() * 6
        })
        .map(|x| x as f32)
        .collect()
}

/// The horizontal middle of the label of a cursor on the plot.
fn label_middle(f: &Fixture, name: &str) -> f32 {
    let area = *f.app().plot.transform().expect("plot drawn").frame();
    f.harness
        .output()
        .shapes
        .iter()
        .find_map(|clipped| match &clipped.shape {
            egui::Shape::Text(t) if t.galley.text() == name && area.contains(t.pos) => {
                Some(t.pos.x + t.galley.size().x / 2.0)
            }
            _ => None,
        })
        .unwrap_or_else(|| panic!("no label {name} on the plot"))
}

/// Feature 008, SC-003, regression: the cursor lines were white in both themes, so that they
/// could not be seen on the light plot.
#[test]
fn cursor_lines_stand_out_in_both_themes() {
    for (choice, theme) in [
        (ThemeChoice::Dark, Theme::Dark),
        (ThemeChoice::Light, Theme::Light),
    ] {
        let mut f = rendered_app(choice);
        assert_eq!(f.harness.ctx.theme(), theme);
        for cursor in ["X1", "X2"] {
            f.harness.get_by_label(cursor).click();
            f.frames(3);
        }
        let columns = sharp_columns(&mut f);
        for cursor in ["X1", "X2"] {
            // The label is centered on its line.
            let middle = label_middle(&f, cursor);
            assert!(
                columns.iter().any(|x| (x - middle).abs() <= 3.0),
                "{theme:?}: no line under {cursor} at {middle}: {columns:?}"
            );
        }
    }
}

/// The light of a pixel, 0 to 255, weighted as the eye sees it.
fn light([r, g, b, _]: [u8; 4]) -> f32 {
    0.2126 * f32::from(r) + 0.7152 * f32::from(g) + 0.0722 * f32::from(b)
}

/// Spec 027, FR-004 and US1 scenario 4: a cursor line is one device pixel at any scale, so
/// that it is crisp rather than spread over two dimmer columns.
#[test]
fn a_cursor_line_is_one_device_pixel_wide() {
    let n = 1001;
    let xs: Vec<f64> = (0..n).map(|i| f64::from(i) * 1e-6).collect();
    // A ramp: at the cursor it is in the middle of the plot, far from the row looked at.
    let ys: Vec<f64> = xs.iter().map(|x| x / 1e-3 * 2.0 - 1.0).collect();
    for pixels_per_point in [1.0, 1.5, 2.0] {
        let results = ResultSet {
            plots: vec![PlotData {
                name: "Transient Analysis".into(),
                analysis: AnalysisKind::Transient,
                scale: Vector {
                    name: "time".into(),
                    quantity: Quantity::Time,
                    data: VectorData::Real(xs.clone()),
                },
                vectors: vec![Vector {
                    name: "v(ramp)".into(),
                    quantity: Quantity::Voltage,
                    data: VectorData::Real(ys.clone()),
                }],
            }],
        };
        let mut view = PlotView::default();
        view.on_new_results(&results);
        // Off any round value, so that no grid line lies beside it.
        view.place_x(0, 0.437_3e-3);
        let mut harness = Harness::builder()
            .with_size(vec2(1200.0, 420.0))
            .with_pixels_per_point(pixels_per_point)
            .wgpu()
            .build_ui_state(
                |ui: &mut egui::Ui, (results, view): &mut (ResultSet, PlotView)| {
                    ui.ctx().set_theme(Theme::Dark);
                    plot_pane::show(ui, Some(results), view);
                },
                (results, view),
            );
        harness.run_steps(4);
        let image = harness.render().expect("offscreen rendering");
        let transform = harness.state().1.transform().expect("plot drawn");
        let frame = *transform.frame();
        let at = transform.position_from_point_x(0.437_3e-3) * pixels_per_point;
        // A quarter down from the top, below the tab and away from the ramp.
        let row = ((frame.top() + frame.height() * 0.25) * pixels_per_point) as u32;
        let columns: Vec<(u32, f32)> = (at as u32 - 6..=at as u32 + 6)
            .map(|x| (x, light(image.get_pixel(x, row).0)))
            .collect();
        let lit: Vec<&(u32, f32)> = columns.iter().filter(|(_, l)| *l > 110.0).collect();
        assert_eq!(lit.len(), 1, "{pixels_per_point}: {columns:?}");
        // The whole line in that one column: amber at full strength is about 186.
        assert!(lit[0].1 > 160.0, "{pixels_per_point}: {columns:?}");
    }
}
