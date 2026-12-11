//! Probing nets and parts stays fluid (spec 028, FR-010).
//!
//! The time threshold only holds for optimized builds, so the test is ignored in debug builds:
//! `cargo test --release --test probe_performance -- --include-ignored`.

mod common;

use common::{Fixture, assert_60_fps, fixture_with_size, frame_time, simulate};
use rigelspice_core::geometry::{GridPoint, Orientation};
use rigelspice_core::schematic::edit::{add_label, add_text_block, add_wire, place_component};
use rigelspice_core::schematic::{ComponentKind, NodeName, TextOrigin};
use rigelspice_core::sim::{AnalysisKind, PlotData, Quantity, ResultSet, Vector, VectorData};

const NETS: i32 = 40;

fn at(i: i32) -> GridPoint {
    GridPoint::new((i % 5) * 20 + 12, (i / 5) * 8)
}

fn circuit() -> Fixture {
    let mut f = fixture_with_size(1600.0, 1000.0);
    f.app_mut().doc.apply(|s| {
        for i in 0..NETS {
            let p = at(i);
            place_component(s, ComponentKind::Resistor, p, Orientation::default());
            let pin = GridPoint::new(p.x - 2, p.y);
            add_label(
                s,
                pin,
                NodeName::new(&format!("a{i}")).expect("a valid name"),
            );
            add_wire(s, &[pin, GridPoint::new(pin.x - 8, pin.y)]).expect("wire");
        }
        add_text_block(s, GridPoint::new(0, 50), ".tran 1u 1m", TextOrigin::User);
    });
    let samples = 5000;
    let wave = |name: String, i: i32| Vector {
        name,
        quantity: Quantity::Voltage,
        data: VectorData::Real(
            (0..samples)
                .map(|k| (f64::from(k) * 0.01 + f64::from(i)).sin())
                .collect(),
        ),
    };
    let results = ResultSet {
        plots: vec![PlotData {
            name: "Transient".into(),
            analysis: AnalysisKind::Transient,
            scale: Vector {
                name: "time".into(),
                quantity: Quantity::Time,
                data: VectorData::Real((0..samples).map(f64::from).collect()),
            },
            vectors: (0..NETS).map(|i| wave(format!("v(a{i})"), i)).collect(),
        }],
    };
    simulate(&mut f, results);
    f.app_mut().plot.selected.clear();
    f.app_mut().canvas.fit_request = true;
    f.frames(4);
    f
}

#[test]
#[cfg_attr(debug_assertions, ignore = "the time limit holds for optimized builds")]
fn probing_one_net_after_another_keeps_the_frame_time() {
    let mut f = circuit();
    let mut times = Vec::new();
    for round in 0..120 {
        let i = round % NETS;
        let wire = GridPoint::new(at(i).x - 6, at(i).y);
        let pos = f.grid_to_screen(wire);
        f.harness.hover_at(pos);
        times.push(frame_time(&mut f));
        // The click moves the probe: its trace comes in, the one before goes.
        f.click_at(pos);
        times.push(frame_time(&mut f));
    }
    assert_eq!(
        f.app().canvas.meters.net_glows.len(),
        1,
        "the last net is probed"
    );
    assert_60_fps("probing nets", times);
}

#[test]
#[cfg_attr(debug_assertions, ignore = "the time limit holds for optimized builds")]
fn moving_the_pointer_over_forty_traces_keeps_the_frame_time() {
    let mut f = circuit();
    for i in 0..NETS {
        f.app_mut().plot.selected.show(format!("v(a{i})"));
    }
    f.frames(4);
    let frame = *f.app().plot.panes()[0].transform.frame();
    let mut times = Vec::new();
    for round in 0..120 {
        // A sweep across the plot, back and forth, with a slow drift down it.
        let t = f64::from(round) / 120.0;
        let x = frame.min.x + frame.width() * (0.5 + 0.45 * (t * 40.0).sin() as f32);
        let y = frame.min.y + frame.height() * (0.1 + 0.8 * t as f32);
        f.harness.hover_at(eframe::egui::pos2(x, y));
        times.push(frame_time(&mut f));
    }
    assert_60_fps("pointing at traces", times);
}
