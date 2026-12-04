//! Feature 020: the bottom panel, with a scripted simulator.

mod common;

use std::sync::Arc;
use std::sync::atomic::Ordering;

use common::{
    Fixture, draw_labeled, fixture, fixture_with_bottom_panel, fixture_with_settings, log_line,
    settings, success, tran_results, window_rect,
};
use eframe::egui::{self, Key, Modifiers, Rect, accesskit::Role, vec2};
use egui_kittest::kittest::{NodeT, Queryable};
use rigelspice::app::RunState;
use rigelspice::settings::{DockSide, Settings};
use rigelspice::ui::bottom_panel::{BottomTab, MIN_HEIGHT};
use rigelspice::ui::dialogs::Dialog;
use rigelspice::ui::menu::Command;
use rigelspice_core::sim::{LogUpdate, RunOutput, RunStatus, SimError};

const IDLE: &str = "No simulation has run yet";

/// An open panel over a circuit that passes the checks or is accepted anyway.
fn app() -> Fixture {
    let mut f = fixture_with_bottom_panel();
    draw_labeled(&mut f);
    f.frames(2);
    f
}

fn shows(f: &Fixture, text: &str) -> bool {
    f.harness.query_all_by_label(text).next().is_some()
}

/// The widget of the bottom panel with this name: the lowest of those so named.
fn lowest<'a>(f: &'a Fixture, label: &'a str) -> egui_kittest::Node<'a> {
    f.harness
        .query_all_by_role_and_label(Role::Button, label)
        .max_by(|a, b| a.rect().top().total_cmp(&b.rect().top()))
        .unwrap_or_else(|| panic!("no button {label}"))
}

fn click(f: &mut Fixture, label: &str) {
    lowest(f, label).click();
    f.frames(3);
}

fn enabled(f: &Fixture, label: &str) -> bool {
    !lowest(f, label).accesskit_node().is_disabled()
}

/// Clicks **Simulate** and accepts the check warnings of the circuit.
fn simulate(f: &mut Fixture) {
    click(f, "Simulate");
    if f.harness.query_by_label("Run anyway").is_some() {
        f.harness.get_by_label("Run anyway").click();
        f.frames(3);
    }
}

fn update(lines: &[&str], progress: Option<&str>) -> LogUpdate {
    LogUpdate {
        lines: lines.iter().map(|l| log_line(l)).collect(),
        progress: progress.map(str::to_owned),
    }
}

fn failed(line: &str) -> RunStatus {
    RunStatus::Failed(
        Arc::new(RunOutput {
            log: vec![log_line(line)],
            ..RunOutput::default()
        }),
        SimError::Exit { code: Some(1) },
    )
}

fn canvas(f: &Fixture) -> Rect {
    f.app().canvas.canvas_rect.expect("canvas drawn")
}

#[test]
fn before_any_run_it_says_so_and_only_simulate_is_enabled() {
    let f = app();
    assert!(shows(&f, IDLE));
    assert!(enabled(&f, "Simulate"));
    assert!(!enabled(&f, "Stop"));
}

#[test]
fn simulate_starts_one_run_and_shows_its_lines_as_they_arrive() {
    let mut f = app();
    f.sim.updates.lock().unwrap().extend([
        update(&["first line"], Some("value : 1")),
        update(&["second line"], Some("value : 2")),
    ]);
    simulate(&mut f);
    assert_eq!(f.sim.runs(), 1);
    assert!(shows(&f, "Simulation running…"));
    assert!(shows(&f, "first line") && shows(&f, "second line"));
    assert!(!enabled(&f, "Simulate"));
    assert!(enabled(&f, "Stop"));
}

#[test]
fn check_warnings_are_asked_about_as_from_the_menu() {
    let mut f = app();
    click(&mut f, "Simulate");
    assert!(matches!(f.app().dialog, Some(Dialog::Warnings(_))));
    assert_eq!(f.sim.runs(), 0);
}

