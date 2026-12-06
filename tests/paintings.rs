//! Feature 007: paintings in the user interface (contracts/ui.md).

mod common;

use std::path::PathBuf;

use common::{Fixture, TempDir, fixture_with_size};
use eframe::egui::accesskit::{Role, Toggled};
use eframe::egui::{Key, Modifiers, Pos2, vec2};
use egui_kittest::kittest::{NodeT, Queryable};
use rigelspice::ui::canvas::Tool;
use rigelspice::ui::component_bar::PanelGroup;
use rigelspice::ui::painting::dialog::PaintingDialog;
use rigelspice_core::document::Document;
use rigelspice_core::geometry::{GridPoint, Orientation};
use rigelspice_core::painting::{
    Alpha, Angle, ArcSpan, ArcStart, Area, Fill, FillPattern, HeadSize, HeadStyle, Ink, InkColor,
    LineStyle, LineWidth, PaintPoint, Picture, Shape, Stroke, TextSize,
};
use rigelspice_core::schematic::ComponentKind;
use rigelspice_core::schematic::edit::{add_painting, add_wire, place_component};

const SHAPES: [&str; 6] = [
    "Line",
    "Arrow",
    "Ellipse",
    "filled Ellipse",
    "Rectangle",
    "filled Rectangle",
];

fn g(x: i32, y: i32) -> GridPoint {
    GridPoint::new(x, y)
}

fn u(x: i32, y: i32) -> PaintPoint {
    PaintPoint::from_grid(g(x, y))
}

fn choose(f: &mut Fixture, name: &str) {
    let center = f.harness.get_by_label(name).rect().center();
    f.click_at(center);
}

fn is_chosen(f: &Fixture, name: &str) -> bool {
    f.harness.get_by_label(name).accesskit_node().toggled() == Some(Toggled::True)
}

fn click_grid(f: &mut Fixture, p: GridPoint) {
    let pos = f.grid_to_screen(p);
    f.click_at(pos);
}

fn place(f: &mut Fixture, tool: &str, from: GridPoint, to: GridPoint) {
    choose(f, tool);
    click_grid(f, from);
    click_grid(f, to);
}

fn shapes(f: &Fixture) -> Vec<Shape> {
    f.app()
        .doc
        .schematic
        .paintings
        .iter()
        .map(|p| p.shape.clone())
        .collect()
}

fn rectangle(from: GridPoint, to: GridPoint, filled: bool) -> Shape {
    Shape::Rectangle {
        area: Area::new(PaintPoint::from_grid(from), PaintPoint::from_grid(to)),
        stroke: Stroke::default(),
        fill: Fill {
            enabled: filled,
            ..Fill::default()
        },
    }
}

/// The entries of the group, in panel order.
const GROUP: [&str; 9] = [
    "Line",
    "Arrow",
    "Text",
    "Ellipse",
    "filled Ellipse",
    "Rectangle",
    "filled Rectangle",
    "Elliptic Arc",
    "Image",
];

/// Adds paintings straight to the document.
fn add(f: &mut Fixture, list: &[Shape]) {
    for shape in list {
        let shape = shape.clone();
        f.app_mut()
            .doc
            .apply(|s| add_painting(s, shape))
            .expect("a valid shape");
    }
    f.frames(2);
}

fn add_resistor(f: &mut Fixture, at: GridPoint) {
    f.app_mut().doc.apply(|s| {
        place_component(s, ComponentKind::Resistor, at, Orientation::default());
    });
    f.frames(2);
}

fn selected_counts(f: &Fixture) -> (usize, usize) {
    let selection = &f.app().canvas.selection;
    (selection.components.len(), selection.paintings.len())
}

/// A window high enough to show the paintings, which come last in the panel.
fn tall_fixture() -> Fixture {
    fixture_with_size(1280.0, 900.0)
}

// ---------------------------------------------------------------- US1

#[test]
fn the_paintings_group_comes_last() {
    let f = tall_fixture();
    let titles: Vec<&str> = PanelGroup::ALL.into_iter().map(PanelGroup::title).collect();
    assert_eq!(titles[titles.len() - 2..], ["File components", "Paintings"]);
    let names: Vec<&str> = PanelGroup::Paintings
        .items()
        .into_iter()
        .map(|item| item.name())
        .collect();
    assert_eq!(names, GROUP);
    let heading = f.harness.get_by_label("Paintings").rect();
    assert!(heading.top() > f.harness.get_by_label("Controlled").rect().bottom());
    let mut last = None;
    for item in PanelGroup::Paintings.items() {
        assert_eq!(item.tooltip(), item.name());
        let rect = f.harness.get_by_label(item.name()).rect();
        assert_eq!(rect.size(), vec2(40.0, 40.0));
        assert!(rect.top() > heading.bottom() - 1.0);
        // Reading order.
        let key = (rect.top() as i32, rect.left() as i32);
        assert!(last < Some(key), "{}", item.name());
        last = Some(key);
    }
}

#[test]
fn choosing_a_painting_tool_selects_it_and_choosing_again_cancels() {
    let mut f = tall_fixture();
    for name in SHAPES {
        choose(&mut f, name);
        assert!(is_chosen(&f, name), "{name}");
        assert!(!is_chosen(&f, "Select"));
        choose(&mut f, name);
        assert!(!is_chosen(&f, name), "{name}");
        assert_eq!(f.app().canvas.tool.0, Tool::Select);
    }
}

#[test]
fn two_clicks_place_each_shape_on_the_grid() {
    let mut f = tall_fixture();
    for (i, name) in SHAPES.into_iter().enumerate() {
        let x = 4 + 10 * i as i32;
        place(&mut f, name, g(x, 4), g(x + 6, 10));
        choose(&mut f, name);
    }
    let found = shapes(&f);
    assert_eq!(found.len(), 6);
    assert!(
        matches!(found[0], Shape::Line { a, b, .. } if a == u(4, 4) && b == u(10, 10)),
        "{:?}",
        found[0]
    );
    assert!(matches!(found[1], Shape::Arrow { a, b, .. } if a == u(14, 4) && b == u(20, 10)));
    for (index, filled) in [(2, false), (3, true)] {
        assert!(matches!(found[index], Shape::Ellipse { fill, .. } if fill.enabled == filled));
    }
    assert_eq!(found[4], rectangle(g(44, 4), g(50, 10), false));
    assert_eq!(found[5], rectangle(g(54, 4), g(60, 10), true));
}

