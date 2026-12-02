//! Opening, scrolling and closing the About dialog stays fluid (feature 017, SC-004).
//!
//! The time threshold only holds for optimized builds:
//! `cargo test --release --test about_performance -- --include-ignored`.

mod common;

use common::{assert_60_fps, dialog_rect, fixture_with_size, frame_time};
use eframe::egui::{self, Modifiers, vec2};
use rigelspice::ui::dialogs::Dialog;

#[test]
#[cfg_attr(
    debug_assertions,
    ignore = "timing thresholds apply to optimized builds; run with cargo test --release --test about_performance"
)]
fn opening_scrolling_and_closing_the_about_dialog_takes_less_than_a_frame() {
    let mut f = fixture_with_size(640.0, 420.0);
    let mut times = Vec::new();
    for _ in 0..5 {
        f.app_mut().dialog = Some(Dialog::About);
        times.extend((0..4).map(|_| frame_time(&mut f)));
        let over = dialog_rect(&f, Dialog::About.area_id()).center();
        f.harness.event(egui::Event::PointerMoved(over));
        for delta in [-60.0, 60.0] {
            for _ in 0..15 {
                f.harness.event(egui::Event::MouseWheel {
                    unit: egui::MouseWheelUnit::Point,
                    delta: vec2(0.0, delta),
                    modifiers: Modifiers::NONE,
                    phase: egui::TouchPhase::Move,
                    source: egui::MouseWheelSource::Wheel,
                });
                times.push(frame_time(&mut f));
            }
        }
        f.app_mut().dialog = None;
        times.extend((0..4).map(|_| frame_time(&mut f)));
    }
    assert_60_fps("about dialog", times);
}
