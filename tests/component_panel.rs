//! Feature 002, US1: the icon component panel (contracts/ui.md, "Component panel").

mod common;

use common::{FakeDialogs, FakeSimulator, Fixture, fixture, fixture_with_size};
use eframe::egui::accesskit::Toggled;
use eframe::egui::{self, Key, Modifiers, PanelState, Rect, vec2};
use egui_kittest::Harness;
use egui_kittest::kittest::{NodeT, Queryable};
use rigelspice::app::RigelApp;
use rigelspice::ui::canvas::{PlaceKind, Tool};
use rigelspice::ui::component_bar::{PanelGroup, PanelItem};
use rigelspice_core::geometry::GridPoint;
use rigelspice_core::schematic::ComponentKind;

/// Every item of the panel, in display order.
fn all_items() -> Vec<PanelItem> {
    PanelGroup::ALL.iter().flat_map(|g| g.items()).collect()
}

fn rect_of(f: &Fixture, name: &str) -> Rect {
    f.harness.get_by_label(name).rect()
}

/// The names of the items shown as selected.
fn selected(f: &Fixture) -> Vec<&'static str> {
    all_items()
        .into_iter()
        .map(PanelItem::name)
        .filter(|name| {
            let node = f.harness.get_by_label(name);
            node.accesskit_node().toggled() == Some(Toggled::True)
        })
        .collect()
}

fn click_item(f: &mut Fixture, name: &str) {
    let center = rect_of(f, name).center();
    f.click_at(center);
}

#[test]
fn every_kind_is_offered_exactly_once() {
    let items = all_items();
    for kind in ComponentKind::ALL {
        let wanted = PanelItem::Place(PlaceKind::Component(kind));
        assert_eq!(
            items.iter().filter(|i| **i == wanted).count(),
            1,
            "{kind:?}"
        );
    }
    let paintings = PanelGroup::Paintings.items().len();
    assert_eq!(
        items.len(),
        ComponentKind::ALL.len() + 4 + paintings,
        "plus 4 tools and the paintings"
    );
}

#[test]
fn items_are_icons_with_accessible_names_under_group_headings() {
    let f = fixture();
    for group in PanelGroup::ALL {
        let shown = f.harness.query_by_label(group.title()).is_some();
        assert_eq!(shown, !group.items().is_empty(), "{}", group.title());
    }
    for item in all_items() {
        let rect = rect_of(&f, item.name());
        assert_eq!(rect.size(), vec2(40.0, 40.0), "{}", item.name());
    }
    // No written names beside the icons: each name belongs to its button only.
    assert_eq!(f.harness.query_all_by_label("Resistor").count(), 1);
}

#[test]
fn groups_are_in_order_and_items_wrap_six_per_row() {
    let f = fixture();
    let names: Vec<&str> = PanelGroup::Tools
        .items()
        .into_iter()
        .map(PanelItem::name)
        .collect();
    assert_eq!(
        names,
        [
            "Select",
            "Wire",
            "Node Label",
            "Voltmeter",
            "Ammeter",
            "Text Block"
        ]
    );
    let tops: Vec<f32> = names.iter().map(|n| rect_of(&f, n).top()).collect();
    // Six to a row: the six tools share one row.
    assert!(tops.iter().all(|&y| y == tops[0]), "one row: {tops:?}");
    assert!(rect_of(&f, "Resistor").top() > tops[0]);
    // The thirteen passives wrap after the sixth.
    let passives: Vec<f32> = PanelGroup::Passives
        .items()
        .into_iter()
        .map(|item| rect_of(&f, item.name()).top())
        .collect();
    assert_eq!(passives.len(), 13);
    assert!(
        passives[..6].iter().all(|&y| y == passives[0]),
        "one row: {passives:?}"
    );
    assert!(passives[6] > passives[0], "wraps: {passives:?}");
}

/// The room left between the last button of a full row and the panel's right edge.
fn full_row_gap(window_width: f32, sixth: Rect) -> f32 {
    // The test harness puts the application inside a margin of its own.
    const HARNESS_MARGIN: f32 = 8.0;
    window_width - HARNESS_MARGIN - sixth.right()
}

#[test]
fn a_full_row_fills_the_panel_width() {
    let f = fixture_with_size(1280.0, 820.0);
    let sixth = PanelGroup::Passives.items()[5].name();
    // Only the panel frame's own margin is left on the right.
    let gap = full_row_gap(1280.0, rect_of(&f, sixth));
    assert!((0.0..=8.0).contains(&gap), "{gap} points left unused");
}