#[test]
fn one_click_or_two_on_one_point_place_nothing() {
    let mut f = tall_fixture();
    choose(&mut f, "Rectangle");
    click_grid(&mut f, g(10, 10));
    assert!(shapes(&f).is_empty());
    // Long enough that the second click does not count as a double click.
    f.frames(30);
    click_grid(&mut f, g(10, 10));
    assert!(shapes(&f).is_empty());
    assert!(!f.app().doc.can_undo());
    click_grid(&mut f, g(16, 14));
    assert_eq!(shapes(&f), [rectangle(g(10, 10), g(16, 14), false)]);
}

#[test]
fn the_tool_stays_and_leaving_it_drops_an_unfinished_shape() {
    let mut f = tall_fixture();
    place(&mut f, "Line", g(10, 10), g(20, 10));
    click_grid(&mut f, g(10, 20));
    click_grid(&mut f, g(20, 20));
    assert_eq!(shapes(&f).len(), 2, "the tool stays active");
    for leave in [Key::Escape, Key::W, Key::N] {
        choose(&mut f, "Ellipse");
        click_grid(&mut f, g(30, 30));
        f.key(leave, Modifiers::NONE);
        assert!(
            !matches!(f.app().canvas.tool.0, Tool::Paint(_)),
            "{leave:?}"
        );
        f.key(Key::Escape, Modifiers::NONE);
    }
    choose(&mut f, "Ellipse");
    click_grid(&mut f, g(30, 30));
    choose(&mut f, "Arrow");
    click_grid(&mut f, g(40, 30));
    assert_eq!(shapes(&f).len(), 2, "the ellipse was dropped");
    f.key(Key::Escape, Modifiers::NONE);
    f.key(Key::Z, Modifiers::COMMAND);
    f.key(Key::Z, Modifiers::COMMAND);
    assert!(shapes(&f).is_empty(), "each shape is one undo step");
    assert!(!f.app().doc.can_undo(), "unfinished shapes record none");
}

#[test]
fn rotate_and_mirror_do_nothing_while_a_painting_tool_is_active() {
    let mut f = tall_fixture();
    add_resistor(&mut f, g(20, 20));
    click_grid(&mut f, g(20, 20));
    assert_eq!(selected_counts(&f), (1, 0));
    choose(&mut f, "Rectangle");
    let before = f.app().doc.schematic.clone();
    f.key(Key::R, Modifiers::COMMAND);
    f.key(Key::M, Modifiers::COMMAND);
    assert_eq!(f.app().doc.schematic, before);
}

#[test]
fn a_click_prefers_circuit_items_and_then_the_topmost_painting() {
    let mut f = tall_fixture();
    add(
        &mut f,
        &[
            rectangle(g(10, 10), g(30, 30), true),
            rectangle(g(14, 14), g(26, 26), true),
        ],
    );
    add_resistor(&mut f, g(20, 20));
    click_grid(&mut f, g(20, 20));
    assert_eq!(
        selected_counts(&f),
        (1, 0),
        "the resistor under the paintings"
    );
    f.frames(30);
    click_grid(&mut f, g(16, 16));
    let top = f.app().doc.schematic.paintings[1].id;
    assert_eq!(f.app().canvas.selection.paintings, [top].into());
    assert_eq!(selected_counts(&f), (0, 1));
    f.frames(30);
    click_grid(&mut f, g(12, 12));
    let below = f.app().doc.schematic.paintings[0].id;
    assert_eq!(f.app().canvas.selection.paintings, [below].into());
    f.frames(30);
    click_grid(&mut f, g(40, 40));
    assert!(f.app().canvas.selection.is_empty());
}

#[test]
fn paintings_join_shift_area_and_full_selections() {
    let mut f = tall_fixture();
    add_resistor(&mut f, g(20, 20));
    add(
        &mut f,
        &[
            rectangle(g(30, 10), g(40, 16), true),
            rectangle(g(10, 30), g(50, 40), false),
        ],
    );
    click_grid(&mut f, g(20, 20));
    let pos = f.grid_to_screen(g(35, 13));
    shift_click(&mut f, pos);
    assert_eq!(selected_counts(&f), (1, 1));
    f.frames(30);
    click_grid(&mut f, g(60, 4));
    // The area holds the resistor and the first rectangle, and only part of the second.
    let (a, b) = (f.grid_to_screen(g(8, 6)), f.grid_to_screen(g(45, 34)));
    f.drag(a, b, Modifiers::NONE);
    assert_eq!(selected_counts(&f), (1, 1));
    f.key(Key::A, Modifiers::COMMAND);
    assert_eq!(selected_counts(&f), (1, 2));
    f.key(Key::Delete, Modifiers::NONE);
    assert!(shapes(&f).is_empty());
    assert!(f.app().doc.schematic.components.is_empty());
    f.key(Key::Z, Modifiers::COMMAND);
    assert_eq!(shapes(&f).len(), 2);
}

/// A click with `Shift` held: a drag that goes nowhere.
fn shift_click(f: &mut Fixture, pos: Pos2) {
    f.drag(pos, pos, Modifiers::SHIFT);
}

#[test]
fn paintings_survive_saving_and_reopening() {
    let mut f = tall_fixture();
    for (i, name) in SHAPES.into_iter().enumerate() {
        let y = 4 + 8 * i as i32;
        place(&mut f, name, g(10, y), g(20, y + 4));
    }
    let drawn = shapes(&f);
    let dir = TempDir::new("paintings");
    let path = dir.path().join("drawing.cir");
    f.dialogs.save.lock().unwrap().push_back(path.clone());
    f.key(Key::S, Modifiers::COMMAND);
    f.key(Key::N, Modifiers::COMMAND);
    assert!(shapes(&f).is_empty());
    f.app_mut().open_path(&path);
    f.frames(2);
    assert!(f.app().dialog.is_none(), "{:?}", f.app().dialog);
    assert_eq!(shapes(&f), drawn);
}