#[test]
fn success_and_failure_are_reported_in_the_panel() {
    let mut f = app();
    f.sim.script(vec![success(tran_results())]);
    simulate(&mut f);
    assert!(shows(&f, "Simulation succeeded"));

    f.sim.script(vec![failed("Error: unknown subckt")]);
    simulate(&mut f);
    assert!(matches!(f.app().run_state, RunState::Failed(_)));
    assert_eq!(f.app().dialog, None, "no log window opens");
    assert!(shows(&f, "Error: unknown subckt"));
    assert!(shows(&f, &f.app().status_text()));
}

#[test]
fn a_run_that_cannot_start_leaves_no_earlier_log() {
    let mut f = app();
    f.sim.script(vec![failed("Error: earlier")]);
    simulate(&mut f);
    assert!(shows(&f, "Error: earlier"));
    // Two names on one node: the netlist cannot be generated.
    f.app_mut().doc.apply(|s| {
        use rigelspice_core::schematic::NodeName;
        rigelspice_core::schematic::edit::add_label(
            s,
            rigelspice_core::geometry::GridPoint::new(-2, 0),
            NodeName::new("other").unwrap(),
        );
    });
    f.frames(2);
    simulate(&mut f);
    assert!(matches!(f.app().run_state, RunState::Failed(_)));
    assert!(!shows(&f, "Error: earlier"));
}

#[test]
fn a_new_run_clears_the_log() {
    let mut f = app();
    f.sim.script(vec![failed("Error: earlier")]);
    simulate(&mut f);
    simulate(&mut f);
    assert!(!shows(&f, "Error: earlier"));
}

#[test]
fn a_run_and_show_output_log_open_a_retracted_panel() {
    let mut f = fixture();
    draw_labeled(&mut f);
    f.app_mut().bottom.tab = BottomTab::Compiler;
    f.app_mut()
        .execute(&egui::Context::default(), Command::ShowLog);
    f.frames(2);
    assert!(f.app().settings.bottom_open);
    assert_eq!(f.app().bottom.tab, BottomTab::Simulation);

    f.app_mut().settings.bottom_open = false;
    f.app_mut().bottom.tab = BottomTab::Compiler;
    f.key(Key::F5, Modifiers::NONE);
    f.harness.get_by_label("Run anyway").click();
    f.frames(3);
    assert!(f.app().settings.bottom_open);
    assert_eq!(f.app().bottom.tab, BottomTab::Simulation);
}

#[test]
fn copy_log_copies_every_line() {
    let mut f = app();
    f.sim
        .updates
        .lock()
        .unwrap()
        .push_back(update(&["alpha", "beta"], None));
    simulate(&mut f);
    f.harness.get_by_label("alpha").click_secondary();
    f.frames(3);
    f.harness.get_by_label("Copy log").click();
    f.harness.step();
    let copied = f
        .harness
        .output()
        .platform_output
        .commands
        .iter()
        .find_map(|c| match c {
            egui::OutputCommand::CopyText(text) => Some(text.clone()),
            _ => None,
        });
    assert_eq!(copied.as_deref(), Some("alpha\nbeta"));
}

#[test]
fn stop_cancels_and_keeps_the_log_and_the_last_results() {
    let mut f = app();
    f.sim.script(vec![success(tran_results())]);
    simulate(&mut f);
    f.sim
        .updates
        .lock()
        .unwrap()
        .push_back(update(&["partial"], Some("value : 1")));
    simulate(&mut f);
    click(&mut f, "Stop");
    assert!(f.sim.cancelled.load(Ordering::SeqCst));
    assert_eq!(f.app().run_state, RunState::Stopped);
    assert!(shows(&f, "Simulation stopped") && shows(&f, "partial"));
    assert!(!shows(&f, "value : 1"), "progress ends with the run");
    assert!(f.app().shown_results().is_some());
    assert!(enabled(&f, "Simulate") && !enabled(&f, "Stop"));
}

#[test]
fn a_run_that_ends_as_stop_is_pressed_has_one_final_state() {
    let mut f = app();
    f.sim
        .script(vec![RunStatus::Running, success(tran_results())]);
    f.key(Key::F5, Modifiers::NONE);
    f.harness.get_by_label("Run anyway").click();
    f.harness.step();
    f.app_mut()
        .execute(&egui::Context::default(), Command::Stop);
    f.frames(4);
    assert!(!f.app().is_running());
    assert!(matches!(
        f.app().run_state,
        RunState::Succeeded | RunState::Stopped
    ));
}

