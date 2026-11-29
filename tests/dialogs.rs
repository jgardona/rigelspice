//! Feature 005, US1: every dialog fits its content, is framed, has large buttons and stays inside
//! the window (contracts/ui.md, "Dialog frame" and "Dialogs").

mod common;

use std::sync::Arc;

use common::{
    Fixture, assert_inside, dialog_rect, fixture, fixture_with_size, settle, simulate,
    tran_results, window_rect,
};
use eframe::egui::accesskit::Role;
use eframe::egui::{self, Id, Key, Modifiers, Rect, vec2};
use egui_kittest::kittest::Queryable;
use rigelspice::ui::dialogs::{Dialog, PendingAction, SettingsDialog};
use rigelspice::ui::param_dialog::ParamDialog;
use rigelspice::ui::plot_pane::{MathDialog, MathSignal};
use rigelspice_core::check::CheckWarning;
use rigelspice_core::geometry::{GridPoint, Orientation};
use rigelspice_core::netlist::ImportReport;
use rigelspice_core::schematic::edit::place_component;
use rigelspice_core::schematic::{ComponentKind, NodeName};
use rigelspice_core::sim::{LogLine, RunOutput, Stream};

/// The default and the smallest window.
fn windows() -> [Fixture; 2] {
    [fixture(), fixture_with_size(640.0, 420.0)]
}

fn label_rect(f: &Fixture, label: &str) -> Rect {
    f.harness.get_by_label(label).rect()
}

/// The buttons are large, lie inside the dialog and are apart from each other.
#[track_caller]
fn check_buttons(f: &Fixture, dialog: Rect, labels: &[&str]) {
    let rects: Vec<(&str, Rect)> = labels.iter().map(|l| (*l, label_rect(f, l))).collect();
    for (label, rect) in &rects {
        assert!(
            rect.width() >= 87.5 && rect.height() >= 31.5,
            "{label}: {:?}",
            rect.size()
        );
        assert_inside(dialog, *rect, label);
        assert_inside(window_rect(f), *rect, label);
    }
    for (i, (a_label, a)) in rects.iter().enumerate() {
        for (b_label, b) in &rects[i + 1..] {
            let across = (b.left() - a.right()).max(a.left() - b.right());
            let down = (b.top() - a.bottom()).max(a.top() - b.bottom());
            assert!(
                across.max(down) >= 7.5,
                "{a_label} is too close to {b_label}"
            );
        }
    }
}

/// What the 16 point margin and the 1.5 point border take on each side of a dialog.
const PAD: f32 = 17.5;

/// The space right of the content that reaches furthest equals the margin left of the title.
#[track_caller]
fn assert_fits(f: &Fixture, id: Id, title: &str, content: &[Rect]) {
    let rect = dialog_rect(f, id);
    let heading = label_rect(f, title);
    let widest = content
        .iter()
        .map(Rect::right)
        .fold(heading.right(), f32::max);
    let (left, right) = (heading.left() - rect.left(), rect.right() - widest);
    assert!(
        (right - left).abs() <= 1.5,
        "{title}: {left} left of the content but {right} right of it in {rect:?}"
    );
}

/// The dialog is inside the window, with its title at least 16 inside it and its buttons as they
/// must be.
#[track_caller]
fn check_short(f: &Fixture, id: Id, title: &str, buttons: &[&str]) -> Rect {
    let rect = dialog_rect(f, id);
    assert_inside(window_rect(f), rect, title);
    let heading = label_rect(f, title);
    assert!(
        heading.left() - rect.left() >= 15.5 && heading.top() - rect.top() >= 15.5,
        "{title}: no margin around {heading:?} in {rect:?}"
    );
    assert_inside(rect, heading, title);
    check_buttons(f, rect, buttons);
    rect
}

fn open(f: &mut Fixture, dialog: Dialog) -> Id {
    let id = dialog.area_id();
    f.app_mut().dialog = Some(dialog);
    settle(f);
    id
}

fn long_warnings() -> Vec<String> {
    (0..60)
        .map(|i| format!("warning {i}: the element on this line was kept as text"))
        .collect()
}