#[test]
fn fit_view_includes_paintings() {
    let mut f = tall_fixture();
    add_resistor(&mut f, g(10, 10));
    // Far enough to be off screen, near enough to fit at the smallest zoom.
    add(&mut f, &[rectangle(g(180, 130), g(200, 150), false)]);
    let canvas = f.app().canvas.canvas_rect.expect("canvas");
    assert!(!canvas.contains(f.grid_to_screen(g(200, 150))));
    f.key(Key::F, Modifiers::NONE);
    for corner in [g(10, 10), g(180, 130), g(200, 150)] {
        assert!(canvas.contains(f.grid_to_screen(corner)), "{corner:?}");
    }
}

// ---------------------------------------------------------------- US2: appearance

fn arrow(from: GridPoint, to: GridPoint) -> Shape {
    Shape::Arrow {
        a: PaintPoint::from_grid(from),
        b: PaintPoint::from_grid(to),
        stroke: Stroke::default(),
        head_length: HeadSize::DEFAULT_LENGTH,
        head_width: HeadSize::DEFAULT_WIDTH,
        head_style: HeadStyle::TwoLines,
    }
}

/// Double-clicks at a grid point and returns the dialog that opened.
fn open_dialog(f: &mut Fixture, at: GridPoint) -> &mut PaintingDialog {
    f.frames(30);
    let pos = f.grid_to_screen(at);
    f.double_click_at(pos);
    f.app_mut()
        .painting_dialog
        .as_mut()
        .expect("a painting dialog")
}

fn dialog_shape(f: &mut Fixture) -> &mut Shape {
    &mut f
        .app_mut()
        .painting_dialog
        .as_mut()
        .expect("a painting dialog")
        .shape
}

fn has(f: &Fixture, label: &str) -> bool {
    f.harness.query_all_by_label(label).next().is_some()
}

/// The range of every widget with this role.
fn ranges(f: &Fixture, role: Role) -> Vec<(Option<f64>, Option<f64>)> {
    f.harness
        .query_all_by_role(role)
        .map(|node| {
            let node = node.accesskit_node();
            (node.min_numeric_value(), node.max_numeric_value())
        })
        .collect()
}

fn is_disabled(f: &Fixture, role: Role, label: &str) -> bool {
    f.harness
        .get_by_role_and_label(role, label)
        .accesskit_node()
        .is_disabled()
}

fn click_button(f: &mut Fixture, label: &str) {
    f.harness.get_by_label(label).click();
    f.frames(3);
}

#[test]
fn each_shape_has_its_dialog_with_the_listed_controls() {
    let mut f = tall_fixture();
    let ellipse = Shape::Ellipse {
        area: Area::new(u(34, 20), u(44, 28)),
        stroke: Stroke::default(),
        fill: Fill::default(),
    };
    let line = Shape::Line {
        a: u(10, 10),
        b: u(20, 10),
        stroke: Stroke::default(),
    };
    add(
        &mut f,
        &[
            line,
            arrow(g(10, 16), g(20, 16)),
            rectangle(g(10, 20), g(20, 28), false),
            ellipse,
        ],
    );
    let line_controls = ["Line Width", "Line Color", "Line Style", "Default color"];
    let cases = [
        (g(15, 10), "Edit Line Properties", &[][..]),
        (
            g(15, 16),
            "Edit Arrow Properties",
            &["Head Length", "Head Width", "Arrow head"][..],
        ),
        (
            g(10, 24),
            "Edit Rectangle Properties",
            &["enable filling", "Fill Color", "Fill Style"][..],
        ),
        (
            g(34, 24),
            "Edit Ellipse Properties",
            &["enable filling", "Fill Color", "Fill Style"][..],
        ),
    ];
    for (at, title, more) in cases {
        open_dialog(&mut f, at);
        assert!(has(&f, title), "{title}");
        for control in line_controls.iter().chain(more) {
            assert!(has(&f, control), "{title}: {control}");
        }
        assert_eq!(has(&f, "Fill Style"), more.contains(&"Fill Style"));
        assert_eq!(has(&f, "Head Length"), more.contains(&"Head Length"));
        click_button(&mut f, "Cancel");
        assert!(f.app().painting_dialog.is_none());
    }
}

#[test]
fn numbers_and_alpha_are_limited_to_their_ranges() {
    let mut f = tall_fixture();
    add(&mut f, &[arrow(g(10, 16), g(20, 16))]);
    open_dialog(&mut f, g(15, 16));
    let percent = (Some(0.0), Some(100.0));
    assert_eq!(ranges(&f, Role::Slider), [percent]);
    // Head Length, Head Width, Line Width and the number beside the alpha slider.
    assert_eq!(ranges(&f, Role::SpinButton), [percent; 4]);
    click_button(&mut f, "Cancel");
    add(&mut f, &[rectangle(g(10, 20), g(20, 28), true)]);
    open_dialog(&mut f, g(15, 24));
    assert_eq!(ranges(&f, Role::Slider), [percent; 2]);
}

#[test]
fn filling_controls_follow_enable_filling() {
    let mut f = tall_fixture();
    add(&mut f, &[rectangle(g(10, 20), g(20, 28), false)]);
    open_dialog(&mut f, g(10, 24));
    assert!(is_disabled(&f, Role::ComboBox, "Fill Style"));
    assert!(!is_disabled(&f, Role::ComboBox, "Line Style"));
    click_button(&mut f, "enable filling");
    assert!(!is_disabled(&f, Role::ComboBox, "Fill Style"));
    assert!(matches!(dialog_shape(&mut f), Shape::Rectangle { fill, .. } if fill.enabled));
}

#[test]
fn default_color_can_be_switched_off_and_on() {
    let mut f = tall_fixture();
    add(&mut f, &[arrow(g(10, 16), g(20, 16))]);
    open_dialog(&mut f, g(15, 16));
    let color = |f: &mut Fixture| match dialog_shape(f) {
        Shape::Arrow { stroke, .. } => stroke.ink.color,
        other => panic!("{other:?}"),
    };
    click_button(&mut f, "Default color");
    assert!(matches!(color(&mut f), InkColor::Rgb(..)));
    click_button(&mut f, "Default color");
    assert_eq!(color(&mut f), InkColor::Theme);
}

