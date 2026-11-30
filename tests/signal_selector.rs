//! Spec 004: choosing the displayed signals from a list, and their colors.

mod common;

use common::{
    Fixture, draw_labeled, drawn_texts, fixture, fixture_with_settings, fixture_with_size,
    label_right_node, open_signals, signal_row, signals_button, simulate, success, toggle_signal,
    tran_results, transient,
};
use eframe::egui::accesskit::{Role, Toggled};
use eframe::egui::{self, Key, Modifiers, Order, Rect};
use egui_kittest::kittest::{NodeT, Queryable};
use rigelspice::settings::{DockSide, Settings};
use rigelspice::ui::canvas::interaction::Tool;
use rigelspice::ui::plot_pane::MathSignal;
use rigelspice_core::geometry::{GridPoint, Orientation};
use rigelspice_core::schematic::edit::{add_text_block, place_component};
use rigelspice_core::schematic::{ComponentKind, TextOrigin};
use rigelspice_core::sim::{AnalysisKind, PlotData, Quantity, ResultSet, Vector, VectorData};

fn vector(name: &str, quantity: Quantity, data: Vec<f64>) -> Vector {
    Vector {
        name: name.into(),
        quantity,
        data: VectorData::Real(data),
    }
}

/// A transient result with the voltages `v(n1)` to `v(n<count>)`.
fn voltages(count: usize) -> ResultSet {
    ResultSet {
        plots: vec![PlotData {
            name: "Transient Analysis".into(),
            analysis: AnalysisKind::Transient,
            scale: vector("time", Quantity::Time, vec![0.0, 1e-3, 2e-3]),
            vectors: (1..=count)
                .map(|i| {
                    let level = i as f64;
                    vector(
                        &format!("v(n{i})"),
                        Quantity::Voltage,
                        vec![0.0, level, 0.0],
                    )
                })
                .collect(),
        }],
    }
}

fn operating_point() -> ResultSet {
    ResultSet {
        plots: vec![PlotData {
            name: "Operating Point".into(),
            analysis: AnalysisKind::Op,
            scale: vector("v(in)", Quantity::Voltage, vec![1.0]),
            vectors: vec![vector("v(out)", Quantity::Voltage, vec![0.5])],
        }],
    }
}

/// The application showing `results`.
fn showing(results: ResultSet) -> Fixture {
    let mut f = fixture();
    simulate(&mut f, results);
    f
}

fn displayed(f: &Fixture) -> Vec<&str> {
    f.app().plot.selected.names().collect()
}

fn slot(f: &Fixture, name: &str) -> usize {
    f.app().plot.selected.slot(name).expect("displayed").index()
}

fn list_open(f: &Fixture) -> bool {
    f.app().plot.signal_list_open
}

fn has_button(f: &Fixture, label: &str) -> bool {
    f.harness.query_by_label(label).is_some()
}

fn checked(f: &Fixture, name: &str) -> bool {
    signal_row(f, name).accesskit_node().toggled() == Some(Toggled::True)
}

/// Check boxes named `name` anywhere in the window.
fn check_boxes(f: &Fixture, name: &str) -> usize {
    f.harness
        .query_all_by_role_and_label(Role::CheckBox, name)
        .count()
}

fn press(f: &mut Fixture, key: Key) {
    f.key(key, Modifiers::NONE);
    f.frames(2);
}

/// Presses `Tab` until the check box `name` of the list has the focus.
fn tab_to(f: &mut Fixture, name: &str) {
    for _ in 0..200 {
        if signal_row(f, name).is_focused() {
            return;
        }
        press(f, Key::Tab);
    }
    panic!("{name} never had the focus");
}

/// The rectangle of the open popup.
fn popup_rect(f: &Fixture) -> Rect {
    f.harness.ctx.memory(|m| {
        let layer = m
            .areas()
            .visible_layer_ids()
            .into_iter()
            .find(|layer| layer.order == Order::Foreground)
            .expect("a popup is open");
        m.area_rect(layer.id).expect("the popup has a place")
    })
}

/// A point of the canvas that no popup covers.
fn on_canvas(f: &Fixture) -> egui::Pos2 {
    f.app()
        .canvas
        .canvas_rect
        .expect("canvas drawn")
        .right_bottom()
        - egui::vec2(40.0, 40.0)
}