#[test]
fn the_short_dialogs_are_framed_and_inside_the_window() {
    let cases: [(Dialog, &str, &[&str]); 6] = [
        (
            Dialog::Error {
                title: "Cannot open the file".to_owned(),
                message: "No such file".to_owned(),
            },
            "Cannot open the file",
            &["OK"],
        ),
        (
            Dialog::ImportReport {
                report: ImportReport {
                    placed_elements: 3,
                    verbatim_lines: 1,
                    notes: vec!["X1 was kept as text".to_owned()],
                },
                warnings: Vec::new(),
            },
            "Netlist imported",
            &["OK"],
        ),
        (
            Dialog::LoadWarnings(vec!["a wire was dropped".to_owned()]),
            "File opened with warnings",
            &["OK"],
        ),
        (
            Dialog::Warnings(vec![CheckWarning::NoGround, CheckWarning::NoAnalysis]),
            "Check before simulation",
            &["Run anyway", "Cancel"],
        ),
        (
            Dialog::Unsaved(PendingAction::New),
            "Unsaved changes",
            &["Save", "Discard", "Cancel"],
        ),
        (
            Dialog::Settings(SettingsDialog::default()),
            "Simulation settings",
            &["Browse…", "Use PATH", "OK", "Cancel"],
        ),
    ];
    for (dialog, title, buttons) in cases {
        for mut f in windows() {
            let id = open(&mut f, dialog.clone());
            check_short(&f, id, title, buttons);
        }
    }
}

#[test]
fn long_content_stays_inside_and_keeps_title_and_buttons() {
    let cases: [(Dialog, &str, &[&str]); 3] = [
        (
            Dialog::LoadWarnings(long_warnings()),
            "File opened with warnings",
            &["OK"],
        ),
        (
            Dialog::Error {
                title: "Cannot save the file".to_owned(),
                message: "x".repeat(3000),
            },
            "Cannot save the file",
            &["OK"],
        ),
        (
            Dialog::Settings(SettingsDialog {
                path: "/very/long".repeat(50),
            }),
            "Simulation settings",
            &["Browse…", "Use PATH", "OK", "Cancel"],
        ),
    ];
    for (dialog, title, buttons) in cases {
        for mut f in windows() {
            let id = open(&mut f, dialog.clone());
            let rect = dialog_rect(&f, id);
            assert_inside(window_rect(&f), rect, title);
            assert_inside(rect, label_rect(&f, title), title);
            // The settings buttons beside the path scroll with the body; the actions do not.
            let actions: Vec<&str> = buttons
                .iter()
                .copied()
                .filter(|b| matches!(*b, "OK" | "Cancel"))
                .collect();
            check_buttons(&f, rect, &actions);
        }
    }
}

#[test]
fn each_dialog_takes_its_own_size() {
    let mut f = fixture();
    let first = open(&mut f, Dialog::LoadWarnings(long_warnings()));
    let tall = dialog_rect(&f, first);
    let second = open(&mut f, Dialog::Unsaved(PendingAction::New));
    assert_ne!(first, second);
    assert!(dialog_rect(&f, second).height() < tall.height() / 2.0);
}

#[test]
fn a_dialog_grows_with_its_content_up_to_the_window() {
    let mut f = fixture();
    let id = open(&mut f, Dialog::LoadWarnings(vec!["one".to_owned()]));
    let small = dialog_rect(&f, id).height();
    f.app_mut().dialog = Some(Dialog::LoadWarnings(long_warnings()));
    settle(&mut f);
    let window = window_rect(&f);
    let rect = dialog_rect(&f, id);
    assert_inside(window, rect, "grown dialog");
    assert!(
        rect.height() > window.height() - 40.0,
        "grew from {small} to only {}",
        rect.height()
    );
}

// Regression (bug dialog-extra-width): short dialogs were at least 420 wide, which left a large
// empty area right of narrow content.
#[test]
fn a_message_dialog_has_the_same_margin_on_both_sides() {
    let question = "The circuit has unsaved changes. Save them first?";
    let cases: [(Dialog, &str, &str, &str); 2] = [
        (
            Dialog::Error {
                title: "Cannot open the file".to_owned(),
                message: "No such file".to_owned(),
            },
            "Cannot open the file",
            "No such file",
            "OK",
        ),
        (
            Dialog::Unsaved(PendingAction::New),
            "Unsaved changes",
            question,
            "Cancel",
        ),
    ];
    for (dialog, title, message, last_button) in cases {
        for mut f in windows() {
            let id = open(&mut f, dialog.clone());
            let content = [label_rect(&f, message), label_rect(&f, last_button)];
            assert_fits(&f, id, title, &content);
        }
    }
}

