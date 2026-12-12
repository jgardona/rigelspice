//! The bottom panel stays fluid with a very long log (feature 020, SC-005).
//!
//! The time threshold only holds for optimized builds:
//! `cargo test --release --test bottom_panel_performance -- --include-ignored`.

mod common;

use common::{assert_60_fps, fixture_with_bottom_panel, frame_time, log_line};
use eframe::egui::{self, Modifiers, vec2};
use egui_kittest::kittest::Queryable;
use rigelspice::ui::bottom_panel::BottomTab;
use rigelspice_core::sim::{LogUpdate, RunStatus};

#[test]
#[cfg_attr(
    debug_assertions,
    ignore = "timing thresholds apply to optimized builds; run with cargo test --release --test bottom_panel_performance"
)]
fn a_long_log_scrolls_grows_and_resizes_within_a_frame() {
    let mut f = fixture_with_bottom_panel();
    common::draw_labeled(&mut f);
    f.sim.script(vec![RunStatus::Running]);
    let lines = (0..100_000)
        .map(|i| {
            let tail = if i % 1000 == 999 { 5_000 } else { 40 };
            log_line(&format!("line {i} {}", "-".repeat(tail)))
        })
        .collect();
    f.sim.updates.lock().unwrap().push_back(LogUpdate {
        lines,
        progress: None,
    });
    f.key(egui::Key::F5, Modifiers::NONE);
    f.harness.get_by_label("Run anyway").click();
    f.frames(4);

    let mut times = Vec::new();
    // Lines that arrive while the log follows its end.
    for i in 0..30 {
        f.sim.updates.lock().unwrap().push_back(LogUpdate {
            lines: vec![log_line(&format!("new {i}"))],
            progress: Some(format!("value : {i}")),
        });
        times.push(frame_time(&mut f));
    }
    let canvas = f.app().canvas.canvas_rect.expect("canvas drawn");
    let over = egui::pos2(300.0, canvas.bottom() + 120.0);
    f.harness.event(egui::Event::PointerMoved(over));
    for delta in [600.0, -600.0] {
        for _ in 0..20 {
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
    for i in 0..20 {
        f.app_mut().bottom.tab = if i % 2 == 0 {
            BottomTab::Compiler
        } else {
            BottomTab::Simulation
        };
        f.app_mut().settings.bottom_open = i % 5 != 0;
        times.push(frame_time(&mut f));
    }
    f.app_mut().settings.bottom_open = true;
    f.frames(2);
    // A drag of the upper edge.
    let edge = egui::pos2(300.0, f.app().canvas.canvas_rect.unwrap().bottom() + 0.5);
    f.harness.event(egui::Event::PointerMoved(edge));
    f.harness.event(egui::Event::PointerButton {
        pos: edge,
        button: egui::PointerButton::Primary,
        pressed: true,
        modifiers: Modifiers::NONE,
    });
    for i in 0..20u8 {
        let to = edge - vec2(0.0, 5.0 * f32::from(i));
        f.harness.event(egui::Event::PointerMoved(to));
        times.push(frame_time(&mut f));
    }
    assert_60_fps("bottom panel", times);
}

/// A hundred results in the list of the Results tab, scrolled and switched (spec 030).
#[test]
#[cfg_attr(
    debug_assertions,
    ignore = "timing thresholds apply to optimized builds; run with cargo test --release --test bottom_panel_performance"
)]
fn a_long_results_list_scrolls_and_switches_within_a_frame() {
    use rigelspice_core::sim::{PlotData, Quantity};
    let mut f = fixture_with_bottom_panel();
    let mut results = common::transient(&[("v(vin)", Quantity::Voltage)]);
    let first = results.plots[0].clone();
    results.plots = (0..100)
        .map(|i| PlotData {
            name: format!("Transient {i}"),
            ..first.clone()
        })
        .collect();
    common::simulate(&mut f, results);
    f.app_mut().bottom.tab = BottomTab::Results;
    f.frames(3);

    let mut times = Vec::new();
    // Scrolling the list, which sits above the log.
    let canvas = f.app().canvas.canvas_rect.expect("canvas drawn");
    let over = f
        .harness
        .get_by_label("Transient 0")
        .rect()
        .center()
        .max(egui::pos2(0.0, canvas.bottom() + 20.0));
    f.harness.event(egui::Event::PointerMoved(over));
    for delta in [-200.0, 200.0] {
        for _ in 0..20 {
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
    // Choosing results, which resets the plot view each time.
    for i in 0..30 {
        f.app_mut().plot.select_plot(i % 100);
        times.push(frame_time(&mut f));
    }
    assert_60_fps("results list", times);
}
