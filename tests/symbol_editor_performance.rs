//! Editing a large symbol and drawing a part with it stay fluid (feature 034, SC-007).
//!
//! The time threshold only holds for optimized builds:
//! `cargo test --release --test symbol_editor_performance -- --include-ignored`.

mod common;

use std::sync::Arc;

use common::*;
use eframe::egui::{self, Key, Modifiers, vec2};
use egui_kittest::kittest::Queryable;
use rigelspice::ui::view_tabs::ViewTab;
use rigelspice_core::external::ExternalDefinition;
use rigelspice_core::geometry::{GridPoint, Orientation};
use rigelspice_core::schematic::edit::place_component;
use rigelspice_core::schematic::{ComponentKind, ComponentParams, SymbolChoice};
use rigelspice_core::symbol::{Align, Item, Pin, Point, Symbol, format};

/// 500 items of every kind and 64 pins.
fn large() -> Symbol {
    let mut s = Symbol::new("large");
    for i in 0..500 {
        let (x, y) = ((i % 25) * 100 - 1200, (i / 25) * 100 - 1000);
        let (a, b) = (Point::new(x, y), Point::new(x + 80, y + 60));
        s.items.push(match i % 8 {
            0 => Item::Line { a, b },
            1 => Item::Rect { a, b, filled: true },
            2 => Item::Ellipse {
                a,
                b,
                filled: false,
            },
            3 => Item::Arc {
                a,
                b,
                start: 0,
                span: 3000,
            },
            4 => Item::Triangle {
                p: a,
                q: b,
                r: Point::new(x, y + 60),
                filled: true,
            },
            5 => Item::Coil { a, b },
            6 => Item::Zigzag { a, b },
            _ => Item::Text {
                at: a,
                text: "label".into(),
                size: 100,
                align: Align::Left,
            },
        });
    }
    for i in 0..64 {
        s.pins.push(Pin {
            name: format!("p{i}"),
            at: Point::new((i % 32) * 100 - 1600, if i < 32 { -1200 } else { 1200 }),
            label: Point::new(0, 20),
            align: Align::Top,
            show: true,
        });
    }
    s.validate().expect("a valid symbol");
    s
}

fn scroll(f: &mut Fixture, delta: f32) {
    f.harness.event(egui::Event::MouseWheel {
        unit: egui::MouseWheelUnit::Point,
        delta: vec2(0.0, delta),
        modifiers: Modifiers::NONE,
        phase: egui::TouchPhase::Move,
        source: egui::MouseWheelSource::Wheel,
    });
}

#[test]
#[cfg_attr(
    debug_assertions,
    ignore = "timing thresholds apply to optimized builds; run with cargo test --release --test symbol_editor_performance"
)]
fn editing_a_large_symbol_takes_less_than_a_frame() {
    let mut f = fixture();
    f.app_mut().symbols.doc.apply(|s| *s = large());
    f.key(Key::Num2, Modifiers::COMMAND);
    f.frames(3);

    let drawing: Vec<_> = (0..30).map(|_| frame_time(&mut f)).collect();
    assert_60_fps("drawing", drawing);

    let rect = f.app().symbols.state.canvas_rect.expect("canvas drawn");
    f.harness.event(egui::Event::PointerMoved(rect.center()));
    let mut zooming = Vec::new();
    for delta in [-60.0, 60.0] {
        for _ in 0..15 {
            scroll(&mut f, delta);
            zooming.push(frame_time(&mut f));
        }
    }
    assert_60_fps("zooming", zooming);

    // Dragging the whole symbol.
    f.key(Key::A, Modifiers::COMMAND);
    let state = &f.app().symbols.state;
    let from = state.view.to_screen(rect, vec2(-16.0, -12.0));
    f.harness.event(egui::Event::PointerMoved(from));
    f.harness.event(egui::Event::PointerButton {
        pos: from,
        button: egui::PointerButton::Primary,
        pressed: true,
        modifiers: Modifiers::NONE,
    });
    f.frames(1);
    let dragging = (1..=30)
        .map(|i| {
            f.harness
                .event(egui::Event::PointerMoved(from + vec2(4.0, 3.0) * i as f32));
            frame_time(&mut f)
        })
        .collect();
    f.harness.event(egui::Event::PointerButton {
        pos: from + vec2(120.0, 90.0),
        button: egui::PointerButton::Primary,
        pressed: false,
        modifiers: Modifiers::NONE,
    });
    f.frames(2);
    assert!(f.app().symbols.doc.can_undo());
    assert_60_fps("dragging", dragging);

    let mut switching = Vec::new();
    for tab in ["Schematics", "Symbol Editor"].into_iter().cycle().take(24) {
        f.harness.get_by_label(tab).click();
        switching.push(frame_time(&mut f));
        switching.push(frame_time(&mut f));
    }
    assert_eq!(f.app().view_tab, ViewTab::SymbolEditor);
    assert_60_fps("switching tabs", switching);
}

#[test]
#[cfg_attr(
    debug_assertions,
    ignore = "timing thresholds apply to optimized builds; run with cargo test --release --test symbol_editor_performance"
)]
fn parts_drawn_with_a_large_symbol_take_less_than_a_frame() {
    let dir = TempDir::new("symbol-speed");
    let path = dir.path().join("large.rsym");
    let symbol = large();
    format::save(&symbol, &path).expect("saved");

    // Reading the file is what choosing it in the gallery costs on the interface thread.
    let loading = (0..30)
        .map(|_| {
            let start = std::time::Instant::now();
            format::load(&path).expect("read");
            start.elapsed()
        })
        .collect();
    assert_60_fps("reading the file", loading);

    let mut f = fixture();
    let symbol = Arc::new(symbol);
    f.app_mut().doc.apply(|s| {
        let id = place_component(
            s,
            ComponentKind::SpiceLibrary,
            GridPoint::new(20, 20),
            Orientation::default(),
        );
        let component = s.component_mut(id).expect("placed");
        let ComponentParams::SpiceLibrary(device) = &mut component.params else {
            panic!("a library device");
        };
        let pins: Vec<String> = (1..=64).map(|i| i.to_string()).collect();
        let lines = vec![
            format!(".subckt wide {}", pins.join(" ")),
            "R1 1 2 1k".to_owned(),
            ".ends wide".to_owned(),
        ];
        let definition = ExternalDefinition::new("wide.lib", None, "wide", lines).expect("a part");
        device.set_definition(Arc::new(definition));
        device
            .set_file_symbol(symbol.clone(), (0..64).collect())
            .expect("drawn with the symbol");
        assert!(matches!(device.choice(), SymbolChoice::File(_)));
    });
    f.key(Key::F, Modifiers::NONE);
    f.frames(3);
    let drawing = (0..30).map(|_| frame_time(&mut f)).collect();
    assert_60_fps("schematic with the symbol", drawing);
}