#[test]
fn a_dialog_widens_with_its_content_up_to_its_greatest_width() {
    let error = |message: String| Dialog::Error {
        title: "Cannot export".to_owned(),
        message,
    };
    let mut f = fixture();
    let id = open(&mut f, error("short".to_owned()));
    let narrow = dialog_rect(&f, id).width();
    f.app_mut().dialog = Some(error("a longer reason ".repeat(20)));
    settle(&mut f);
    let wide = dialog_rect(&f, id).width();
    assert!(wide > narrow + 100.0, "grew from {narrow} to only {wide}");
    assert!(wide <= 440.0 + 2.0 * PAD + 0.5, "{wide} wide");
    f.app_mut().dialog = Some(error("short".to_owned()));
    settle(&mut f);
    let again = dialog_rect(&f, id).width();
    assert!((again - narrow).abs() <= 1.0, "{narrow} became {again}");
}

#[test]
fn the_dialogs_with_full_width_fields_keep_their_greatest_width() {
    let mut f = fixture();
    let id = open(&mut f, Dialog::Settings(SettingsDialog::default()));
    let settings = dialog_rect(&f, id).width();
    assert!((settings - (520.0 + 2.0 * PAD)).abs() <= 1.0, "{settings}");

    let mut f = fixture();
    open_math(&mut f, 0);
    let math = dialog_rect(&f, math_id()).width();
    assert!((math - (520.0 + 2.0 * PAD)).abs() <= 1.0, "{math}");
}

fn log_output(lines: usize) -> RunOutput {
    RunOutput {
        log: (0..lines)
            .map(|i| LogLine {
                stream: Stream::Stdout,
                text: format!("line {i} {}", "-".repeat(200)),
            })
            .collect(),
        ..RunOutput::default()
    }
}

#[track_caller]
fn check_reading(f: &Fixture, id: Id, title: &str, buttons: &[&str]) -> Rect {
    let window = window_rect(f);
    let rect = dialog_rect(f, id);
    assert_inside(window, rect, title);
    assert!(
        rect.width() >= 0.6 * window.width() && rect.height() >= 0.6 * window.height(),
        "{title}: {:?} in {:?}",
        rect.size(),
        window.size()
    );
    assert!(rect.width() >= 420.0, "{title}: {} wide", rect.width());
    assert_inside(rect, label_rect(f, title), title);
    check_buttons(f, rect, buttons);
    rect
}

#[test]
fn the_netlist_view_uses_most_of_the_window_and_follows_it() {
    let text = format!("{}\n", "n".repeat(200)).repeat(300);
    for netlist in [text, ".end\n".to_owned()] {
        for mut f in windows() {
            let id = open(&mut f, Dialog::Netlist(netlist.clone()));
            check_reading(&f, id, "Netlist", &["Copy", "Close"]);
        }
    }
}

#[test]
fn the_output_log_uses_most_of_the_window() {
    for output in [None, Some(log_output(0)), Some(log_output(300))] {
        for mut f in windows() {
            f.app_mut().last_output = output.clone().map(Arc::new);
            let id = open(&mut f, Dialog::Log);
            check_reading(&f, id, "ngspice output", &["Close"]);
        }
    }
}

#[test]
fn a_reading_dialog_follows_the_window_size() {
    let mut f = fixture();
    let id = open(&mut f, Dialog::Netlist(".end\n".to_owned()));
    let first = check_reading(&f, id, "Netlist", &["Copy", "Close"]);
    f.harness.set_size(vec2(1600.0, 1000.0));
    settle(&mut f);
    let larger = check_reading(&f, id, "Netlist", &["Copy", "Close"]);
    assert!(larger.width() > first.width() && larger.height() > first.height());
    f.harness.set_size(vec2(640.0, 420.0));
    settle(&mut f);
    check_reading(&f, id, "Netlist", &["Copy", "Close"]);
}

fn param_id() -> Id {
    Id::unique("param_dialog")
}

fn edit(f: &mut Fixture, kind: ComponentKind) {
    let id = f
        .app_mut()
        .doc
        .apply(|s| place_component(s, kind, GridPoint::new(10, 10), Orientation::default()));
    let dialog = ParamDialog::open(&f.app().doc.schematic, id).expect("editable");
    f.app_mut().param_dialog = Some(dialog);
    settle(f);
}