#[test]
fn the_chevron_and_the_selected_tab_retract_and_a_tab_expands() {
    let mut f = app();
    let (height, open) = (f.app().settings.bottom_height, canvas(&f));
    click(&mut f, "Retract panel");
    assert!(!f.app().settings.bottom_open);
    assert!(!shows(&f, IDLE));
    assert!(canvas(&f).height() > open.height() + 80.0);

    click(&mut f, "Compiler");
    assert!(f.app().settings.bottom_open);
    assert_eq!(f.app().bottom.tab, BottomTab::Compiler);
    assert_eq!(f.app().settings.bottom_height, height);
    click(&mut f, "Compiler");
    assert!(!f.app().settings.bottom_open);
    click(&mut f, "Expand panel");
    assert!(f.app().settings.bottom_open);
}

/// Drags the upper edge of the panel to the height `y` of the window.
fn drag_edge(f: &mut Fixture, y: f32) {
    let edge = egui::pos2(400.0, canvas(f).bottom() + 0.5);
    f.drag(edge, egui::pos2(400.0, y), Modifiers::NONE);
    f.frames(2);
}

#[test]
fn the_upper_edge_resizes_within_limits() {
    let mut f = app();
    let start = f.app().settings.bottom_height;
    let edge = canvas(&f).bottom();
    drag_edge(&mut f, edge - 100.0);
    assert!(f.app().settings.bottom_height > start + 60.0);
    drag_edge(&mut f, 0.0);
    let window = window_rect(&f).height();
    assert!(f.app().settings.bottom_height <= 0.6 * window + 1.0);
    assert!(canvas(&f).height() > 0.0);
    drag_edge(&mut f, window - 1.0);
    assert!((f.app().settings.bottom_height - MIN_HEIGHT).abs() < 2.0);
}

#[test]
fn a_restart_restores_a_retracted_or_resized_panel() {
    let mut f = fixture_with_settings(Settings {
        bottom_height: 300.0,
        ..Settings::default()
    });
    f.frames(2);
    assert!((f.app().settings.bottom_height - 300.0).abs() < 2.0);
    let retracted = fixture_with_settings(settings());
    assert!(!retracted.app().settings.bottom_open);
    assert!(!shows(&retracted, IDLE));
}

#[test]
fn in_a_small_window_the_panels_do_not_overlap() {
    let mut f = fixture_with_settings(Settings {
        plot_visible: true,
        dock_side: DockSide::Bottom,
        ..Settings::default()
    });
    f.harness.set_size(vec2(640.0, 480.0));
    f.frames(6);
    let simulate_top = lowest(&f, "Simulate").rect().top();
    assert!(canvas(&f).bottom() <= simulate_top);
    assert!(window_rect(&f).contains_rect(lowest(&f, "Compiler").rect()));
    click(&mut f, "Retract panel");
    assert!(!f.app().settings.bottom_open);
}

#[test]
fn the_compiler_tab_is_a_placeholder_and_keeps_the_log() {
    let mut f = app();
    f.sim.script(vec![failed("Error: kept")]);
    simulate(&mut f);
    click(&mut f, "Compiler");
    assert!(shows(&f, "The compiler is not available yet."));
    assert!(!shows(&f, "Stop") && !shows(&f, "Error: kept"));
    f.app_mut().bottom.tab = BottomTab::Simulation;
    f.frames(2);
    assert!(shows(&f, "Error: kept"));
}

#[test]
fn a_run_leaves_the_schematic_in_view_under_a_plot_pane() {
    for side in [DockSide::Top, DockSide::Bottom] {
        let mut f = fixture_with_settings(Settings {
            dock_side: side,
            ..Settings::default()
        });
        f.harness.set_size(vec2(1000.0, 700.0));
        draw_labeled(&mut f);
        f.frames(4);
        f.sim.script(vec![success(tran_results())]);
        simulate(&mut f);
        f.frames(6);
        assert!(f.app().settings.plot_visible && f.app().settings.bottom_open);
        assert!(canvas(&f).height() >= 100.0, "{side:?}: {:?}", canvas(&f));
    }
}