#[test]
fn a_stored_panel_width_does_not_narrow_the_panel() {
    // Older versions had a 190-point panel, and egui keeps that width between sessions.
    let app = RigelApp::new(
        Box::new(FakeSimulator::default()),
        Box::new(FakeDialogs::default()),
        common::settings(),
    );
    let mut seeded = false;
    let mut harness = Harness::builder()
        .with_size(vec2(1280.0, 820.0))
        .with_accessibility_check(false)
        .build_ui_state(
            move |ui: &mut egui::Ui, app: &mut RigelApp| {
                if !seeded {
                    let id = ui.scope_id().with("component_bar");
                    let outer_rect =
                        Rect::from_min_size(egui::pos2(1090.0, 0.0), vec2(190.0, 800.0));
                    ui.data_mut(|d| d.insert_persisted(id, PanelState { outer_rect }));
                    seeded = true;
                }
                app.show(ui);
            },
            app,
        );
    harness.run_steps(2);
    let passives = PanelGroup::Passives.items();
    let first = harness.get_by_label(passives[0].name()).rect();
    let sixth = harness.get_by_label(passives[5].name()).rect();
    assert_eq!(first.top(), sixth.top(), "six to a row");
    assert!(full_row_gap(1280.0, sixth) <= 8.0, "{sixth:?}");
}

#[test]
fn components_and_tools_are_visible_without_scrolling_at_1280_by_720() {
    let f = fixture_with_size(1280.0, 720.0);
    // The status bar takes the bottom of the window.
    let window = Rect::from_min_max(egui::pos2(0.0, 0.0), egui::pos2(1280.0, 695.0));
    let items: Vec<PanelItem> = PanelGroup::ALL
        .into_iter()
        .filter(|g| *g != PanelGroup::Paintings)
        .flat_map(PanelGroup::items)
        .collect();
    assert_eq!(items.len(), 50, "46 components and 4 tools");
    for item in items {
        let rect = rect_of(&f, item.name());
        assert!(window.contains_rect(rect), "{}: {rect:?}", item.name());
    }
}

#[test]
fn paintings_are_reached_by_scrolling_a_short_window_and_fit_a_taller_one() {
    let items = PanelGroup::Paintings.items();
    let f = fixture_with_size(1280.0, 900.0);
    let window = Rect::from_min_max(egui::pos2(0.0, 0.0), egui::pos2(1280.0, 875.0));
    for item in &items {
        let rect = rect_of(&f, item.name());
        assert!(window.contains_rect(rect), "{}: {rect:?}", item.name());
    }
    let mut f = fixture_with_size(1280.0, 720.0);
    let panel = rect_of(&f, "Resistor").center();
    f.harness.event(egui::Event::PointerMoved(panel));
    f.harness.event(egui::Event::MouseWheel {
        unit: egui::MouseWheelUnit::Point,
        delta: vec2(0.0, -2000.0),
        modifiers: Modifiers::NONE,
        phase: egui::TouchPhase::Move,
        source: egui::MouseWheelSource::Wheel,
    });
    f.frames(30);
    let window = Rect::from_min_max(egui::pos2(0.0, 0.0), egui::pos2(1280.0, 695.0));
    for item in &items {
        let rect = rect_of(&f, item.name());
        assert!(window.contains_rect(rect), "{}: {rect:?}", item.name());
    }
}

#[test]
fn click_then_canvas_click_places_the_component() {
    let mut f = fixture();
    click_item(&mut f, "Capacitor");
    assert_eq!(selected(&f), ["Capacitor"]);
    let at = GridPoint::new(14, 10);
    let pos = f.grid_to_screen(at);
    f.click_at(pos);
    let c = f.app().doc.schematic.component_by_designator("C1");
    assert_eq!(c.expect("C1 placed").position, at);
}

#[test]
fn dragging_an_icon_places_the_component_where_dropped() {
    let mut f = fixture();
    let from = rect_of(&f, "Inductor").center();
    let at = GridPoint::new(16, 12);
    let to = f.grid_to_screen(at);
    f.drag(from, to, Modifiers::NONE);
    let l = f.app().doc.schematic.component_by_designator("L1");
    assert_eq!(l.expect("L1 placed").position, at);
}