#[test]
fn cancel_and_esc_change_nothing_and_ok_is_one_undo_step() {
    let mut f = tall_fixture();
    let shape = rectangle(g(10, 20), g(20, 28), false);
    add(&mut f, std::slice::from_ref(&shape));
    let saved = f.app().doc.schematic.clone();
    f.app_mut().doc = Document::from_loaded(saved, None);
    f.frames(1);
    let changed = Shape::Rectangle {
        area: Area::new(u(10, 20), u(20, 28)),
        stroke: Stroke {
            ink: Ink {
                color: InkColor::Rgb(255, 0, 0),
                alpha: Alpha::new(40).unwrap(),
            },
            width: LineWidth::new(7).unwrap(),
            style: LineStyle::DashDot,
        },
        fill: Fill {
            enabled: true,
            ink: Ink {
                color: InkColor::Rgb(0, 0, 255),
                alpha: Alpha::new(50).unwrap(),
            },
            pattern: FillPattern::Cross,
        },
    };
    for cancel in [true, false] {
        open_dialog(&mut f, g(10, 24));
        *dialog_shape(&mut f) = changed.clone();
        f.frames(1);
        if cancel {
            click_button(&mut f, "Cancel");
        } else {
            f.key(Key::Escape, Modifiers::NONE);
        }
        assert!(f.app().painting_dialog.is_none());
        assert_eq!(shapes(&f), std::slice::from_ref(&shape));
        assert!(!f.app().doc.can_undo());
    }
    open_dialog(&mut f, g(10, 24));
    click_button(&mut f, "OK");
    assert!(!f.app().doc.can_undo(), "nothing changed");
    open_dialog(&mut f, g(10, 24));
    *dialog_shape(&mut f) = changed.clone();
    f.frames(1);
    click_button(&mut f, "OK");
    assert!(f.app().painting_dialog.is_none());
    assert_eq!(shapes(&f), std::slice::from_ref(&changed));
    f.key(Key::Z, Modifiers::COMMAND);
    assert_eq!(shapes(&f), [shape]);
    assert!(!f.app().doc.can_undo());
    f.key(Key::Y, Modifiers::COMMAND);

    // The changed properties survive saving.
    let dir = TempDir::new("appearance");
    let path = dir.path().join("a.cir");
    f.dialogs.save.lock().unwrap().push_back(path.clone());
    f.key(Key::S, Modifiers::COMMAND);
    f.app_mut().open_path(&path);
    f.frames(2);
    assert_eq!(shapes(&f), [changed]);
}

#[test]
fn shortcuts_wait_for_the_dialog_and_a_new_document_closes_it() {
    let mut f = tall_fixture();
    add(&mut f, &[rectangle(g(10, 20), g(20, 28), false)]);
    open_dialog(&mut f, g(10, 24));
    for key in [Key::Delete, Key::W, Key::R] {
        f.key(key, Modifiers::NONE);
    }
    assert_eq!(shapes(&f).len(), 1);
    assert_eq!(f.app().canvas.tool.0, Tool::Select);
    let ctx = f.harness.ctx.clone();
    f.app_mut().doc = Default::default();
    f.app_mut()
        .execute(&ctx, rigelspice::ui::menu::Command::New);
    f.frames(2);
    assert!(f.app().painting_dialog.is_none());
}

#[test]
fn a_transparent_shape_can_still_be_selected_and_edited() {
    let mut f = tall_fixture();
    let invisible = Ink {
        alpha: Alpha::new(0).unwrap(),
        ..Ink::default()
    };
    add(
        &mut f,
        &[Shape::Rectangle {
            area: Area::new(u(10, 20), u(20, 28)),
            stroke: Stroke {
                ink: invisible,
                ..Stroke::default()
            },
            fill: Fill {
                enabled: true,
                ink: invisible,
                ..Fill::default()
            },
        }],
    );
    click_grid(&mut f, g(15, 24));
    assert_eq!(selected_counts(&f), (0, 1));
    open_dialog(&mut f, g(15, 24));
}

// ---------------------------------------------------------------- US3: editing

/// Drags from one grid point to another.
fn drag_grid(f: &mut Fixture, from: GridPoint, to: GridPoint) {
    f.frames(30);
    let (a, b) = (f.grid_to_screen(from), f.grid_to_screen(to));
    f.drag(a, b, Modifiers::NONE);
}

/// Selects the painting at a grid point.
fn select_at(f: &mut Fixture, at: GridPoint) {
    f.frames(30);
    click_grid(f, at);
}

/// Forgets the history, so that a test counts only the steps it makes.
fn forget_history(f: &mut Fixture) {
    let schematic = f.app().doc.schematic.clone();
    f.app_mut().doc = Document::from_loaded(schematic, None);
    f.frames(1);
}

fn line(from: GridPoint, to: GridPoint) -> Shape {
    Shape::Line {
        a: PaintPoint::from_grid(from),
        b: PaintPoint::from_grid(to),
        stroke: Stroke::default(),
    }
}

#[test]
fn dragging_an_end_moves_only_that_end_as_one_undo_step() {
    let mut f = tall_fixture();
    add(&mut f, &[arrow(g(10, 10), g(30, 10))]);
    forget_history(&mut f);
    select_at(&mut f, g(20, 10));
    drag_grid(&mut f, g(30, 10), g(34, 20));
    assert_eq!(shapes(&f), [arrow(g(10, 10), g(34, 20))]);
    drag_grid(&mut f, g(10, 10), g(6, 4));
    assert_eq!(shapes(&f), [arrow(g(6, 4), g(34, 20))]);
    f.key(Key::Z, Modifiers::COMMAND);
    assert_eq!(shapes(&f), [arrow(g(10, 10), g(34, 20))]);
    f.key(Key::Z, Modifiers::COMMAND);
    assert_eq!(shapes(&f), [arrow(g(10, 10), g(30, 10))]);
    assert!(!f.app().doc.can_undo());
}

#[test]
fn dragging_a_corner_keeps_the_opposite_one_also_past_it() {
    let mut f = tall_fixture();
    add(&mut f, &[rectangle(g(10, 10), g(20, 18), false)]);
    select_at(&mut f, g(10, 14));
    drag_grid(&mut f, g(20, 18), g(30, 24));
    assert_eq!(shapes(&f), [rectangle(g(10, 10), g(30, 24), false)]);
    drag_grid(&mut f, g(30, 10), g(26, 6));
    assert_eq!(shapes(&f), [rectangle(g(10, 6), g(26, 24), false)]);
    // Past the opposite corner (10, 24).
    drag_grid(&mut f, g(26, 6), g(6, 30));
    assert_eq!(shapes(&f), [rectangle(g(6, 24), g(10, 30), false)]);
}