// --- User story 1: the list ------------------------------------------------------------------

#[test]
fn the_header_has_one_button_instead_of_check_boxes() {
    let f = showing(tran_results());
    assert!(has_button(&f, "Signals 1/3"));
    assert!(!list_open(&f));
    assert_eq!(check_boxes(&f, "i(v1)"), 0);
}

#[test]
fn the_list_shows_every_signal_with_its_state() {
    let mut f = showing(tran_results());
    f.app_mut().plot.math.push(MathSignal {
        name: "gone".into(),
        expression: "v(zz)".into(),
    });
    f.frames(2);
    assert!(has_button(&f, "Signals 1/4"));
    open_signals(&mut f);
    assert!(list_open(&f));
    assert!(checked(&f, "v(in)"));
    assert!(!checked(&f, "v(out)"));
    assert!(!checked(&f, "i(v1)"));
    assert!(!checked(&f, "gone (unavailable)"));
}

#[test]
fn checking_several_signals_keeps_the_list_open() {
    let mut f = showing(tran_results());
    open_signals(&mut f);
    for name in ["v(out)", "i(v1)"] {
        signal_row(&f, name).click();
        f.frames(3);
        assert!(list_open(&f), "after {name}");
    }
    assert_eq!(displayed(&f), ["v(in)", "v(out)", "i(v1)"]);
    // The legend has the new trace too, beside the row of the list.
    assert_eq!(check_boxes(&f, "v(out)"), 2);
    assert!(has_button(&f, "Signals 3/3"));
}

#[test]
fn escape_the_button_and_an_outside_click_close_the_list() {
    let mut f = showing(tran_results());

    toggle_signal(&mut f, "v(out)");
    assert!(!list_open(&f), "Escape");

    open_signals(&mut f);
    open_signals(&mut f);
    assert!(!list_open(&f), "the button");

    open_signals(&mut f);
    let outside = on_canvas(&f);
    f.click_at(outside);
    assert!(!list_open(&f), "an outside click");
    assert_eq!(displayed(&f), ["v(in)", "v(out)"]);
}

#[test]
fn escape_returns_the_focus_to_the_button() {
    let mut f = showing(tran_results());
    open_signals(&mut f);
    press(&mut f, Key::Escape);
    assert!(!list_open(&f));
    assert!(signals_button(&f).is_focused());
}

#[test]
fn the_list_works_with_the_keyboard_alone() {
    let mut f = showing(tran_results());
    signals_button(&f).focus();
    f.frames(2);
    press(&mut f, Key::Enter);
    assert!(list_open(&f));
    tab_to(&mut f, "v(out)");
    press(&mut f, Key::Space);
    assert_eq!(displayed(&f), ["v(in)", "v(out)"]);
    assert!(list_open(&f));
    press(&mut f, Key::Escape);
    assert!(!list_open(&f));
}

#[test]
fn the_arrow_keys_move_through_the_list() {
    let mut f = showing(voltages(60));
    open_signals(&mut f);
    // Down from the filter, past the buttons, to rows that were out of sight.
    for _ in 0..80 {
        if signal_row(&f, "v(n30)").is_focused() {
            break;
        }
        press(&mut f, Key::ArrowDown);
    }
    assert!(signal_row(&f, "v(n30)").is_focused());
    f.frames(30);
    let row = signal_row(&f, "v(n30)").rect();
    assert!(popup_rect(&f).contains(row.center()), "{row:?}");
    press(&mut f, Key::Space);
    assert_eq!(displayed(&f), ["v(n1)", "v(n30)"]);
    press(&mut f, Key::ArrowUp);
    assert!(!signal_row(&f, "v(n30)").is_focused());
    assert!(list_open(&f));
}

#[test]
fn choices_are_kept_across_runs() {
    let mut f = showing(tran_results());
    toggle_signal(&mut f, "i(v1)");
    simulate(&mut f, tran_results());
    assert_eq!(displayed(&f), ["v(in)", "i(v1)"]);
}

#[test]
fn an_operating_point_has_no_button() {
    let f = showing(operating_point());
    assert!(f.harness.query_by_label_contains("Signals ").is_none());
    assert!(!list_open(&f));
}