/// The title of the open parameter popup.
fn param_title(f: &Fixture) -> String {
    let dialog = f.app().param_dialog.as_ref().expect("popup open");
    format!("{} — {}", dialog.designator, dialog.kind.display_name())
}

#[test]
fn the_parameter_popup_is_framed_for_every_kind_of_content() {
    for kind in [
        ComponentKind::Resistor,
        ComponentKind::Nmos,
        ComponentKind::CurrentSwitch,
        ComponentKind::PwlVoltageSource,
    ] {
        for mut f in windows() {
            edit(&mut f, kind);
            let title = param_title(&f);
            check_short(&f, param_id(), &title, &["OK", "Cancel"]);
        }
    }
}

/// The rectangle of the text field named `label`.
fn input_rect(f: &Fixture, label: &str) -> Rect {
    f.harness
        .get_by_role_and_label(Role::TextInput, label)
        .rect()
}

// Regression (bug dialog-extra-width).
#[test]
fn the_parameter_popup_has_the_same_margin_on_both_sides() {
    for kind in [
        ComponentKind::Resistor,
        ComponentKind::SchottkyDiode,
        ComponentKind::Nmos,
    ] {
        for mut f in windows() {
            edit(&mut f, kind);
            let title = param_title(&f);
            let content = [input_rect(&f, "Designator"), label_rect(&f, "Cancel")];
            assert_fits(&f, param_id(), &title, &content);
        }
    }
}

#[test]
fn an_error_text_in_the_popup_is_not_squeezed() {
    for mut f in windows() {
        edit(&mut f, ComponentKind::Resistor);
        f.app_mut()
            .param_dialog
            .as_mut()
            .expect("popup open")
            .designator = format!("X{}", "long ".repeat(60));
        settle(&mut f);
        let errors = f
            .app()
            .param_dialog
            .as_ref()
            .expect("open")
            .errors(&f.app().doc.schematic);
        let message = label_rect(&f, &errors["designator"].to_string());
        assert!(message.width() >= 150.0, "error text: {message:?}");
    }
}

#[test]
fn the_buttons_inside_the_parameter_popup_are_large() {
    let mut f = fixture();
    edit(&mut f, ComponentKind::CurrentSwitch);
    check_buttons(&f, dialog_rect(&f, param_id()), &["Pick source"]);

    let mut f = fixture();
    edit(&mut f, ComponentKind::PwlVoltageSource);
    check_buttons(
        &f,
        dialog_rect(&f, param_id()),
        &["Remove point 1", "Add point"],
    );
}

#[test]
fn many_points_keep_the_actions_in_view() {
    for mut f in windows() {
        edit(&mut f, ComponentKind::PwlVoltageSource);
        let dialog = f.app_mut().param_dialog.as_mut().expect("popup open");
        dialog.points = (0..20).map(|i| (format!("{i}m"), "1".to_owned())).collect();
        settle(&mut f);
        let title = param_title(&f);
        check_short(&f, param_id(), &title, &["OK", "Cancel"]);
    }
}

#[test]
fn an_error_text_is_visible_and_never_widens_the_popup_past_the_window() {
    for mut f in windows() {
        edit(&mut f, ComponentKind::Resistor);
        let before = dialog_rect(&f, param_id());
        let dialog = f.app_mut().param_dialog.as_mut().expect("popup open");
        dialog.designator = format!("X{}", "long ".repeat(60));
        settle(&mut f);
        let schematic = &f.app().doc.schematic;
        let errors = f
            .app()
            .param_dialog
            .as_ref()
            .expect("open")
            .errors(schematic);
        let message = errors["designator"].to_string();
        let rect = dialog_rect(&f, param_id());
        assert_inside(window_rect(&f), rect, "popup with an error");
        assert_inside(rect, label_rect(&f, &message), "error text");
        if window_rect(&f).height() > 500.0 {
            assert!(rect.height() > before.height(), "the popup grew");
        }
        check_buttons(&f, rect, &["OK", "Cancel"]);
    }
}

/// The rectangle of the focused widget and the part of it that can be seen.
fn focused(f: &Fixture) -> Option<(Rect, Rect)> {
    let id = f.harness.ctx.memory(|m| m.focused())?;
    let response = f.harness.ctx.read_response(id)?;
    Some((response.rect, response.interact_rect))
}