#[test]
fn a_drag_that_would_empty_a_shape_keeps_the_last_valid_one() {
    let mut f = tall_fixture();
    add(&mut f, &[line(g(10, 10), g(20, 10))]);
    forget_history(&mut f);
    select_at(&mut f, g(15, 10));
    drag_grid(&mut f, g(20, 10), g(10, 10));
    let found = shapes(&f);
    // The last step before the end met the start.
    assert!(
        matches!(found[0], Shape::Line { a, b, .. } if a == u(10, 10) && b != a),
        "{found:?}"
    );
}

#[test]
fn a_handle_wins_over_a_component_under_it() {
    let mut f = tall_fixture();
    add(&mut f, &[line(g(10, 10), g(20, 10))]);
    select_at(&mut f, g(15, 10));
    add_resistor(&mut f, g(20, 10));
    // A click on the handle keeps the selection.
    select_at(&mut f, g(20, 10));
    assert_eq!(selected_counts(&f), (0, 1));
    drag_grid(&mut f, g(20, 10), g(24, 16));
    assert_eq!(shapes(&f), [line(g(10, 10), g(24, 16))]);
    let resistor = &f.app().doc.schematic.components[0];
    assert_eq!(resistor.position, g(20, 10));
}

#[test]
fn outlines_are_not_selected_from_inside_and_filled_shapes_are() {
    let mut f = tall_fixture();
    add(
        &mut f,
        &[
            rectangle(g(10, 10), g(20, 20), false),
            rectangle(g(30, 10), g(40, 20), true),
        ],
    );
    select_at(&mut f, g(15, 15));
    assert_eq!(selected_counts(&f), (0, 0));
    select_at(&mut f, g(35, 15));
    assert_eq!(selected_counts(&f), (0, 1));
}

#[test]
fn handles_are_where_the_shape_can_be_resized_even_when_transparent() {
    let mut f = tall_fixture();
    let invisible = Stroke {
        ink: Ink {
            alpha: Alpha::new(0).unwrap(),
            ..Ink::default()
        },
        ..Stroke::default()
    };
    let shape = Shape::Line {
        a: u(10, 10),
        b: u(20, 10),
        stroke: invisible,
    };
    add(&mut f, &[shape]);
    select_at(&mut f, g(15, 10));
    drag_grid(&mut f, g(20, 10), g(20, 20));
    assert!(matches!(shapes(&f)[0], Shape::Line { b, .. } if b == u(20, 20)));
}

#[test]
fn a_mixed_selection_moves_together_and_wires_stay_attached() {
    let mut f = tall_fixture();
    add_resistor(&mut f, g(20, 20));
    f.app_mut().doc.apply(|s| {
        add_wire(s, &[g(22, 20), g(30, 20)]).expect("a wire");
    });
    add(&mut f, &[rectangle(g(30, 26), g(40, 32), true)]);
    forget_history(&mut f);
    select_at(&mut f, g(20, 20));
    f.frames(30);
    let pos = f.grid_to_screen(g(35, 29));
    shift_click(&mut f, pos);
    assert_eq!(selected_counts(&f), (1, 1));
    drag_grid(&mut f, g(35, 29), g(35, 33));
    assert_eq!(shapes(&f), [rectangle(g(30, 30), g(40, 36), true)]);
    let s = &f.app().doc.schematic;
    assert_eq!(s.components[0].position, g(20, 24));
    assert_eq!(s.wires[0].ends().0, g(22, 24), "the wire follows");
    assert_eq!(s.wires[0].ends().1, g(30, 20));
    f.key(Key::Z, Modifiers::COMMAND);
    assert!(!f.app().doc.can_undo(), "one step");
}

#[test]
fn rotate_and_mirror_act_on_paintings_and_mixed_selections() {
    let mut f = tall_fixture();
    add(&mut f, &[line(g(30, 10), g(40, 10))]);
    select_at(&mut f, g(35, 10));
    f.key(Key::R, Modifiers::COMMAND);
    assert_eq!(shapes(&f), [line(g(35, 5), g(35, 15))]);
    f.key(Key::R, Modifiers::COMMAND);
    assert_eq!(shapes(&f), [line(g(40, 10), g(30, 10))]);
    f.key(Key::M, Modifiers::COMMAND);
    assert_eq!(shapes(&f), [line(g(30, 10), g(40, 10))]);
    add_resistor(&mut f, g(20, 20));
    f.key(Key::A, Modifiers::COMMAND);
    let before = f.app().doc.schematic.components[0].orientation;
    f.key(Key::R, Modifiers::COMMAND);
    assert_eq!(shapes(&f), [line(g(35, 5), g(35, 15))]);
    assert_ne!(f.app().doc.schematic.components[0].orientation, before);
}

#[test]
fn cut_copy_and_paste_keep_properties_and_order() {
    let mut f = tall_fixture();
    let first = rectangle(g(10, 10), g(20, 18), true);
    let second = arrow(g(12, 12), g(30, 24));
    add(&mut f, &[first.clone(), second.clone()]);
    f.key(Key::A, Modifiers::COMMAND);
    f.key(Key::C, Modifiers::COMMAND);
    f.key(Key::V, Modifiers::COMMAND);
    let offset = |shape: &Shape, n: i32| {
        rigelspice_core::painting::geometry::translated(shape, u(2 * n, 2 * n))
    };
    let expected = [
        first.clone(),
        second.clone(),
        offset(&first, 1),
        offset(&second, 1),
    ];
    assert_eq!(shapes(&f), expected);
    assert_eq!(selected_counts(&f), (0, 2), "the copies are selected");
    f.key(Key::V, Modifiers::COMMAND);
    assert_eq!(shapes(&f)[4..], [offset(&first, 2), offset(&second, 2)]);
    f.key(Key::X, Modifiers::COMMAND);
    assert_eq!(shapes(&f), expected);
    f.key(Key::V, Modifiers::COMMAND);
    assert_eq!(shapes(&f).len(), 6);
    f.key(Key::Z, Modifiers::COMMAND);
    assert_eq!(shapes(&f), expected);
}