#[test]
fn the_button_counts_nothing_displayed() {
    let mut f = showing(tran_results());
    toggle_signal(&mut f, "v(in)");
    assert!(has_button(&f, "Signals 0/3"));
}

#[test]
fn the_spectrum_view_has_the_same_list() {
    let mut f = showing(tran_results());
    f.harness.get_by_label("Spectrum").click();
    f.frames(4);
    assert!(has_button(&f, "Signals 1/3"));
    toggle_signal(&mut f, "v(out)");
    assert_eq!(displayed(&f), ["v(in)", "v(out)"]);
}

// --- User story 1: layout --------------------------------------------------------------------

#[test]
fn the_header_does_not_grow_with_the_signals() {
    // SC-001, at the 1280 points of `fixture`.
    let top = |count| {
        let f = showing(voltages(count));
        f.app().plot.transform().expect("plot drawn").frame().top()
    };
    let (few, many) = (top(5), top(500));
    assert!((few - many).abs() < 0.5, "{few} and {many}");
}

#[test]
fn the_list_stays_inside_the_window() {
    let sides = [
        DockSide::Top,
        DockSide::Bottom,
        DockSide::Left,
        DockSide::Right,
    ];
    let mut windows: Vec<Fixture> = sides
        .into_iter()
        .map(|dock_side| {
            fixture_with_settings(Settings {
                dock_side,
                ..Settings::default()
            })
        })
        .collect();
    windows.push(fixture_with_size(640.0, 420.0));
    for mut f in windows {
        simulate(&mut f, voltages(100));
        open_signals(&mut f);
        let window = f.harness.ctx.content_rect();
        let popup = popup_rect(&f);
        assert!(
            window.expand(0.5).contains_rect(popup),
            "{popup:?} in {window:?}, {:?}",
            f.app().settings.dock_side
        );
        // The limits of spec 004, grown with the text (spec 005, research R7).
        assert!(popup.height() <= 480.5, "{popup:?}");
        assert!(popup.width() >= 300.0, "{popup:?}");
    }
}

#[test]
fn a_focused_row_far_down_is_scrolled_into_view() {
    let mut f = showing(voltages(100));
    open_signals(&mut f);
    tab_to(&mut f, "v(n60)");
    f.frames(30);
    let row = signal_row(&f, "v(n60)").rect();
    let popup = popup_rect(&f);
    assert!(popup.contains(row.center()), "{row:?} in {popup:?}");
}

// --- User story 1: colors --------------------------------------------------------------------

/// Shows the signals `v(n<i>)` through the list.
fn show_signals(f: &mut Fixture, numbers: impl IntoIterator<Item = usize>) {
    open_signals(f);
    for i in numbers {
        let name = format!("v(n{i})");
        signal_row(f, &name).click_accesskit();
        f.frames(2);
    }
    press(f, Key::Escape);
}

fn distinct_slots(f: &Fixture) -> usize {
    let mut slots: Vec<usize> = displayed(f).iter().map(|n| slot(f, n)).collect();
    slots.sort_unstable();
    slots.dedup();
    slots.len()
}

#[test]
fn ten_displayed_signals_have_ten_colors_that_stay() {
    let mut f = showing(voltages(30));
    // The first signal is displayed already.
    show_signals(&mut f, [3, 5, 7, 9, 11, 13, 15, 17, 19]);
    assert_eq!(displayed(&f).len(), 10);
    assert_eq!(distinct_slots(&f), 10);
    let kept: Vec<usize> = [1, 3, 7]
        .iter()
        .map(|i| slot(&f, &format!("v(n{i})")))
        .collect();
    let freed = slot(&f, "v(n5)");
    show_signals(&mut f, [5, 25]);
    assert_eq!(distinct_slots(&f), 10);
    assert_eq!(slot(&f, "v(n25)"), freed);
    let after: Vec<usize> = [1, 3, 7]
        .iter()
        .map(|i| slot(&f, &format!("v(n{i})")))
        .collect();
    assert_eq!(after, kept);
}