#[test]
fn keyboard_focus_is_scrolled_into_view() {
    let mut f = fixture_with_size(640.0, 420.0);
    edit(&mut f, ComponentKind::Nmos);
    let mut seen = 0;
    for step in 0..30 {
        f.key(Key::Tab, Modifiers::NONE);
        // Scrolling is animated.
        f.frames(30);
        let Some((rect, visible)) = focused(&f) else {
            continue;
        };
        seen += 1;
        assert!(
            visible.height() >= rect.height() - 1.0,
            "step {step}: {rect:?} shows only {visible:?}"
        );
        assert_inside(dialog_rect(&f, param_id()), visible, "focused widget");
    }
    assert!(seen > 10, "only {seen} widgets took the focus");
}

fn math_id() -> Id {
    Id::unique("math_dialog")
}

fn open_math(f: &mut Fixture, signals: usize) {
    simulate(f, tran_results());
    let plot = &mut f.app_mut().plot;
    plot.math = (0..signals)
        .map(|i| MathSignal {
            name: format!("m{i}"),
            expression: "v(in) - v(out)".to_owned(),
        })
        .collect();
    plot.math_dialog = Some(MathDialog::default());
    settle(f);
}

#[test]
fn the_math_dialog_is_framed_and_inside_the_window() {
    for signals in [0, 12] {
        for mut f in windows() {
            open_math(&mut f, signals);
            check_short(&f, math_id(), "Math signals", &["Add", "Close"]);
        }
    }
}

#[test]
fn the_buttons_inside_the_math_dialog_are_large() {
    let mut f = fixture();
    open_math(&mut f, 1);
    check_buttons(
        &f,
        dialog_rect(&f, math_id()),
        &["Edit m0", "Remove m0", "+ v(out)"],
    );
}

fn prompt_id() -> Id {
    Id::unique("node_label_prompt")
}

/// The four corners of the canvas, a little inside it.
fn corners(f: &Fixture) -> [egui::Pos2; 4] {
    let r = f
        .app()
        .canvas
        .canvas_rect
        .expect("canvas drawn")
        .shrink(6.0);
    [
        r.left_top() + vec2(0.0, 24.0),
        r.right_top() + vec2(0.0, 24.0),
        r.left_bottom(),
        r.right_bottom(),
    ]
}

fn place_label(f: &mut Fixture, at: egui::Pos2) {
    f.key(Key::L, Modifiers::NONE);
    f.click_at(at);
    settle(f);
    assert!(f.app().canvas.label_prompt.is_some(), "prompt at {at:?}");
}

#[test]
fn the_node_label_prompt_is_large_and_stays_inside_the_window() {
    for size in [vec2(1280.0, 820.0), vec2(640.0, 420.0)] {
        for corner in 0..4 {
            let mut f = fixture_with_size(size.x, size.y);
            let at = corners(&f)[corner];
            place_label(&mut f, at);
            let rect = dialog_rect(&f, prompt_id());
            assert_inside(window_rect(&f), rect, "label prompt");
            assert!(rect.width() >= 280.0, "{} wide", rect.width());
            check_buttons(&f, rect, &["OK", "Cancel"]);
        }
    }
}

#[test]
fn the_node_label_prompt_shows_errors_and_keeps_its_keys() {
    let mut f = fixture();
    let at = f.grid_to_screen(GridPoint::new(10, 10));
    place_label(&mut f, at);
    f.app_mut().canvas.label_prompt.as_mut().expect("open").text = "a b".to_owned();
    f.frames(1);
    f.key(Key::Enter, Modifiers::NONE);
    settle(&mut f);
    let message = NodeName::new("a b").expect_err("invalid").to_string();
    let rect = dialog_rect(&f, prompt_id());
    assert_inside(rect, label_rect(&f, &message), "error text");
    f.key(Key::Escape, Modifiers::NONE);
    assert!(f.app().canvas.label_prompt.is_none());
    assert!(f.app().doc.schematic.labels.is_empty());

    place_label(&mut f, at);
    f.harness.event(egui::Event::Text("out".to_owned()));
    f.frames(1);
    f.key(Key::Enter, Modifiers::NONE);
    assert!(f.app().canvas.label_prompt.is_none());
    assert_eq!(f.app().doc.schematic.labels.len(), 1);
}