#[test]
fn a_painting_dragged_over_terminals_connects_nothing() {
    let mut f = tall_fixture();
    add_resistor(&mut f, g(20, 20));
    add(&mut f, &[line(g(10, 30), g(30, 30))]);
    let netlist =
        |f: &Fixture| rigelspice_core::netlist::generate_lenient(&f.app().doc.schematic).text();
    let before = netlist(&f);
    drag_grid(&mut f, g(15, 30), g(13, 20));
    assert_eq!(shapes(&f), [line(g(8, 20), g(28, 20))]);
    assert_eq!(netlist(&f), before);
    assert!(f.app().doc.schematic.wires.is_empty());
}

// ---------------------------------------------------------------- US4: text and arcs

fn text_of(shape: &Shape) -> (&str, PaintPoint) {
    match shape {
        Shape::Text { text, at, .. } => (text, *at),
        other => panic!("a text, not {other:?}"),
    }
}

fn type_text(f: &mut Fixture, text: &str) {
    match dialog_shape(f) {
        Shape::Text { text: field, .. } => text.clone_into(field),
        other => panic!("a text dialog, not {other:?}"),
    }
    f.frames(1);
}

#[test]
fn one_click_with_text_opens_its_dialog_and_ok_places_it() {
    let mut f = tall_fixture();
    choose(&mut f, "Text");
    click_grid(&mut f, g(20, 20));
    assert!(f.app().painting_dialog.is_some());
    for label in [
        "Edit Text Properties",
        "Text Color",
        "Text Size",
        "Rotation Angle",
        "Default color",
        r"Use LaTeX style for special characters, e.g. \tau",
        "Use _{..} and ^{..} for sub- and super-positions.",
    ] {
        assert!(has(&f, label), "{label}");
    }
    // The number beside the alpha slider, Text Size and Rotation Angle.
    assert_eq!(
        ranges(&f, Role::SpinButton),
        [
            (Some(0.0), Some(100.0)),
            (Some(1.0), Some(50.0)),
            (Some(0.0), Some(359.0)),
        ]
    );
    click_button(&mut f, "OK");
    assert!(has(&f, "The text must not be empty!"));
    assert!(f.app().painting_dialog.is_some());
    assert!(shapes(&f).is_empty());
    click_button(&mut f, "Cancel");
    assert!(shapes(&f).is_empty() && !f.app().doc.can_undo());

    // The tool is still active.
    click_grid(&mut f, g(22, 24));
    type_text(&mut f, r"\tau_{out} = R^{2}");
    click_button(&mut f, "OK");
    let found = shapes(&f);
    assert_eq!(found.len(), 1);
    assert_eq!(text_of(&found[0]), (r"\tau_{out} = R^{2}", u(22, 24)));
    assert_eq!(selected_counts(&f), (0, 1));
    assert!(matches!(f.app().canvas.tool.0, Tool::Paint(_)));
    f.key(Key::Escape, Modifiers::NONE);
    f.key(Key::Z, Modifiers::COMMAND);
    assert!(shapes(&f).is_empty() && !f.app().doc.can_undo());
}

#[test]
fn typing_goes_to_the_text_field() {
    let mut f = tall_fixture();
    choose(&mut f, "Text");
    click_grid(&mut f, g(20, 20));
    f.frames(2);
    f.harness
        .event(eframe::egui::Event::Text("note".to_owned()));
    f.frames(2);
    click_button(&mut f, "OK");
    assert_eq!(text_of(&shapes(&f)[0]).0, "note");
}

#[test]
fn a_text_is_edited_turned_and_selected_inside_its_box() {
    let mut f = tall_fixture();
    let text = Shape::Text {
        at: u(20, 30),
        text: "a long note".to_owned(),
        ink: Ink::default(),
        size: TextSize::new(24).unwrap(),
        angle: Angle::default(),
    };
    add(&mut f, std::slice::from_ref(&text));
    select_at(&mut f, g(23, 31));
    assert_eq!(selected_counts(&f), (0, 1));
    f.key(Key::R, Modifiers::COMMAND);
    assert!(matches!(shapes(&f)[0], Shape::Text { angle, .. } if angle.get() == 270));
    // Turned clockwise, it runs downwards from its anchor, to the left of it.
    select_at(&mut f, g(40, 40));
    select_at(&mut f, g(19, 35));
    assert_eq!(selected_counts(&f), (0, 1));
    f.key(Key::M, Modifiers::COMMAND);
    assert!(matches!(shapes(&f)[0], Shape::Text { angle, .. } if angle.get() == 270));
    open_dialog(&mut f, g(19, 35));
    assert!(has(&f, "Edit Text Properties"));
    type_text(&mut f, "changed");
    click_button(&mut f, "OK");
    assert_eq!(text_of(&shapes(&f)[0]).0, "changed");
}

#[test]
fn four_clicks_place_an_arc_and_esc_drops_one() {
    let mut f = tall_fixture();
    // The box, the start to the right and the end above.
    let clicks = [g(20, 20), g(40, 32), g(46, 26), g(30, 14)];
    for stop in 1..clicks.len() {
        choose(&mut f, "Elliptic Arc");
        for &at in &clicks[..stop] {
            f.frames(30);
            click_grid(&mut f, at);
        }
        f.key(Key::Escape, Modifiers::NONE);
        assert!(shapes(&f).is_empty(), "{stop}");
    }
    choose(&mut f, "Elliptic Arc");
    click_grid(&mut f, g(20, 20));
    f.frames(30);
    // A box without height is ignored.
    click_grid(&mut f, g(30, 20));
    for &at in &clicks[1..] {
        assert!(shapes(&f).is_empty());
        f.frames(30);
        click_grid(&mut f, at);
    }
    let found = shapes(&f);
    assert_eq!(found.len(), 1, "{found:?}");
    let Shape::Arc {
        area, start, span, ..
    } = &found[0]
    else {
        panic!("an arc");
    };
    assert_eq!(*area, Area::new(u(20, 20), u(40, 32)));
    assert_eq!((start.get(), span.get()), (0, 1440));

    f.key(Key::Escape, Modifiers::NONE);
    select_at(&mut f, g(60, 40));
    // The lower half of the ellipse is not drawn.
    select_at(&mut f, g(30, 32));
    assert_eq!(selected_counts(&f), (0, 0));
    select_at(&mut f, g(30, 20));
    assert_eq!(selected_counts(&f), (0, 1));
    open_dialog(&mut f, g(30, 20));
    assert!(has(&f, "Edit Arc Properties") && has(&f, "Line Style"));
    assert!(!has(&f, "enable filling"));
    click_button(&mut f, "Cancel");
}