#[test]
fn colors_stay_across_runs_and_views() {
    let mut f = showing(tran_results());
    toggle_signal(&mut f, "i(v1)");
    toggle_signal(&mut f, "v(out)");
    toggle_signal(&mut f, "i(v1)");
    let before = slot(&f, "v(out)");
    assert_eq!(before, 2);
    simulate(&mut f, tran_results());
    f.harness.get_by_label("Spectrum").click();
    f.frames(4);
    assert_eq!(slot(&f, "v(out)"), before);
    let colors: Vec<usize> = f
        .app_mut()
        .plot
        .clone()
        .traces(&tran_results().plots[0])
        .iter()
        .map(|t| t.color.index())
        .collect();
    assert_eq!(colors, [0, 2]);
}

/// Every line and fill color of the last frame.
fn drawn_colors(f: &Fixture) -> Vec<egui::Color32> {
    fn walk(shape: &egui::Shape, out: &mut Vec<egui::Color32>) {
        match shape {
            egui::Shape::Vec(shapes) => shapes.iter().for_each(|s| walk(s, out)),
            egui::Shape::Path(path) => {
                if let egui::epaint::ColorMode::Solid(color) = path.stroke.color {
                    out.push(color);
                }
            }
            egui::Shape::LineSegment { stroke, .. } => out.push(stroke.color),
            egui::Shape::Rect(rect) => out.push(rect.fill),
            _ => {}
        }
    }
    let mut out = Vec::new();
    for clipped in &f.harness.output().shapes {
        walk(&clipped.shape, &mut out);
    }
    out
}

#[test]
fn traces_and_squares_take_the_palette_of_the_theme() {
    // contracts/trace-colors.md, slot 0.
    let dark = egui::Color32::from_rgb(0x06, 0xd2, 0x64);
    let light = egui::Color32::from_rgb(0x1c, 0xa3, 0x6b);
    for (theme, expected, other) in [
        (egui::Theme::Dark, dark, light),
        (egui::Theme::Light, light, dark),
    ] {
        let mut f = fixture();
        f.harness.ctx.set_theme(theme);
        simulate(&mut f, voltages(1));
        let closed = drawn_colors(&f).iter().filter(|&&c| c == expected).count();
        assert!(closed > 0, "the trace in {theme:?}");
        assert!(!drawn_colors(&f).contains(&other), "{theme:?}");
        open_signals(&mut f);
        let open = drawn_colors(&f).iter().filter(|&&c| c == expected).count();
        assert!(open > closed, "the square of the list in {theme:?}");
    }
}

// --- User story 2: the filter ----------------------------------------------------------------

fn filter_field(f: &Fixture) -> egui_kittest::Node<'_> {
    f.harness
        .get_by_role_and_label(Role::TextInput, "Filter signals")
}

fn type_filter(f: &mut Fixture, text: &str) {
    filter_field(f).focus();
    f.frames(2);
    filter_field(f).type_text(text);
    f.frames(3);
}

/// Empties the filter field, which has the focus.
fn clear_filter(f: &mut Fixture) {
    f.key(Key::A, Modifiers::COMMAND);
    press(f, Key::Backspace);
}

/// Whether the list has a row for `name`.
fn listed(f: &Fixture, name: &str) -> bool {
    signals_button(f)
        .query_by_role_and_label(Role::CheckBox, name)
        .is_some()
}

#[test]
fn typing_narrows_the_list_ignoring_case() {
    let mut f = showing(voltages(200));
    open_signals(&mut f);
    assert!(filter_field(&f).is_focused());
    type_filter(&mut f, "N15");
    for name in ["v(n15)", "v(n150)", "v(n159)"] {
        assert!(listed(&f, name), "{name}");
    }
    for name in ["v(n1)", "v(n51)", "v(n115)"] {
        assert!(!listed(&f, name), "{name}");
    }
    signal_row(&f, "v(n157)").click();
    f.frames(3);
    assert_eq!(displayed(&f), ["v(n1)", "v(n157)"]);
}

#[test]
fn a_filter_that_matches_nothing_is_said() {
    let mut f = showing(tran_results());
    open_signals(&mut f);
    assert!(!has_button(&f, "No signal matches"));
    let full = popup_rect(&f).height();
    type_filter(&mut f, "zz");
    assert!(has_button(&f, "No signal matches"));
    assert!(!listed(&f, "v(in)"));
    assert_eq!(displayed(&f), ["v(in)"], "filtered out, still displayed");
    assert!(has_button(&f, "Signals 1/3"), "counts ignore the filter");
    clear_filter(&mut f);
    for name in ["v(in)", "v(out)", "i(v1)"] {
        assert!(listed(&f, name), "{name}");
    }
    assert!(checked(&f, "v(in)"));
    // The list is as tall again as before the filter.
    assert!((popup_rect(&f).height() - full).abs() < 0.5);
}

