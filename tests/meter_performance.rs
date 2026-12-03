//! Selecting, pointing at and moving meters stays fluid (spec 018, SC-005).
//!
//! The time threshold only holds for optimized builds, so the test is ignored in debug builds:
//! `cargo test --release --test meter_performance -- --include-ignored`.

mod common;

use std::time::{Duration, Instant};

use common::{Fixture, fixture_with_size, simulate};
use rigelspice_core::geometry::{GridPoint, Orientation};
use rigelspice_core::schematic::edit::{add_text_block, add_wire, place_component};
use rigelspice_core::schematic::{ComponentKind, TextOrigin};
use rigelspice_core::sim::{AnalysisKind, PlotData, Quantity, ResultSet, Vector, VectorData};

const METERS: i32 = 20;
const SIGNALS: usize = 40;

fn at(i: i32) -> GridPoint {
    GridPoint::new((i % 5) * 10, (i / 5) * 8)
}

fn circuit() -> Fixture {
    let mut f = fixture_with_size(1600.0, 1000.0);
    f.app_mut().doc.apply(|s| {
        for i in 0..METERS {
            place_component(s, ComponentKind::Voltmeter, at(i), Orientation::default());
            let p = at(i);
            let pin = |x: i32, y: i32| GridPoint::new(p.x + x, p.y + y);
            add_wire(s, &[pin(-2, 0), pin(-2, 3), pin(2, 3), pin(2, 0)]).expect("wire");
        }
        add_text_block(s, GridPoint::new(0, 40), ".tran 1u 1m", TextOrigin::User);
    });
    let samples = 1000;
    let vector = |name: String| Vector {
        name,
        quantity: Quantity::Voltage,
        data: VectorData::Real((0..samples).map(|i| (f64::from(i) * 0.05).sin()).collect()),
    };
    let names = (1..=METERS)
        .map(|i| format!("v(vm{i})"))
        .chain((METERS as usize..SIGNALS).map(|i| format!("v(s{i})")));
    let results = ResultSet {
        plots: vec![PlotData {
            name: "Transient".into(),
            analysis: AnalysisKind::Transient,
            scale: Vector {
                name: "time".into(),
                quantity: Quantity::Time,
                data: VectorData::Real((0..samples).map(f64::from).collect()),
            },
            vectors: names.map(vector).collect(),
        }],
    };
    simulate(&mut f, results);
    for i in 1..=METERS {
        f.app_mut().plot.selected.show(format!("v(vm{i})"));
    }
    for i in METERS as usize..SIGNALS {
        f.app_mut().plot.selected.show(format!("v(s{i})"));
    }
    f.app_mut().canvas.fit_request = true;
    f.frames(4);
    f
}

#[test]
#[cfg_attr(debug_assertions, ignore = "the time limit holds for optimized builds")]
fn selecting_pointing_and_moving_meters_keep_the_frame_time() {
    let mut f = circuit();
    let mut times: Vec<Duration> = Vec::new();
    let mut frame = |f: &mut Fixture| {
        let start = Instant::now();
        f.harness.step();
        times.push(start.elapsed());
    };
    for round in 0..120 {
        let meter = at(round % METERS);
        let pos = f.grid_to_screen(meter);
        f.harness.hover_at(pos);
        frame(&mut f);
        if round % 3 == 0 {
            f.click_at(pos);
        }
        if round % 4 == 0 {
            f.app_mut().doc.apply(|s| s.components[0].position.x += 1);
        }
        frame(&mut f);
    }
    times.sort();
    let p95 = times[times.len() * 95 / 100];
    assert!(p95 <= Duration::from_micros(16_700), "p95 {p95:?}");
}
