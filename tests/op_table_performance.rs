//! The operating-point table stays fluid with hundreds of rows (spec 029, SC-006).
//!
//! The time threshold only holds for optimized builds:
//! `cargo test --release --test op_table_performance -- --include-ignored`.

mod common;

use common::{assert_60_fps, fixture_with_settings, frame_time, simulate};
use eframe::egui::{self, Modifiers, vec2};
use rigelspice::settings::Settings;
use rigelspice::ui::op_table::model::Column;
use rigelspice_core::sim::{AnalysisKind, PlotData, Quantity, ResultSet, Vector, VectorData};

fn vector(name: String, quantity: Quantity, value: f64) -> Vector {
    Vector {
        name,
        quantity,
        data: VectorData::Real(vec![value]),
    }
}

/// An operating point of 300 signals, labeled nodes and source currents.
fn big_op() -> ResultSet {
    let mut vectors: Vec<Vector> = (1..300)
        .map(|i| {
            if i % 3 == 0 {
                vector(format!("i(v{i})"), Quantity::Current, f64::from(i) * -1e-6)
            } else {
                vector(
                    format!("v(node{i})"),
                    Quantity::Voltage,
                    f64::from(i) * 1e-3,
                )
            }
        })
        .collect();
    let scale = vector("v(node0)".into(), Quantity::Voltage, 1.0);
    vectors.push(vector("v(last)".into(), Quantity::Voltage, 5.0));
    ResultSet {
        plots: vec![PlotData {
            name: "Operating Point".into(),
            analysis: AnalysisKind::Op,
            scale,
            vectors,
        }],
    }
}

#[test]
#[cfg_attr(
    debug_assertions,
    ignore = "timing thresholds apply to optimized builds; run with cargo test --release --test op_table_performance"
)]
fn three_hundred_rows_scroll_filter_and_order_within_a_frame() {
    let mut f = fixture_with_settings(Settings {
        bottom_height: 400.0,
        ..Settings::default()
    });
    common::draw_labeled(&mut f);
    simulate(&mut f, big_op());
    f.frames(3);
    // The last run's table is open on its tab; a reference makes it wider still.
    f.app_mut().op_table.reference = Some(rigelspice::ui::op_table::model::Reference::new(&[], ""));
    f.frames(2);

    let mut times = Vec::new();
    let canvas = f.app().canvas.canvas_rect.expect("canvas drawn");
    let over = egui::pos2(300.0, canvas.bottom() + 150.0);
    f.harness.event(egui::Event::PointerMoved(over));
    for delta in [300.0, -300.0] {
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
    for text in ["n", "no", "nod", "node1", "", "v("] {
        f.app_mut().op_table.filter = text.to_owned();
        times.push(frame_time(&mut f));
    }
    f.app_mut().op_table.filter.clear();
    for i in 0..20 {
        let direction = if i % 2 == 0 {
            rigelspice::ui::op_table::model::Direction::Ascending
        } else {
            rigelspice::ui::op_table::model::Direction::Descending
        };
        let column = if i % 4 < 2 {
            Column::Value
        } else {
            Column::Name
        };
        f.app_mut().op_table.order = Some((column, direction));
        times.push(frame_time(&mut f));
    }
    for i in 0..20 {
        f.app_mut().op_table.selected = Some(format!("v(node{})", 1 + i));
        times.push(frame_time(&mut f));
    }
    assert_60_fps("operating-point table", times);
}