#[test]
fn exactly_one_item_is_selected_and_it_follows_the_tool() {
    let mut f = fixture();
    assert_eq!(selected(&f), ["Select"]);
    click_item(&mut f, "Resistor");
    assert_eq!(selected(&f), ["Resistor"]);
    click_item(&mut f, "Resistor");
    assert_eq!(selected(&f), ["Select"], "clicking again cancels");
    assert_eq!(f.app().canvas.tool.0, Tool::Select);
    f.key(Key::W, Modifiers::NONE);
    assert_eq!(selected(&f), ["Wire"]);
    f.key(Key::N, Modifiers::NONE);
    assert_eq!(selected(&f), ["Node Label"]);
    f.key(Key::Escape, Modifiers::NONE);
    assert_eq!(selected(&f), ["Select"]);
    click_item(&mut f, "Wire");
    assert_eq!(selected(&f), ["Wire"]);
    click_item(&mut f, "Node Label");
    assert_eq!(selected(&f), ["Node Label"]);
    click_item(&mut f, "Select");
    assert_eq!(selected(&f), ["Select"]);
}

#[test]
fn a_focused_item_activates_from_the_keyboard() {
    let mut f = fixture();
    f.harness.get_by_label("Ground").focus();
    f.frames(2);
    f.key(Key::Enter, Modifiers::NONE);
    assert_eq!(selected(&f), ["Ground"]);
}

#[test]
fn hovering_shows_the_name_and_shortcut() {
    let mut f = fixture();
    for (name, tooltip) in [
        ("Wire", "Wire (W)"),
        ("Node Label", "Node Label (N)"),
        ("Select", "Select (Esc)"),
        ("Resistor", "Resistor (R)"),
    ] {
        let before = f.harness.query_all_by_label(tooltip).count();
        let center = rect_of(&f, name).center();
        f.harness.event(egui::Event::PointerMoved(center));
        f.frames(60);
        assert!(
            f.harness.query_all_by_label(tooltip).count() > before,
            "{tooltip}"
        );
        // Move away so that the tooltip closes.
        f.harness
            .event(egui::Event::PointerMoved(egui::pos2(300.0, 500.0)));
        f.frames(30);
    }
}

#[test]
fn the_last_item_is_reachable_in_the_smallest_window() {
    let mut f = fixture_with_size(640.0, 420.0);
    let last = all_items().last().expect("items").name();
    let over = rect_of(&f, "Resistor").center();
    f.harness.event(egui::Event::PointerMoved(over));
    for _ in 0..20 {
        f.harness.event(egui::Event::MouseWheel {
            unit: egui::MouseWheelUnit::Point,
            delta: vec2(0.0, -100.0),
            phase: egui::TouchPhase::Move,
            source: egui::MouseWheelSource::Wheel,
            modifiers: Modifiers::NONE,
        });
        f.frames(2);
    }
    f.frames(30);
    let rect = rect_of(&f, last);
    assert!(rect.bottom() <= 400.0 && rect.top() >= 0.0, "{rect:?}");
}

#[test]
fn the_meters_replace_the_probe_tool() {
    let mut f = fixture();
    assert!(f.harness.query_by_label("Probe").is_none());
    // Feature 024: `P` attaches the meters (the voltmeter first), not a probe tool.
    f.key(Key::P, Modifiers::NONE);
    assert!(
        matches!(
            &f.app().canvas.tool.0,
            Tool::Place {
                kind: PlaceKind::Component(ComponentKind::Voltmeter),
                ..
            }
        ),
        "P attaches a voltmeter"
    );
    f.key(Key::Escape, Modifiers::NONE);
    assert_eq!(f.app().canvas.tool.0, Tool::Select);
    click_item(&mut f, "Voltmeter");
    assert_eq!(selected(&f), ["Voltmeter"]);
    let pos = f.grid_to_screen(GridPoint::new(14, 10));
    f.click_at(pos);
    assert!(
        f.app()
            .doc
            .schematic
            .component_by_designator("VM1")
            .is_some()
    );
}

/// Feature 038, `contracts/ui.md`: the three grounds, their tooltips and what a click attaches.
#[test]
fn the_three_grounds_are_offered_side_by_side() {
    let wanted = [
        (ComponentKind::Ground, "Ground", "Ground (G)"),
        (
            ComponentKind::ChassisGround,
            "Chassis Ground",
            "Chassis Ground (G, press 2 times)",
        ),
        (
            ComponentKind::DigitalGround,
            "Digital Ground",
            "Digital Ground (G, press 3 times)",
        ),
    ];
    let items: Vec<PanelItem> = PanelGroup::Passives.items()[4..7].to_vec();
    for (item, (_, name, tooltip)) in items.iter().zip(wanted) {
        assert_eq!(item.name(), name);
        assert_eq!(item.tooltip(), tooltip);
    }
    let mut f = fixture();
    for (kind, name, _) in wanted {
        click_item(&mut f, name);
        assert_eq!(selected(&f), [name]);
        assert!(
            matches!(
                f.app().canvas.tool.0,
                Tool::Place { kind: PlaceKind::Component(k), .. } if k == kind
            ),
            "{name}"
        );
    }
}
