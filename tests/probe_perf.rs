//! Probing stays fluid (constitution, Principle X; spec 015, SC-006).
//!
//! A chain of resistors gives many nets to probe, and the results carry 100 displayed signals of
//! thousands of samples each. The frames of the clicks that add and remove probes, and of the
//! pointer moving over the markers, must take at most a frame at the 95th percentile.
//!
//! The time threshold only holds for optimized builds, so the test is ignored in debug builds:
//! `cargo test --release --test probe_perf -- --include-ignored`.

mod common;

use common::{assert_60_fps, fixture_with_size, frame_time};
use eframe::egui::{self, Key, Modifiers};
use rigelspice_core::connectivity::Connectivity;
use rigelspice_core::geometry::{GridPoint, Orientation};
use rigelspice_core::netlist::writer::text_tokens;
use rigelspice_core::schematic::edit::{add_text_block, place_component};
use rigelspice_core::schematic::{ComponentKind, TextOrigin};
use rigelspice_core::sim::{AnalysisKind, PlotData, Quantity, ResultSet, Vector, VectorData};

/// Resistors in the chain, so one net less than twice as many pins.
const RESISTORS: i32 = 20;
/// Signals in the results, all displayed.
const SIGNALS: usize = 40;
/// Samples of each signal.
const SAMPLES: usize = 1_000;

fn vector(name: String, phase: f64) -> Vector {
    Vector {
        name,
        quantity: Quantity::Voltage,
        data: VectorData::Real(
            (0..SAMPLES)
                .map(|i| (i as f64 * 0.01 + phase).sin())
                .collect(),
        ),
    }
}

/// Prints the median and the slowest frames of a phase.
fn report(what: &str, times: &[std::time::Duration]) {
    let mut sorted = times.to_vec();
    sorted.sort_unstable();
    let p95 = sorted[(sorted.len() * 95).div_ceil(100) - 1];
    println!(
        "{what}: median {:?}, 95th percentile {p95:?}, slowest {:?}",
        sorted[sorted.len() / 2],
        sorted[sorted.len() - 1]
    );
}

#[test]
#[cfg_attr(
    debug_assertions,
    ignore = "timing thresholds apply to optimized builds; run with cargo test --release --test probe_perf"
)]
fn adding_and_removing_probes_takes_less_than_a_frame() {
    let mut f = fixture_with_size(1600.0, 1000.0);
    f.app_mut().doc.apply(|s| {
        for i in 0..RESISTORS {
            place_component(
                s,
                ComponentKind::Resistor,
                GridPoint::new(4 * i, 0),
                Orientation::default(),
            );
        }
        add_text_block(s, GridPoint::new(0, 8), ".tran 1u 5m", TextOrigin::User);
    });
    let s = &f.app().doc.schematic;
    let conn = Connectivity::build(s, &text_tokens(s));
    let nets: Vec<(String, GridPoint)> = conn
        .nets
        .iter()
        .filter(|n| n.generated)
        .map(|n| (n.name.to_ascii_lowercase(), n.points[0]))
        .collect();
    assert!(nets.len() >= 15, "{} nets", nets.len());

    // The unlabeled nets are in the results, and so are filler signals up to 100 in all.
    let mut vectors: Vec<Vector> = nets
        .iter()
        .enumerate()
        .map(|(i, (name, _))| vector(format!("v({name})"), i as f64))
        .collect();
    let fill = SIGNALS.saturating_sub(vectors.len());
    vectors.extend((0..fill).map(|i| vector(format!("v(fill{i})"), i as f64)));
    let results = ResultSet {
        plots: vec![PlotData {
            name: "Transient Analysis".into(),
            analysis: AnalysisKind::Transient,
            scale: Vector {
                name: "time".into(),
                quantity: Quantity::Time,
                data: VectorData::Real((0..SAMPLES).map(|i| i as f64 * 1e-6).collect()),
            },
            vectors,
        }],
    };
    common::simulate(&mut f, results);
    // Every signal of the list is displayed, as the requirement asks.
    let names: Vec<String> = f.app().shown_results().unwrap().plots[0]
        .vectors
        .iter()
        .map(|v| v.name.clone())
        .collect();
    f.app_mut().plot.selected.show_all(names);
    f.app_mut().canvas.fit_request = true;
    f.frames(4);
    f.key(Key::P, Modifiers::NONE);

    // The same pointer moves without any probe, to tell what the plot costs by itself.
    let mut baseline = Vec::new();
    for (_, at) in &nets {
        let pos = f.grid_to_screen(*at);
        f.harness.event(egui::Event::PointerMoved(pos));
        baseline.push(frame_time(&mut f));
    }
    report("no probes, pointer moving", &baseline);
    let mut times = Vec::new();
    // Adding every probe: the frame of each click.
    for (_, at) in &nets {
        let pos = f.grid_to_screen(*at);
        f.harness.event(egui::Event::PointerMoved(pos));
        f.frames(1);
        for pressed in [true, false] {
            f.harness.event(egui::Event::PointerButton {
                pos,
                button: egui::PointerButton::Primary,
                pressed,
                modifiers: Modifiers::NONE,
            });
            times.push(frame_time(&mut f));
        }
    }
    report("adding", &times);
    assert_eq!(
        f.app().probes().probes().len(),
        nets.len(),
        "every net probed"
    );
    let added = times.len();
    // The pointer moving over the markers.
    for round in 0..3 {
        for (_, at) in nets.iter().rev() {
            let pos = f.grid_to_screen(*at) + egui::vec2(round as f32, 0.0);
            f.harness.event(egui::Event::PointerMoved(pos));
            times.push(frame_time(&mut f));
        }
    }
    report("hovering", &times[added..]);
    let hovered = times.len();
    // Removing them again.
    for (_, at) in &nets {
        let pos = f.grid_to_screen(*at);
        f.harness.event(egui::Event::PointerMoved(pos));
        f.frames(1);
        for pressed in [true, false] {
            f.harness.event(egui::Event::PointerButton {
                pos,
                button: egui::PointerButton::Primary,
                pressed,
                modifiers: Modifiers::NONE,
            });
            times.push(frame_time(&mut f));
        }
    }
    report("removing", &times[hovered..]);
    assert!(f.app().probes().is_empty(), "every probe removed");
    assert_60_fps("probing with 100 displayed signals", times);
}