#[test]
fn text_and_arcs_survive_saving() {
    let mut f = tall_fixture();
    let list = [
        Shape::Text {
            at: u(10, 10),
            text: "two\nlines".to_owned(),
            ink: Ink::default(),
            size: TextSize::default(),
            angle: Angle::new(90).unwrap(),
        },
        Shape::Arc {
            area: Area::new(u(20, 20), u(30, 26)),
            stroke: Stroke::default(),
            start: ArcStart::new(100).unwrap(),
            span: ArcSpan::new(-3000).unwrap(),
        },
    ];
    add(&mut f, &list);
    f.key(Key::A, Modifiers::COMMAND);
    f.key(Key::R, Modifiers::COMMAND);
    let list = list.map(|shape| rigelspice_core::painting::geometry::rotated(&shape));
    assert_eq!(shapes(&f), list, "both turn");
    let dir = TempDir::new("text");
    let path = dir.path().join("t.cir");
    f.dialogs.save.lock().unwrap().push_back(path.clone());
    f.key(Key::S, Modifiers::COMMAND);
    f.app_mut().open_path(&path);
    f.frames(2);
    assert_eq!(shapes(&f), list);
}

// ---------------------------------------------------------------- US5: images

/// Writes a picture of one color in the format its extension names.
fn picture_file(dir: &TempDir, name: &str, width: u32, height: u32) -> PathBuf {
    let path = dir.path().join(name);
    if name.ends_with(".svg") {
        let svg = format!(
            "<svg xmlns=\"http://www.w3.org/2000/svg\" width=\"{width}\" height=\"{height}\">\
             <rect width=\"{width}\" height=\"{height}\" fill=\"red\"/></svg>"
        );
        std::fs::write(&path, svg).unwrap();
    } else {
        let pixels = image::RgbImage::from_pixel(width, height, image::Rgb([200, 0, 0]));
        image::DynamicImage::ImageRgb8(pixels).save(&path).unwrap();
    }
    path
}

/// Chooses a file with **Browse…** in the open dialog.
fn browse(f: &mut Fixture, path: PathBuf) {
    f.dialogs.image.lock().unwrap().push_back(path);
    click_button(f, "Browse…");
}

/// Places an image from a file of the given size at a grid point.
fn place_image(f: &mut Fixture, dir: &TempDir, at: GridPoint, width: u32, height: u32) {
    choose(f, "Image");
    click_grid(f, at);
    browse(f, picture_file(dir, "placed.png", width, height));
    click_button(f, "OK");
    f.key(Key::Escape, Modifiers::NONE);
}

fn image_area(shape: &Shape) -> Area {
    match shape {
        Shape::Image { area, .. } => *area,
        other => panic!("an image, not {other:?}"),
    }
}

fn sides(f: &mut Fixture) -> (i32, i32) {
    let area = image_area(dialog_shape(f));
    (area.width(), area.height())
}

/// Replaces the number in a field of the dialog.
fn type_number(f: &mut Fixture, label: &str, number: &str) {
    f.harness
        .get_by_role_and_label(Role::SpinButton, label)
        .click();
    f.frames(2);
    f.harness
        .event(eframe::egui::Event::Text(number.to_owned()));
    f.frames(1);
    f.key(Key::Enter, Modifiers::NONE);
}

#[test]
fn one_click_with_image_opens_its_dialog_and_each_format_loads() {
    let mut f = tall_fixture();
    let dir = TempDir::new("formats");
    let names = ["a.bmp", "a.gif", "a.jpg", "a.png", "a.svg"];
    for (i, name) in names.into_iter().enumerate() {
        choose(&mut f, "Image");
        let at = g(4 + 12 * i as i32, 10);
        click_grid(&mut f, at);
        assert!(has(&f, "Image Properties"));
        for label in [
            "Image file",
            "No image loaded",
            "Browse…",
            "Width",
            "Height",
            "Opacity",
            "Keep aspect ratio",
            "Reset to original dimensions",
        ] {
            assert!(has(&f, label), "{label}");
        }
        browse(&mut f, picture_file(&dir, name, 60, 40));
        assert!(has(&f, "Image embedded in schematic"), "{name}");
        assert_eq!(sides(&mut f), (60, 40), "{name}");
        click_button(&mut f, "OK");
        assert_eq!(shapes(&f).len(), i + 1, "{name}");
        assert_eq!(image_area(&shapes(&f)[i]).min(), PaintPoint::from_grid(at));
        assert_eq!(selected_counts(&f), (0, 1));
        f.key(Key::Escape, Modifiers::NONE);
    }
}

#[test]
fn what_cannot_be_used_is_refused_and_changes_nothing() {
    let mut f = tall_fixture();
    let dir = TempDir::new("refused");
    let text = dir.path().join("text.png");
    std::fs::write(&text, "not a picture").unwrap();
    let large = dir.path().join("large.png");
    std::fs::write(&large, vec![0; 10 * 1024 * 1024 + 1]).unwrap();
    choose(&mut f, "Image");
    click_grid(&mut f, g(20, 20));
    click_button(&mut f, "OK");
    assert!(has(&f, "Choose a picture first."));
    for (path, message) in [
        (text, "This is not a picture RigelSpice can read."),
        (large, "The picture is larger than 10 MB."),
        (dir.path().join("missing.png"), "Cannot read the file: "),
    ] {
        browse(&mut f, path);
        assert!(
            f.harness.query_by_label_contains(message).is_some(),
            "{message}"
        );
        assert!(has(&f, "No image loaded"));
    }
    click_button(&mut f, "Cancel");
    assert!(shapes(&f).is_empty() && !f.app().doc.can_undo());
}

