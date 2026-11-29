//! Feature 007, SC-005: 200 paintings stay responsive.
//!
//! The thresholds only hold for optimized builds, so every test is ignored in debug builds and
//! runs in the quality gate with:
//! `cargo test --release --test painting_performance -- --include-ignored`.

use std::time::{Duration, Instant};

use eframe::egui::{self, Color32, Rect, pos2, vec2};
use rigelspice::ui::canvas::View;
use rigelspice::ui::painting::{PaintingCache, draw};
use rigelspice_core::painting::{
    Alpha, ArcSpan, ArcStart, Area, Fill, FillPattern, HeadSize, HeadStyle, Ink, InkColor,
    LineStyle, LineWidth, PaintPoint, PaintingId, Shape, Stroke,
};

/// One frame at 60 Hz.
const FRAME: Duration = Duration::from_micros(16_700);

/// The `n`th of 200 shapes of every drawn kind, in a grid of 20 columns that fills the canvas.
fn shape(n: i32) -> Shape {
    let at = PaintPoint::new((n % 20) * 50, (n / 20) * 60);
    let end = at + PaintPoint::new(80, 70);
    let area = Area::new(at, end);
    let stroke = Stroke {
        ink: Ink {
            color: InkColor::Rgb(200, 80, 40),
            alpha: Alpha::new(60).expect("a percentage"),
        },
        width: LineWidth::new(i64::from(n % 5) * 2).expect("a width"),
        style: LineStyle::ALL[n as usize % LineStyle::ALL.len()],
    };
    let fill = Fill {
        enabled: true,
        pattern: FillPattern::ALL[n as usize % FillPattern::ALL.len()],
        ink: stroke.ink,
    };
    match n % 5 {
        0 => Shape::Line {
            a: at,
            b: end,
            stroke,
        },
        1 => Shape::Arrow {
            a: at,
            b: end,
            stroke,
            head_length: HeadSize::DEFAULT_LENGTH,
            head_width: HeadSize::DEFAULT_WIDTH,
            head_style: HeadStyle::Filled,
        },
        2 => Shape::Rectangle { area, stroke, fill },
        3 => Shape::Ellipse { area, stroke, fill },
        _ => Shape::Arc {
            area,
            stroke,
            start: ArcStart::new(0).expect("an angle"),
            span: ArcSpan::new(4000).expect("a span"),
        },
    }
}

#[test]
#[cfg_attr(
    debug_assertions,
    ignore = "timing thresholds apply to optimized builds; run with cargo test --release --test painting_performance"
)]
fn a_zoom_step_redraws_200_paintings_within_a_frame() {
    let shapes: Vec<Shape> = (0..200).map(shape).collect();
    let canvas = Rect::from_min_size(pos2(0.0, 0.0), vec2(1280.0, 820.0));
    let ctx = egui::Context::default();
    let mut cache = PaintingCache::default();
    let mut view = View {
        offset: vec2(20.0, 20.0),
        zoom: 11.0,
    };
    let mut slowest = Duration::ZERO;
    // The first frame loads the fonts and makes the first textures; zoom steps follow.
    for step in 0..12 {
        let mut elapsed = Duration::ZERO;
        let mut output = ctx.run_ui(egui::RawInput::default(), |ui| {
            let painter = ui.ctx().layer_painter(egui::LayerId::background());
            let start = Instant::now();
            draw(
                &painter,
                &mut cache,
                view,
                canvas,
                (0..).map(PaintingId).zip(&shapes),
                Color32::WHITE,
            );
            elapsed = start.elapsed();
        });
        // No renderer takes the textures.
        output.textures_delta.clear();
        if step > 0 {
            slowest = slowest.max(elapsed);
        }
        view.zoom *= 1.015;
    }
    // Every shape is on the canvas and was redrawn at every step.
    assert_eq!(cache.len(), 200);
    assert!(cache.rasterized() >= 12 * 190, "{}", cache.rasterized());
    println!("slowest zoom step: {slowest:?}");
    assert!(slowest < FRAME, "{slowest:?}");
}