#[test]
fn a_long_list_grows_again_after_filtering() {
    let mut f = showing(voltages(100));
    open_signals(&mut f);
    let full = popup_rect(&f).height();
    type_filter(&mut f, "n100");
    assert!(popup_rect(&f).height() < full / 2.0);
    clear_filter(&mut f);
    assert!((popup_rect(&f).height() - full).abs() < 0.5, "{full}");
}

#[test]
fn the_filter_is_empty_each_time_the_list_opens() {
    let mut f = showing(tran_results());
    open_signals(&mut f);
    type_filter(&mut f, "out");
    assert!(!listed(&f, "v(in)"));
    press(&mut f, Key::Escape);
    open_signals(&mut f);
    assert_eq!(filter_field(&f).value().unwrap_or_default(), "");
    assert!(listed(&f, "v(in)"));
}

#[test]
fn the_filter_matches_names_not_the_unavailable_note() {
    let mut f = showing(tran_results());
    f.app_mut().plot.math.push(MathSignal {
        name: "gone".into(),
        expression: "v(zz)".into(),
    });
    f.frames(2);
    open_signals(&mut f);
    type_filter(&mut f, "unavail");
    assert!(has_button(&f, "No signal matches"));
    clear_filter(&mut f);
    type_filter(&mut f, "gon");
    assert!(listed(&f, "gone (unavailable)"));
}

#[test]
fn keys_typed_into_the_filter_stay_there() {
    let mut f = runnable(tran_results());
    open_signals(&mut f);
    let at = f
        .app()
        .plot
        .transform()
        .expect("plot drawn")
        .frame()
        .center();
    f.harness.event(egui::Event::PointerMoved(at));
    f.frames(2);
    for key in [Key::W, Key::Num1] {
        f.harness.key_press(key);
        f.frames(2);
    }
    type_filter(&mut f, "w1");
    assert_eq!(f.app().canvas.tool.0, Tool::Select);
    assert!(f.app().plot.x_cursors.iter().all(Option::is_none));
    assert_eq!(filter_field(&f).value().as_deref(), Some("w1"));
}

// --- User story 3: groups and bulk actions ---------------------------------------------------

/// A transient result that lists a current and a temperature before and between voltages.
fn mixed() -> ResultSet {
    let signal = |name: &str, quantity| vector(name, quantity, vec![0.0, 1.0, 2.0]);
    ResultSet {
        plots: vec![PlotData {
            name: "Transient Analysis".into(),
            analysis: AnalysisKind::Transient,
            scale: vector("time", Quantity::Time, vec![0.0, 1e-3, 2e-3]),
            vectors: vec![
                signal("v(n10)", Quantity::Voltage),
                signal("i(v1)", Quantity::Current),
                signal("temp", Quantity::Other("temperature".into())),
                signal("v(n2)", Quantity::Voltage),
            ],
        }],
    }
}

/// The application showing `mixed()` and two math signals.
fn grouped() -> Fixture {
    let mut f = showing(mixed());
    for (name, expression) in [("zeta", "v(n2) * 2"), ("alpha", "v(n10) * 2")] {
        f.app_mut().plot.math.push(MathSignal {
            name: name.into(),
            expression: expression.into(),
        });
    }
    f.frames(2);
    f
}

fn top_of_row(f: &Fixture, name: &str) -> f32 {
    signal_row(f, name).rect().top()
}

fn heading(f: &Fixture, text: &str) -> Option<f32> {
    signals_button(f)
        .query_by_label(text)
        .map(|node| node.rect().top())
}

/// Activates a button of the list, which may be scrolled out of sight.
fn click_in_list(f: &mut Fixture, label: &str) {
    signals_button(f).get_by_label(label).click_accesskit();
    f.frames(3);
}

fn disabled(f: &Fixture, label: &str) -> bool {
    signals_button(f)
        .get_by_label(label)
        .accesskit_node()
        .is_disabled()
}

