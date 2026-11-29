//! Zooming a drawing full of text stays fluid.
//!
//! The font atlas of egui is thrown away and drawn again when it is nearly full, which stalls the
//! frame. Text that is rasterized anew at every zoom fills it within a few steps.
//!
//! The time threshold only holds for optimized builds, so that test is ignored in debug builds:
//! `cargo test --release --test zoom_performance -- --include-ignored`.

mod common;

use std::path::Path;
use std::time::{Duration, Instant};

use common::{Fixture, fixture_with_size};
use rigelspice::ui::canvas::{MAX_ZOOM, MIN_ZOOM};

/// The example with the most text: component values, models, a long script and painted captions.
const EXAMPLE: &str = "examples/ngspice-features/nutmeg-script.cir";
/// The factor of one step of a smooth scroll.
const STEP: f32 = 1.03;

fn open_example() -> Fixture {
    let mut f = fixture_with_size(1600.0, 1000.0);
    f.app_mut()
        .open_path(&Path::new(env!("CARGO_MANIFEST_DIR")).join(EXAMPLE));
    f.app_mut().canvas.fit_request = true;
    f.frames(4);
    f
}

/// The zooms of a smooth scroll from the smallest to the largest and back, twice.
fn zooms() -> Vec<f32> {
    let mut steps = vec![MIN_ZOOM];
    let mut zoom = MIN_ZOOM;
    for _ in 0..2 {
        while zoom < MAX_ZOOM {
            zoom = (zoom * STEP).min(MAX_ZOOM);
            steps.push(zoom);
        }
        while zoom > MIN_ZOOM {
            zoom = (zoom / STEP).max(MIN_ZOOM);
            steps.push(zoom);
        }
    }
    steps
}

/// One frame at a new zoom, around the middle of the drawing.
fn zoom_to(f: &mut Fixture, zoom: f32) {
    let canvas = f.app().canvas.canvas_rect.expect("the canvas");
    let view = &mut f.app_mut().canvas.view;
    let factor = zoom / view.zoom;
    view.zoom_around(canvas, canvas.center(), factor);
    f.harness.step();
}

/// Regression: every zoom step rasterized the text at new sizes, so that the font atlas was
/// thrown away again and again.
#[test]
fn zooming_does_not_throw_the_font_atlas_away() {
    let mut f = open_example();
    let mut before = 0.0;
    let mut thrown_away = 0;
    let mut fullest = 0.0_f32;
    for zoom in zooms() {
        zoom_to(&mut f, zoom);
        let fill = f.harness.ctx.fonts(|fonts| fonts.font_atlas_fill_ratio());
        if fill < before - 0.2 {
            thrown_away += 1;
        }
        before = fill;
        fullest = fullest.max(fill);
    }
    assert_eq!(
        thrown_away, 0,
        "the font atlas was thrown away {thrown_away} times; it was filled up to {fullest}"
    );
}

#[test]
#[cfg_attr(
    debug_assertions,
    ignore = "timing thresholds apply to optimized builds; run with cargo test --release --test zoom_performance"
)]
fn a_zoom_step_of_a_large_drawing_takes_less_than_a_frame() {
    /// One frame at 60 Hz.
    const FRAME: Duration = Duration::from_micros(16_700);
    let mut f = open_example();
    let mut times: Vec<Duration> = zooms()
        .into_iter()
        .map(|zoom| {
            let start = Instant::now();
            zoom_to(&mut f, zoom);
            let shapes = f.harness.output().shapes.clone();
            let _ = f.harness.ctx.tessellate(shapes, 1.0);
            start.elapsed()
        })
        .collect();
    times.sort();
    let (median, slow) = (times[times.len() / 2], times[times.len() * 95 / 100]);
    let worst = times[times.len() - 1];
    println!("median {median:?}, 95th percentile {slow:?}, slowest {worst:?}");
    assert!(slow < FRAME, "95th percentile {slow:?}, median {median:?}");
}
