//! Timing tests for SC-006 and SC-009.
//!
//! The thresholds only hold for optimized builds, so every test is ignored in debug builds and
//! runs in the quality gate with:
//! `cargo test --release -p rigelspice-core --test performance -- --include-ignored`.

use std::collections::HashSet;
use std::time::{Duration, Instant};

use rigelspice_core::connectivity::Connectivity;
use rigelspice_core::geometry::{GridPoint, Orientation};
use rigelspice_core::measure::{Series, Window, amplitude, decimate, timing};
use rigelspice_core::netlist::generate_lenient;
use rigelspice_core::schematic::edit::{
    Selection, add_text_block, add_wire, move_items, place_component,
};
use rigelspice_core::schematic::{ComponentKind, Schematic, TextOrigin};
use rigelspice_core::spectrum::{WindowFunction, spectrum};
use rigelspice_core::units::Value;

/// 200 components of every kind in a 20 × 10 grid; 300 wires chain neighbors horizontally and
/// vertically.
fn big_schematic() -> Schematic {
    let mut s = Schematic::new("perf");
    // File components need a file; `file_components_performance` measures them.
    let kinds: Vec<ComponentKind> = ComponentKind::ALL
        .into_iter()
        .filter(|k| !k.is_file_component())
        .collect();
    // Every kind in turn, so that models, sense sources, subcircuits and expressions are all
    // generated (feature 002, SC-008). Terminals of the horizontal kinds stay on the rows that
    // the wires below connect.
    for row in 0..10 {
        for col in 0..20 {
            let kind = kinds[(row * 20 + col) as usize % kinds.len()];
            let id = place_component(
                &mut s,
                kind,
                GridPoint::new(col * 10, row * 10),
                Orientation::default(),
            );
            let params = &mut s.component_mut(id).unwrap().params;
            params.set("expr", Value::new("v(top) * v(bottom) + 1"));
        }
    }
    add_text_block(
        &mut s,
        GridPoint::new(0, 200),
        ".param rval=2k\n.model dpart D\n.tran 1u 1m",
        TextOrigin::User,
    );
    let mut wires = 0;
    'outer: for row in 0..10 {
        for col in 0..19 {
            // r(col).n at x+2 to r(col+1).p at x+8.
            let y = row * 10;
            add_wire(
                &mut s,
                &[
                    GridPoint::new(col * 10 + 2, y),
                    GridPoint::new(col * 10 + 8, y),
                ],
            )
            .unwrap();
            wires += 1;
            if wires == 190 {
                break 'outer;
            }
        }
    }
    for row in 0..9 {
        for col in 0..20 {
            if wires == 300 {
                break;
            }
            let x = col * 10 - 2;
            add_wire(
                &mut s,
                &[
                    GridPoint::new(x, row * 10),
                    GridPoint::new(x - 1, row * 10),
                    GridPoint::new(x - 1, row * 10 + 10),
                    GridPoint::new(x, row * 10 + 10),
                ],
            )
            .unwrap();
            wires += 1;
        }
    }
    assert_eq!(s.components.len(), 200);
    assert_eq!(s.wires.len(), 300);
    s
}

#[test]
#[cfg_attr(
    debug_assertions,
    ignore = "timing thresholds apply to optimized builds; run with cargo test --release -p rigelspice-core --test performance"
)]
fn editing_round_trip_is_fast_for_200_components() {
    let mut s = big_schematic();
    let sel = Selection {
        components: [s.components[57].id].into(),
        ..Selection::default()
    };
    let start = Instant::now();
    let conn = Connectivity::build(&s, &HashSet::new());
    let netlist = generate_lenient(&s);
    move_items(&mut s, &sel, GridPoint::new(0, 1));
    let elapsed = start.elapsed();
    assert!(!conn.nets.is_empty());
    // Ground has no line; each current-controlled source adds its sense source, and each
    // voltmeter its resistor.
    let count = |kinds: &[ComponentKind]| {
        s.components
            .iter()
            .filter(|c| kinds.contains(&c.kind()))
            .count()
    };
    assert_eq!(
        netlist.elements.len(),
        200 - count(&[
            ComponentKind::Ground,
            ComponentKind::ChassisGround,
            ComponentKind::DigitalGround,
        ]) + count(&[
            ComponentKind::Cccs,
            ComponentKind::Ccvs,
            ComponentKind::Voltmeter,
            // Feature 024: a symmetric transformer writes two lines, two mutual inductors
            // three and three of them six.
            ComponentKind::SymmetricTransformer,
        ]) + 2 * count(&[ComponentKind::MutualInductors])
            + 5 * count(&[ComponentKind::MutualInductors3])
    );
    assert!(!netlist.definitions.is_empty());
    // SC-009: visible within 100 ms; the model work must leave room for drawing.
    assert!(elapsed < Duration::from_millis(20), "{elapsed:?}");
}

#[test]
#[cfg_attr(
    debug_assertions,
    ignore = "timing thresholds apply to optimized builds; run with cargo test --release -p rigelspice-core --test performance"
)]
fn decimation_of_a_million_points_is_fast() {
    let n = 1_000_000;
    let xs: Vec<f64> = (0..n).map(|i| i as f64 * 1e-9).collect();
    let ys: Vec<f64> = xs.iter().map(|x| (x * 1e6).sin()).collect();
    let start = Instant::now();
    let out = decimate(&xs, &ys, (0.0, xs[n - 1]), 2000);
    let elapsed = start.elapsed();
    assert!(out.len() <= 4 * 2000 + 4);
    // SC-006: cursor dragging stays responsive on 1,000,000 points.
    assert!(elapsed < Duration::from_millis(10), "{elapsed:?}");
}

#[test]
#[cfg_attr(
    debug_assertions,
    ignore = "timing thresholds apply to optimized builds; run with cargo test --release -p rigelspice-core --test performance"
)]
fn measuring_a_million_points_is_fast() {
    let n = 1_000_000;
    let xs: Vec<f64> = (0..n).map(|i| i as f64 * 1e-8).collect();
    let ys: Vec<f64> = xs.iter().map(|x| (x * 1e5).sin()).collect();
    let start = Instant::now();
    let series = Series::new(&xs, &ys).unwrap();
    let window = Window::new(0.0, xs[n - 1], &series).unwrap();
    let a = amplitude(&series, window).unwrap();
    let t = timing(&series, window).unwrap();
    let elapsed = start.elapsed();
    assert!(a.peak_to_peak > 1.9 && t.period.is_ok());
    // SC-006: measurements follow a dragged cursor, within a fraction of the 100 ms allowed.
    assert!(elapsed < Duration::from_millis(30), "{elapsed:?}");
}

#[test]
#[cfg_attr(
    debug_assertions,
    ignore = "timing thresholds apply to optimized builds; run with cargo test --release -p rigelspice-core --test performance"
)]
fn the_spectrum_of_a_million_points_is_fast() {
    let n = 1_000_000;
    let xs: Vec<f64> = (0..n).map(|i| i as f64 * 1e-8).collect();
    let ys: Vec<f64> = xs.iter().map(|x| (x * 1e5).sin()).collect();
    let start = Instant::now();
    let series = Series::new(&xs, &ys).unwrap();
    let window = Window::new(0.0, xs[n - 1], &series).unwrap();
    let s = spectrum(&series, window, WindowFunction::Hann).unwrap();
    let elapsed = start.elapsed();
    assert!(s.amplitudes.len() > 1_000_000);
    // SC-007.
    assert!(elapsed < Duration::from_secs(2), "{elapsed:?}");
}