#[test]
fn signals_are_grouped_and_ordered_by_name() {
    let mut f = grouped();
    open_signals(&mut f);
    let order = [
        heading(&f, "Voltages").expect("heading"),
        top_of_row(&f, "v(n2)"),
        top_of_row(&f, "v(n10)"),
        heading(&f, "Currents").expect("heading"),
        top_of_row(&f, "i(v1)"),
        heading(&f, "Other").expect("heading"),
        top_of_row(&f, "temp"),
        heading(&f, "Math").expect("heading"),
        top_of_row(&f, "zeta"),
        top_of_row(&f, "alpha"),
    ];
    assert!(order.windows(2).all(|w| w[0] < w[1]), "{order:?}");
    type_filter(&mut f, "i(");
    assert!(heading(&f, "Currents").is_some());
    for absent in ["Voltages", "Other", "Math"] {
        assert_eq!(heading(&f, absent), None, "{absent}");
    }
}

#[test]
fn show_listed_displays_what_the_filter_leaves() {
    let mut f = grouped();
    toggle_signal(&mut f, "v(n10)");
    toggle_signal(&mut f, "temp");
    assert_eq!(displayed(&f), ["temp"]);
    open_signals(&mut f);
    type_filter(&mut f, "v(");
    // `i(v1)` contains no "v(".
    click_in_list(&mut f, "Show listed");
    assert!(list_open(&f));
    assert_eq!(displayed(&f), ["temp", "v(n2)", "v(n10)"]);
    // Colors in the order of the list; `temp` kept its own.
    assert_eq!(
        [slot(&f, "temp"), slot(&f, "v(n2)"), slot(&f, "v(n10)")],
        [0, 1, 2]
    );
    assert!(has_button(&f, "Signals 3/6"));
}

#[test]
fn hide_all_hides_filtered_signals_too() {
    let mut f = grouped();
    toggle_signal(&mut f, "i(v1)");
    open_signals(&mut f);
    type_filter(&mut f, "temp");
    click_in_list(&mut f, "Hide all");
    assert!(list_open(&f));
    assert!(displayed(&f).is_empty());
}

#[test]
fn only_leaves_one_signal() {
    let mut f = showing(voltages(30));
    show_signals(&mut f, 2..=20);
    assert_eq!(displayed(&f).len(), 20);
    open_signals(&mut f);
    let color = slot(&f, "v(n3)");
    click_in_list(&mut f, "Only v(n3)");
    assert_eq!(displayed(&f), ["v(n3)"]);
    assert_eq!(slot(&f, "v(n3)"), color);
    click_in_list(&mut f, "Only v(n25)");
    assert_eq!(displayed(&f), ["v(n25)"]);
    assert_eq!(slot(&f, "v(n25)"), 0);
}

#[test]
fn actions_without_an_effect_are_disabled() {
    let mut f = showing(tran_results());
    open_signals(&mut f);
    assert!(!disabled(&f, "Show listed"));
    assert!(!disabled(&f, "Hide all"));
    click_in_list(&mut f, "Hide all");
    assert!(disabled(&f, "Hide all"));
    type_filter(&mut f, "zz");
    assert!(disabled(&f, "Show listed"));
}

#[test]
fn a_very_long_name_stays_inside_the_list() {
    let mut f = fixture_with_size(640.0, 420.0);
    simulate(&mut f, tran_results());
    let name = "very_long_math_signal_".repeat(8);
    f.app_mut().plot.math.push(MathSignal {
        name: name.clone(),
        expression: "v(in) * 2".into(),
    });
    f.frames(2);
    open_signals(&mut f);
    let popup = popup_rect(&f);
    assert!(
        f.harness.ctx.content_rect().contains_rect(popup),
        "{popup:?}"
    );
    let row = signal_row(&f, &name).rect();
    let only = signals_button(&f)
        .get_by_label(&format!("Only {name}"))
        .rect();
    assert!(row.right() <= only.left(), "{row:?} {only:?}");
    assert!(only.right() <= popup.right(), "{only:?} {popup:?}");
}

// --- Keyboard ownership (research R3) --------------------------------------------------------