#[test]
fn the_ratio_is_kept_until_it_is_released_and_the_size_can_be_reset() {
    let mut f = tall_fixture();
    let dir = TempDir::new("ratio");
    choose(&mut f, "Image");
    click_grid(&mut f, g(20, 20));
    browse(&mut f, picture_file(&dir, "r.png", 60, 40));
    assert!(is_disabled(&f, Role::SpinButton, "Height"));
    let percent = (Some(0.0), Some(100.0));
    assert_eq!(ranges(&f, Role::Slider), [percent]);
    type_number(&mut f, "Width", "90");
    assert_eq!(sides(&mut f), (90, 60));
    type_number(&mut f, "Width", "20000");
    assert_eq!(sides(&mut f), (10_000, 6667), "limited to 10 000");
    click_button(&mut f, "Reset to original dimensions");
    assert_eq!(sides(&mut f), (60, 40));
    click_button(&mut f, "Keep aspect ratio");
    assert!(!is_disabled(&f, Role::SpinButton, "Height"));
    type_number(&mut f, "Height", "100");
    assert_eq!(sides(&mut f), (60, 100));
    click_button(&mut f, "Keep aspect ratio");
    assert_eq!(sides(&mut f), (60, 40), "the height follows again");
}

#[test]
fn an_image_is_resized_turned_and_mirrored() {
    let mut f = tall_fixture();
    let dir = TempDir::new("edit");
    place_image(&mut f, &dir, g(20, 20), 120, 80);
    assert_eq!(image_area(&shapes(&f)[0]), Area::new(u(20, 20), u(32, 28)));
    select_at(&mut f, g(26, 24));
    drag_grid(&mut f, g(32, 28), g(38, 29));
    assert_eq!(image_area(&shapes(&f)[0]), Area::new(u(20, 20), u(38, 32)));
    f.key(Key::R, Modifiers::COMMAND);
    let turned = shapes(&f)[0].clone();
    let area = image_area(&turned);
    assert_eq!((area.width(), area.height()), (120, 180));
    assert!(matches!(turned, Shape::Image { orientation, .. }
        if orientation == Orientation::default().rotated()));
    f.key(Key::M, Modifiers::COMMAND);
    assert!(matches!(shapes(&f)[0], Shape::Image { orientation, .. } if orientation.mirrored));
    // A reset keeps the picture on its side.
    f.frames(30);
    let pos = f.harness.state().canvas.view.point_to_screen(
        f.app().canvas.canvas_rect.unwrap(),
        g(area.min().x / 10 + 4, area.min().y / 10 + 4),
    );
    f.double_click_at(pos);
    click_button(&mut f, "Reset to original dimensions");
    assert_eq!(sides(&mut f), (80, 120));
}

#[test]
fn a_saved_circuit_keeps_its_pictures() {
    let mut f = tall_fixture();
    let pictures = TempDir::new("source");
    place_image(&mut f, &pictures, g(20, 20), 30, 30);
    let drawn = shapes(&f);
    let dir = TempDir::new("kept");
    let path = dir.path().join("with-picture.cir");
    f.dialogs.save.lock().unwrap().push_back(path.clone());
    f.key(Key::S, Modifiers::COMMAND);
    drop(pictures);
    f.app_mut().open_path(&path);
    f.frames(2);
    assert!(f.app().dialog.is_none(), "{:?}", f.app().dialog);
    assert_eq!(shapes(&f), drawn);
}

#[test]
fn a_picture_that_cannot_be_decoded_can_still_be_handled() {
    let mut f = tall_fixture();
    let broken = Shape::Image {
        area: Area::new(u(20, 20), u(30, 26)),
        picture: Picture::new(vec![1, 2, 3]).unwrap(),
        opacity: Alpha::default(),
        keep_aspect: true,
        orientation: Orientation::default(),
    };
    add(&mut f, &[broken]);
    select_at(&mut f, g(25, 23));
    assert_eq!(selected_counts(&f), (0, 1));
    open_dialog(&mut f, g(25, 23));
    assert!(is_disabled(
        &f,
        Role::Button,
        "Reset to original dimensions"
    ));
    click_button(&mut f, "OK");
    f.key(Key::Delete, Modifiers::NONE);
    assert!(shapes(&f).is_empty());
}

#[test]
fn the_color_picker_and_the_lists_work_inside_the_dialog() {
    let mut f = tall_fixture();
    // The picker of egui labels its copy button with a symbol that none of the application's
    // fonts has, so the application shows an empty box there. The test harness would stop at it.
    f.harness
        .ctx
        .set_missing_glyph_policy(eframe::egui::MissingGlyphPolicy::Tofu);
    add(&mut f, &[rectangle(g(10, 20), g(20, 28), true)]);
    open_dialog(&mut f, g(15, 24));
    // A list: open it and take an entry.
    let list = f
        .harness
        .get_by_role_and_label(Role::ComboBox, "Fill Style")
        .rect()
        .center();
    f.click_at(list);
    click_button(&mut f, "dense 1 (densest)");
    assert!(matches!(dialog_shape(&mut f), Shape::Rectangle { fill, .. }
            if fill.pattern == FillPattern::Dense1));
    // The color button opens a picker over the dialog, and a click in it chooses a color.
    let button = f
        .harness
        .get_all_by_label("Fill Color")
        .map(|node| node.rect())
        .max_by(|a, b| a.left().total_cmp(&b.left()))
        .expect("the color button");
    f.click_at(button.center());
    assert!(eframe::egui::Popup::is_any_open(&f.harness.ctx));
    let before = dialog_shape(&mut f).clone();
    // The picker's own rows lie below its copy button.
    let copy = f.harness.get_by_label("📋").rect();
    for down in [60.0, 100.0, 140.0, 180.0] {
        f.click_at(copy.left_bottom() + vec2(40.0, down));
    }
    assert!(f.app().painting_dialog.is_some(), "the dialog stays");
    assert_ne!(*dialog_shape(&mut f), before, "a color was chosen");
    // `Esc` closes the picker first, and then the dialog.
    f.key(Key::Escape, Modifiers::NONE);
    assert!(f.app().painting_dialog.is_some());
    assert!(!eframe::egui::Popup::is_any_open(&f.harness.ctx));
    f.key(Key::Escape, Modifiers::NONE);
    assert!(f.app().painting_dialog.is_none());
}