/// The application with a schematic that runs without warnings, showing `results`.
fn runnable(results: ResultSet) -> Fixture {
    let mut f = fixture();
    f.app_mut().doc.apply(|s| {
        let at = |x| GridPoint::new(x, 0);
        place_component(s, ComponentKind::Resistor, at(0), Orientation::default());
        place_component(s, ComponentKind::Ground, at(-2), Orientation::default());
        place_component(s, ComponentKind::Ground, at(2), Orientation::default());
        add_text_block(s, GridPoint::new(0, 8), ".tran 10u 5m", TextOrigin::User);
    });
    simulate(&mut f, results);
    f
}

/// Takes the focus from whatever has it, as a click on an empty part of the list does.
fn drop_focus(f: &mut Fixture) {
    f.harness.ctx.memory_mut(|m| {
        if let Some(id) = m.focused() {
            m.surrender_focus(id);
        }
    });
    f.frames(2);
}

#[test]
fn schematic_keys_are_ignored_while_the_list_is_open() {
    let mut f = runnable(tran_results());
    f.key(Key::A, Modifiers::COMMAND);
    assert!(!f.app().canvas.selection.is_empty());
    let components = f.app().doc.schematic.components.len();
    open_signals(&mut f);
    drop_focus(&mut f);
    assert!(list_open(&f));
    press(&mut f, Key::Delete);
    press(&mut f, Key::W);
    assert_eq!(f.app().doc.schematic.components.len(), components);
    assert_eq!(f.app().canvas.tool.0, Tool::Select);

    // After the list closes, they work again.
    let outside = on_canvas(&f);
    f.click_at(outside);
    assert!(!list_open(&f));
    press(&mut f, Key::W);
    assert!(matches!(f.app().canvas.tool.0, Tool::Wire { .. }));
}

#[test]
fn escape_closes_the_list_and_does_nothing_else() {
    let mut f = runnable(tran_results());
    f.key(Key::A, Modifiers::COMMAND);
    let selection = f.app().canvas.selection.clone();
    f.harness.get_by_label("Wire").click();
    f.frames(2);
    let tool = f.app().canvas.tool.0.clone();
    assert!(matches!(tool, Tool::Wire { .. }));
    for focused in [true, false] {
        open_signals(&mut f);
        if !focused {
            drop_focus(&mut f);
        }
        press(&mut f, Key::Escape);
        assert!(!list_open(&f), "focused: {focused}");
        assert_eq!(f.app().canvas.tool.0, tool, "focused: {focused}");
        assert_eq!(f.app().canvas.selection, selection);
    }
}

#[test]
fn run_works_with_the_list_open() {
    let mut f = runnable(tran_results());
    open_signals(&mut f);
    f.sim.script(vec![success(voltages(4))]);
    press(&mut f, Key::F5);
    f.frames(4);
    assert_eq!(f.sim.runs(), 2);
    assert!(list_open(&f));
    assert!(!checked(&f, "v(n4)"));
}

// --- Spec 011: only signals of labeled nodes -------------------------------------------------

/// A voltage of the labeled node, one of the unlabeled one, one inside a subcircuit and a
/// current; the unlabeled voltage comes first.
fn with_unlabeled() -> ResultSet {
    transient(&[
        ("v(n001)", Quantity::Voltage),
        ("v(vin)", Quantity::Voltage),
        ("v(x1.m)", Quantity::Voltage),
        ("i(v1)", Quantity::Current),
        ("i(e.x1.e1)", Quantity::Current),
    ])
}

/// The application showing `results` of the drawing with one labeled node.
fn showing_labeled(results: ResultSet) -> Fixture {
    let mut f = fixture();
    draw_labeled(&mut f);
    simulate(&mut f, results);
    f
}

#[test]
fn the_list_leaves_out_unlabeled_voltages() {
    let mut f = showing_labeled(with_unlabeled());
    assert!(has_button(&f, "Signals 1/2"));
    assert_eq!(displayed(&f), ["v(vin)"], "the default is a listed signal");
    open_signals(&mut f);
    for name in ["v(vin)", "i(v1)"] {
        assert!(listed(&f, name), "{name}");
    }
    for name in ["v(n001)", "v(x1.m)", "i(e.x1.e1)"] {
        assert!(!listed(&f, name), "{name}");
    }
    click_in_list(&mut f, "Show listed");
    assert_eq!(displayed(&f), ["v(vin)", "i(v1)"]);
}

#[test]
fn a_label_lists_its_voltage_and_a_removed_one_drops_it() {
    let mut f = fixture();
    draw_labeled(&mut f);
    label_right_node(&mut f, "mid");
    let named = transient(&[("v(vin)", Quantity::Voltage), ("v(mid)", Quantity::Voltage)]);
    simulate(&mut f, named);
    assert!(has_button(&f, "Signals 1/2"));
    f.app_mut().plot.selected.show("v(mid)");
    f.frames(2);
    // Without the label the node gets a generated name again.
    f.app_mut().doc.apply(|s| {
        s.labels.pop();
    });
    let unnamed = transient(&[
        ("v(vin)", Quantity::Voltage),
        ("v(n001)", Quantity::Voltage),
    ]);
    simulate(&mut f, unnamed);
    assert!(has_button(&f, "Signals 1/1"));
    assert_eq!(displayed(&f), ["v(vin)"]);
}

#[test]
fn the_list_follows_the_circuit_as_it_was_simulated() {
    let mut f = showing_labeled(with_unlabeled());
    // A label added after the run changes nothing until the next one.
    label_right_node(&mut f, "n001");
    f.frames(4);
    assert!(has_button(&f, "Signals 1/2"));
    simulate(&mut f, with_unlabeled());
    // Now `n001` is a label, whatever it looks like.
    assert!(has_button(&f, "Signals 1/3"));
}

/// An operating point whose first signal is that of `first`, as ngspice orders it.
fn operating_point_of(first: &str, others: &[(&str, Quantity)]) -> ResultSet {
    ResultSet {
        plots: vec![PlotData {
            name: "Operating Point".into(),
            analysis: AnalysisKind::Op,
            scale: vector(first, Quantity::Voltage, vec![1.0]),
            vectors: others
                .iter()
                .map(|(name, quantity)| vector(name, quantity.clone(), vec![0.5]))
                .collect(),
        }],
    }
}

fn drawn(f: &Fixture, name: &str) -> bool {
    drawn_texts(f).iter().any(|(t, _)| t == name)
}

#[test]
fn the_operating_point_table_leaves_out_what_the_list_leaves_out() {
    let f = showing_labeled(operating_point_of(
        "v(n001)",
        &[
            ("v(vin)", Quantity::Voltage),
            ("v(x1.m)", Quantity::Voltage),
            ("i(v1)", Quantity::Current),
            ("i(e.x1.e1)", Quantity::Current),
        ],
    ));
    for name in ["v(vin)", "i(v1)"] {
        assert!(drawn(&f, name), "{name}: {:?}", drawn_texts(&f));
    }
    for name in ["v(n001)", "v(x1.m)", "i(e.x1.e1)"] {
        assert!(!drawn(&f, name), "{name}");
    }
}

#[test]
fn an_operating_point_without_anything_to_show_says_what_to_do() {
    let f = showing_labeled(operating_point_of("v(n001)", &[]));
    assert!(!drawn(&f, "v(n001)"));
    let hint = "No signal to show: give the nodes labels and run again.";
    assert!(drawn(&f, hint), "{:?}", drawn_texts(&f));
}

#[test]
fn every_signal_of_a_script_is_listed() {
    let notype = || Quantity::Other("notype".into());
    let mut f = showing_labeled(transient(&[
        ("v(n001)", Quantity::Voltage),
        ("v(vin)", Quantity::Voltage),
        ("first_drop", notype()),
        // What ngspice calls `let copy = v(n001)` and `let cur = i(v1)`.
        ("v(copy)", Quantity::Voltage),
        ("i(cur)", Quantity::Current),
    ]));
    assert!(has_button(&f, "Signals 1/4"));
    open_signals(&mut f);
    for name in ["v(vin)", "v(copy)", "i(cur)", "first_drop"] {
        assert!(listed(&f, name), "{name}");
    }
    assert!(!listed(&f, "v(n001)"));
    signal_row(&f, "first_drop").click_accesskit();
    f.frames(3);
    assert!(checked(&f, "first_drop"));
    assert_eq!(displayed(&f), ["v(vin)", "first_drop"]);
}
