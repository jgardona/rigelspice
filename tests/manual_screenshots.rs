//! Feature 006, US1: the screenshots and example circuits of the user manual (research R2).
//!
//! Every scene drives the application, checks that the texts it is about are on screen, and
//! renders it offscreen with the real renderer; simulations run the real ngspice. Nothing in the
//! repository is written unless `RIGELSPICE_UPDATE_ASSETS=1`:
//!
//! ```sh
//! RIGELSPICE_UPDATE_ASSETS=1 cargo test --features render-tests --test manual_screenshots
//! ```
//!
//! The documented setup is a window of 1000 × 700 points at one pixel per point, the dark theme,
//! the default text sizes and the bundled Noto Sans font.

#![cfg(feature = "render-tests")]

mod common;

#[path = "common/assets.rs"]
mod assets;
#[path = "common/examples.rs"]
mod examples;

use std::fs::{self, File};
use std::io::BufWriter;
use std::path::PathBuf;
use std::thread::sleep;
use std::time::{Duration, Instant};

use assets::{repo_path, update_requested};
use common::{
    FakeBrowser, FakeDialogs, FakeSimulator, Fixture, TempDir, ac_view_list, compat_list,
    dialog_rect, drawn_texts, open_compat_list, open_settings, open_signals, settle, toggle_signal,
    wait_for_library,
};
use eframe::egui::accesskit::Role;
use eframe::egui::{self, Key, Modifiers, Rect, pos2, vec2};
use egui_kittest::Harness;
use egui_kittest::kittest::Queryable;
use examples::{Stage, upright};
use rigelspice::app::{RigelApp, RunState};
use rigelspice::settings::{Settings, ThemeChoice};
use rigelspice::ui::component_bar::PanelGroup;
use rigelspice::ui::file_component_dialog::FileComponentDialog;
use rigelspice::ui::menu::Command;
use rigelspice::ui::painting::dialog::PaintingDialog;
use rigelspice::ui::param_dialog::ParamDialog;
use rigelspice::ui::plot_pane::{AcMode, Layout, MathDialog};
use rigelspice_core::document::Document;
use rigelspice_core::document::io::save;
use rigelspice_core::geometry::{GridPoint, Orientation};
use rigelspice_core::library::ModelLibrary;
use rigelspice_core::netlist::generate;
use rigelspice_core::painting::{
    Alpha, Angle, ArcSpan, ArcStart, Area, Fill, FillPattern, HeadSize, HeadStyle, Ink, InkColor,
    LineStyle, LineWidth, PaintPoint, Picture, Shape, Stroke, TextSize,
};
use rigelspice_core::schematic::edit::{
    add_label, add_painting, add_text_block, add_wire, place_component, set_param,
};
use rigelspice_core::schematic::{ComponentKind, NodeName, Schematic, TextOrigin};
use rigelspice_core::sim::ngspice::NgspiceSimulator;
use rigelspice_core::sim::{
    AnalysisKind, CompatMode, ResultSet, RunRequest, RunStatus, Simulator, VectorData,
};
use rigelspice_core::units::Value;

/// The window of the documented setup.
const WIDTH: f32 = 1000.0;
/// Its height.
const HEIGHT: f32 = 700.0;
/// The widest image the manual may hold, so that GitHub shows it at nearly full size.
const WIDEST: u32 = 1000;
/// The height of the plot pane in the plot scenes.
const PLOT: f32 = 470.0;

// ---------------------------------------------------------------- framework

/// The application in the documented setup, with the real simulator.
fn app_sized(height: f32, settings: Settings) -> Fixture {
    let dialogs = FakeDialogs::default();
    let browser = FakeBrowser::default();
    let app = RigelApp::new(
        Box::new(NgspiceSimulator::new()),
        Box::new(dialogs.clone()),
        settings,
    )
    .with_web_browser(Box::new(browser.clone()));
    let mut harness = Harness::builder()
        .with_size(vec2(WIDTH, height))
        .with_pixels_per_point(1.0)
        .with_accessibility_check(false)
        .with_max_steps(64)
        .with_step_dt(1.0 / 60.0)
        .wgpu()
        .build_ui_state(|ui: &mut egui::Ui, app: &mut RigelApp| app.show(ui), app);
    harness.ctx.set_theme(egui::Theme::Dark);
    harness.run_steps(4);
    Fixture {
        harness,
        // Not used: the application has the real simulator.
        sim: FakeSimulator::default(),
        dialogs,
        browser,
    }
}

fn app() -> Fixture {
    app_sized(HEIGHT, common::settings())
}

/// The application with a tall plot pane.
fn plot_app() -> Fixture {
    app_sized(
        HEIGHT,
        Settings {
            plot_size: PLOT,
            ..common::settings()
        },
    )
}

/// Shows `schematic`, fitted to the canvas.
fn show(f: &mut Fixture, schematic: Schematic) {
    f.app_mut().doc = Document::from_loaded(schematic, None);
    f.app_mut().canvas.fit_request = true;
    settle(f);
}

/// Runs the simulation, waits for its results, and retracts the bottom panel that the run
/// opened: its log names temporary files, which differ in every run.
fn simulate(f: &mut Fixture) {
    // Retracted before any frame, so that the plot pane never shares the window with the panel.
    f.app_mut().run_simulation();
    f.app_mut().settings.bottom_open = false;
    f.frames(1);
    let start = Instant::now();
    while f.app().is_running() {
        assert!(
            start.elapsed() < Duration::from_secs(30),
            "the simulation takes too long"
        );
        sleep(Duration::from_millis(20));
        f.frames(1);
    }
    assert_eq!(f.app().run_state, RunState::Succeeded);
    settle(f);
}

/// The results of the last run.
fn results(f: &Fixture) -> &ResultSet {
    f.app()
        .last_success
        .as_ref()
        .and_then(|output| output.results.as_ref())
        .expect("results")
}

/// Shows the plot of this analysis.
fn analysis(f: &mut Fixture, kind: AnalysisKind) {
    let index = results(f)
        .plots
        .iter()
        .position(|p| p.analysis == kind)
        .expect("the analysis ran");
    f.app_mut().plot.select_plot(index);
    settle(f);
    click(f, "Reset view");
}

/// Shows exactly these signals.
fn display(f: &mut Fixture, wanted: &[&str]) {
    let index = f.app().plot.plot_index;
    let names: Vec<String> = results(f).plots[index]
        .vectors
        .iter()
        .map(|v| v.name.clone())
        .collect();
    open_signals(f);
    f.harness.get_by_label("Hide all").click();
    f.frames(3);
    f.key(Key::Escape, Modifiers::NONE);
    for name in wanted {
        assert!(
            names.iter().any(|n| n == name),
            "{name} is not in {names:?}"
        );
        toggle_signal(f, name);
        settle(f);
    }
}

fn click(f: &mut Fixture, label: &str) {
    f.harness.get_by_label(label).click();
    settle(f);
}

/// Switches on the measurements of `signal`.
fn measure(f: &mut Fixture, signal: &str) {
    click(f, "Measure");
    // An AC trace is named after its signal and what is drawn of it.
    f.harness
        .get_by_label_contains(&format!("Measure {signal}"))
        .click();
    settle(f);
    f.key(Key::Escape, Modifiers::NONE);
    settle(f);
}

/// Adds a measurement to the only measured signal.
fn choose(f: &mut Fixture, kind: &str) {
    click(f, "Measure");
    f.harness
        .get_by_label_contains("Choose measurements")
        .click();
    settle(f);
    click(f, kind);
    f.key(Key::Escape, Modifiers::NONE);
    settle(f);
}

/// What of the window a picture shows.
#[derive(Clone, Copy)]
enum Region {
    Window,
    Part(Rect),
}

/// A dialog with a little of what surrounds it.
fn dialog(f: &Fixture, id: egui::Id) -> Region {
    Region::Part(dialog_rect(f, id).expand(16.0))
}

fn app_dialog(f: &Fixture) -> Region {
    let id = f.app().dialog.as_ref().expect("a dialog").area_id();
    dialog(f, id)
}

/// Checks that the scene shows what it is about, renders it, and writes
/// `docs/manual/images/<name>.png` when asked to. The pointer is wherever the scene left it.
fn capture_as_is(f: &mut Fixture, name: &str, required: &[&str], region: Region) {
    let texts = drawn_texts(f);
    for wanted in required {
        assert!(
            texts.iter().any(|(text, _)| text.contains(wanted)),
            "{name}: `{wanted}` is not on screen"
        );
    }
    let image = f.harness.render().expect("offscreen rendering");
    let (width, height) = (image.width(), image.height());
    let (left, top, right, bottom) = match region {
        Region::Window => (0, 0, width, height),
        Region::Part(rect) => (
            rect.left().max(0.0).floor() as u32,
            rect.top().max(0.0).floor() as u32,
            (rect.right().ceil() as u32).min(width),
            (rect.bottom().ceil() as u32).min(height),
        ),
    };
    assert!(left < right && top < bottom, "{name}: nothing to show");
    assert!(right - left <= WIDEST, "{name}: {} px wide", right - left);
    if !update_requested() {
        return;
    }
    let stride = width as usize * 4;
    let pixels: Vec<u8> = (top..bottom)
        .flat_map(|row| {
            let start = row as usize * stride + left as usize * 4;
            let end = row as usize * stride + right as usize * 4;
            image.as_raw()[start..end].iter().copied()
        })
        .collect();
    let folder = repo_path("docs/manual/images");
    fs::create_dir_all(&folder).expect("create the image folder");
    let file = File::create(folder.join(format!("{name}.png"))).expect("create the image");
    let mut encoder = png::Encoder::new(BufWriter::new(file), right - left, bottom - top);
    encoder.set_color(png::ColorType::Rgba);
    encoder.set_depth(png::BitDepth::Eight);
    encoder.set_compression(png::Compression::High);
    encoder
        .write_header()
        .and_then(|mut writer| writer.write_image_data(&pixels))
        .expect("write the image");
}

/// As [`capture_as_is`], with the pointer out of the window.
fn capture(f: &mut Fixture, name: &str, required: &[&str], region: Region) {
    f.harness.event(egui::Event::PointerGone);
    settle(f);
    capture_as_is(f, name, required, region);
}

// ---------------------------------------------------------------- example circuits

/// The text RigelSpice saves for a schematic.
fn saved(schematic: Schematic) -> String {
    let dir = TempDir::new("example");
    let path: PathBuf = dir.path().join("example.cir");
    save(&mut Document::from_loaded(schematic, None), &path).expect("save");
    fs::read_to_string(path).expect("read")
}

#[test]
fn the_example_files_are_those_the_application_saves() {
    for (name, schematic) in examples::all() {
        let path = repo_path(&format!("docs/manual/examples/{name}"));
        let expected = saved(schematic);
        if update_requested() {
            fs::create_dir_all(path.parent().expect("a folder")).expect("create the folder");
            fs::write(&path, &expected).expect("write the example");
        }
        let committed = fs::read_to_string(&path).unwrap_or_else(|e| panic!("{name}: {e}"));
        assert_eq!(committed, expected, "{name} is out of date");
    }
}

fn run(schematic: &Schematic) -> ResultSet {
    let netlist = generate(schematic).expect("netlist").text();
    let mut handle = NgspiceSimulator::new()
        .start(RunRequest {
            netlist,
            working_dir_hint: None,
            ngspice_path: None,
            compat_mode: Default::default(),
        })
        .expect("start ngspice");
    let start = Instant::now();
    loop {
        match handle.poll() {
            RunStatus::Running => {
                assert!(start.elapsed() < Duration::from_secs(30), "too long");
                sleep(Duration::from_millis(10));
            }
            RunStatus::Succeeded(out) => return out.results.clone().expect("results"),
            other => panic!("the run failed: {other:?}"),
        }
    }
}

#[test]
fn every_example_simulates() {
    for (name, schematic) in examples::all() {
        assert!(!run(&schematic).plots.is_empty(), "{name}");
    }
}

#[test]
fn the_walkthrough_filter_cuts_off_where_the_manual_says() {
    let results = run(&examples::rc_lowpass(Stage::Complete));
    let plot = results
        .plots
        .iter()
        .find(|p| p.analysis == AnalysisKind::Ac)
        .expect("an AC analysis");
    let VectorData::Complex(out) = &plot.vector("v(out)").expect("v(out)").data else {
        panic!("v(out) is not complex");
    };
    let frequency = plot.scale.data.real_parts();
    let level = std::f64::consts::FRAC_1_SQRT_2;
    let gain: Vec<f64> = out.iter().map(|z| z.abs()).collect();
    let after = gain.iter().position(|&g| g < level).expect("it falls off");
    let part = (gain[after - 1] - level) / (gain[after - 1] - gain[after]);
    let low = frequency[after - 1].ln();
    let cutoff = (low + part * (frequency[after].ln() - low)).exp();
    // Analytical: 1 / (2π · 1 kΩ · 159 nF). Tolerance 1 %.
    let expected = 1.0 / (std::f64::consts::TAU * 1e3 * 159e-9);
    assert!((cutoff - expected).abs() / expected < 0.01, "{cutoff} Hz");
}

// ---------------------------------------------------------------- schematic scenes

#[test]
fn walkthrough_schematic_scenes() {
    let mut f = app();
    show(&mut f, examples::rc_lowpass(Stage::Placed));
    capture(
        &mut f,
        "walkthrough-place",
        &["R1", "C1", "V1"],
        Region::Window,
    );

    let mut f = app();
    show(&mut f, examples::rc_lowpass(Stage::Wired));
    capture(&mut f, "walkthrough-wired", &["in", "out"], Region::Window);

    let mut f = app();
    show(&mut f, examples::rc_lowpass(Stage::Complete));
    let schematic = &f.app().doc.schematic;
    let capacitor = schematic
        .components
        .iter()
        .find(|c| c.kind() == ComponentKind::Capacitor)
        .expect("C1")
        .id;
    let popup = ParamDialog::open(schematic, capacitor);
    f.app_mut().param_dialog = popup;
    settle(&mut f);
    capture(
        &mut f,
        "walkthrough-values",
        &["C1", "159n"],
        Region::Window,
    );
}

/// A series loop with an ammeter, whose name finds room beside the wire that enters it, and a
/// node label on a corner (feature 037).
fn labeled_loop() -> Schematic {
    let p = GridPoint::new;
    let upright = Orientation::default().rotated();
    let mut s = Schematic::new("labels");
    place_component(&mut s, ComponentKind::Ammeter, p(0, 6), upright);
    place_component(
        &mut s,
        ComponentKind::Resistor,
        p(5, 0),
        Orientation::default(),
    );
    place_component(&mut s, ComponentKind::Resistor, p(10, 6), upright);
    place_component(
        &mut s,
        ComponentKind::Ground,
        p(0, 12),
        Orientation::default(),
    );
    for wire in [
        vec![p(0, 4), p(0, 0), p(3, 0)],
        vec![p(7, 0), p(10, 0), p(10, 4)],
        vec![p(10, 8), p(10, 12), p(0, 12), p(0, 8)],
    ] {
        add_wire(&mut s, &wire).expect("wire");
    }
    add_label(&mut s, p(10, 0), NodeName::new("out").expect("name"));
    s
}

#[test]
fn label_scene() {
    let mut f = app();
    show(&mut f, labeled_loop());
    f.app_mut().canvas.view.zoom = 24.0;
    f.app_mut().canvas.view.offset = vec2(240.0, 180.0);
    settle(&mut f);
    let canvas = f.app().canvas.canvas_rect.expect("drawn");
    let view = f.app().canvas.view;
    let region = Rect::from_min_max(
        view.to_screen(canvas, vec2(-5.0, -5.0)),
        view.to_screen(canvas, vec2(16.0, 15.0)),
    );
    capture(
        &mut f,
        "editing-labels",
        &["AM1", "R2", "out"],
        Region::Part(region),
    );
}

#[test]
fn editing_scenes() {
    let mut f = app();
    show(&mut f, examples::amplifier());
    let from = f.grid_to_screen(GridPoint::new(2, 1));
    let to = f.grid_to_screen(GridPoint::new(21, 13));
    f.drag(from, to, Modifiers::NONE);
    assert!(!f.app().canvas.selection.is_empty());
    capture(&mut f, "editing-selection", &["R1", "R2"], Region::Window);

    let mut f = app();
    show(&mut f, examples::rc_lowpass(Stage::Placed));
    f.key(Key::W, Modifiers::NONE);
    let start = f.grid_to_screen(GridPoint::new(4, 6));
    f.click_at(start);
    let pointer = f.grid_to_screen(GridPoint::new(8, 6));
    f.harness.event(egui::Event::PointerMoved(pointer));
    settle(&mut f);
    capture_as_is(&mut f, "editing-wire", &["R1"], Region::Window);
}

#[test]
fn component_scenes() {
    // Tall enough to show the whole panel without scrolling.
    let mut f = app_sized(1000.0, common::settings());
    settle(&mut f);
    let mut panel = Rect::NOTHING;
    for group in PanelGroup::ALL {
        for item in group.items() {
            panel = panel.union(f.harness.get_by_label(item.name()).rect());
        }
    }
    let canvas = f.app().canvas.canvas_rect.expect("canvas");
    let part = Rect::from_min_max(
        pos2(canvas.right(), canvas.top()),
        pos2(WIDTH, panel.bottom() + 12.0),
    );
    capture(
        &mut f,
        "component-panel",
        &[
            "Passives",
            "Sources",
            "Semiconductors",
            "Controlled",
            "File components",
        ],
        Region::Part(part),
    );

    let mut f = app();
    let mut schematic = Schematic::new("transistor");
    let id = place_component(
        &mut schematic,
        ComponentKind::Nmos,
        GridPoint::new(10, 10),
        Orientation::default(),
    );
    show(&mut f, schematic);
    let popup = ParamDialog::open(&f.app().doc.schematic, id);
    f.app_mut().param_dialog = popup;
    settle(&mut f);
    let region = dialog(&f, egui::Id::unique("param_dialog"));
    capture(&mut f, "param-dialog", &["M1"], region);
}

/// Places the components of a group in rows and shows them.
fn symbols(name: &str, kinds: &[ComponentKind], columns: i32, step: i32, required: &[&str]) {
    let mut f = app();
    let mut schematic = Schematic::new(name);
    for (i, &kind) in (0..).zip(kinds) {
        let at = GridPoint::new((i % columns) * step, (i / columns) * 8);
        let orientation = match kind {
            ComponentKind::Resistor | ComponentKind::Capacitor | ComponentKind::Inductor => {
                upright()
            }
            _ => Orientation::default(),
        };
        place_component(&mut schematic, kind, at, orientation);
    }
    show(&mut f, schematic);
    let canvas = f.app().canvas.canvas_rect.expect("canvas");
    capture(&mut f, name, required, Region::Part(canvas));
}

#[test]
fn symbol_scenes() {
    use ComponentKind::*;
    symbols(
        "grounds",
        &[Ground, ChassisGround, DigitalGround],
        3,
        6,
        &[],
    );
    symbols(
        "sources",
        &[
            DcVoltageSource,
            AcVoltageSource,
            PulseVoltageSource,
            PwlVoltageSource,
            BehavioralVoltageSource,
            DcCurrentSource,
            AcCurrentSource,
            PulseCurrentSource,
            PwlCurrentSource,
            BehavioralCurrentSource,
        ],
        3,
        13,
        &["V1", "I1", "B1"],
    );
    symbols(
        "semiconductors",
        &[Diode, ZenerDiode, SchottkyDiode, Led, Npn, Pnp, Nmos, Pmos],
        4,
        9,
        &["D1", "Q1", "M1"],
    );
    symbols(
        "jfets-and-lines",
        &[Njfet, Pjfet, TransmissionLine, TransmissionLine4],
        4,
        9,
        &["J1", "J2", "T1", "T2"],
    );
    symbols(
        "magnetics",
        &[
            Transformer,
            SymmetricTransformer,
            MutualInductors,
            MutualInductors3,
        ],
        4,
        12,
        &["X1", "X2", "K1", "K2"],
    );
    symbols(
        "controlled",
        &[Vcvs, Vccs, Cccs, Ccvs, VoltageSwitch, CurrentSwitch, OpAmp],
        4,
        9,
        &["E1", "G1", "F1", "H1"],
    );
}

#[test]
fn text_block_scene() {
    let mut f = app();
    let mut schematic = examples::rc_lowpass(Stage::Wired);
    let text = ".param rload=1k\n.tran 10u 5m\n.ac dec 50 10 100k";
    add_text_block(
        &mut schematic,
        GridPoint::new(4, 13),
        text,
        TextOrigin::User,
    );
    show(&mut f, schematic);
    let inside = f.grid_to_screen(GridPoint::new(5, 14));
    f.double_click_at(inside);
    settle(&mut f);
    assert!(f.app().canvas.text_edit.is_some(), "the block is edited");
    capture(&mut f, "text-block", &[".param rload=1k"], Region::Window);
}

// ---------------------------------------------------------------- painting scenes

/// A grid point in the drawing units of paintings.
fn units(x: i32, y: i32) -> PaintPoint {
    PaintPoint::from_grid(GridPoint::new(x, y))
}

/// The icon of the application, the picture of the image scenes.
const LOGO: &str = "assets/identity/icons/rigelspice-256.png";

fn logo() -> Picture {
    let bytes = fs::read(repo_path(LOGO)).expect("the icon");
    Picture::new(bytes).expect("a picture")
}

/// The RC filter with every painting around and over it.
fn annotated_filter() -> Schematic {
    let mut s = examples::rc_lowpass(Stage::Complete);
    let area = |a: (i32, i32), b: (i32, i32)| Area::new(units(a.0, a.1), units(b.0, b.1));
    let filled = |red, green, blue| Fill {
        enabled: true,
        ink: Ink {
            color: InkColor::Rgb(red, green, blue),
            alpha: Alpha::new(30).expect("a percentage"),
        },
        ..Fill::default()
    };
    let stroke = Stroke::default();
    let shapes = [
        Shape::Rectangle {
            area: area((1, 2), (22, 12)),
            stroke,
            fill: Fill::default(),
        },
        Shape::Rectangle {
            area: area((7, 4), (13, 8)),
            stroke,
            fill: filled(255, 200, 40),
        },
        Shape::Ellipse {
            area: area((14, 5), (20, 11)),
            stroke,
            fill: Fill::default(),
        },
        Shape::Ellipse {
            area: area((26, 8), (32, 12)),
            stroke,
            fill: filled(60, 160, 255),
        },
        Shape::Arrow {
            a: units(28, 4),
            b: units(18, 5),
            stroke,
            head_length: HeadSize::DEFAULT_LENGTH,
            head_width: HeadSize::DEFAULT_WIDTH,
            head_style: HeadStyle::TwoLines,
        },
        Shape::Line {
            a: units(25, 14),
            b: units(34, 14),
            stroke,
        },
        Shape::Text {
            at: units(25, 15),
            text: r"f_c = 1 / (2\pi RC)".to_owned(),
            ink: Ink::default(),
            size: TextSize::default(),
            angle: Angle::default(),
        },
        Shape::Arc {
            area: area((34, 3), (40, 9)),
            stroke,
            start: ArcStart::new(45 * 16).expect("an angle"),
            span: ArcSpan::new(270 * 16).expect("a span"),
        },
        Shape::Image {
            area: area((28, 18), (36, 26)),
            picture: logo(),
            opacity: Alpha::default(),
            keep_aspect: true,
            orientation: Orientation::default(),
        },
    ];
    for shape in shapes {
        add_painting(&mut s, shape).expect("a valid shape");
    }
    s
}

#[test]
fn painting_scenes() {
    // Tall enough to show the whole panel without scrolling.
    let mut f = app_sized(800.0, common::settings());
    show(&mut f, annotated_filter());
    capture(
        &mut f,
        "paintings",
        &["Paintings", "R1", "C1"],
        Region::Window,
    );
}

#[test]
fn painting_handle_scene() {
    let mut f = app();
    show(&mut f, annotated_filter());
    // A frame, an ellipse and the arrow.
    let ids: Vec<_> = [0, 2, 4]
        .map(|i| f.app().doc.schematic.paintings[i].id)
        .to_vec();
    f.app_mut().canvas.selection.paintings = ids.into_iter().collect();
    let part = Rect::from_two_pos(
        f.grid_to_screen(GridPoint::new(-1, 0)),
        f.grid_to_screen(GridPoint::new(31, 17)),
    );
    let canvas = f.app().canvas.canvas_rect.expect("canvas");
    capture(
        &mut f,
        "painting-handles",
        &["R1", "C1"],
        Region::Part(part.intersect(canvas)),
    );
}

#[test]
fn painting_text_scenes() {
    let mut s = examples::rc_lowpass(Stage::Complete);
    let text = |at: (i32, i32), text: &str, size, angle| Shape::Text {
        at: units(at.0, at.1),
        text: text.to_owned(),
        ink: Ink::default(),
        size: TextSize::new(size).expect("a size"),
        angle: Angle::new(angle).expect("an angle"),
    };
    let shapes = [
        text((7, 0), r"f_c = 1 / (2 \pi R C)", 14, 0),
        text((1, 11), "input", 12, 90),
        Shape::Arc {
            area: Area::new(units(7, 3), units(13, 11)),
            stroke: Stroke::default(),
            start: ArcStart::new(0).expect("an angle"),
            span: ArcSpan::new(180 * 16).expect("a span"),
        },
        Shape::Arrow {
            a: units(13, 7),
            b: units(13, 9),
            stroke: Stroke::default(),
            head_length: HeadSize::new(6).expect("a size"),
            head_width: HeadSize::new(3).expect("a size"),
            head_style: HeadStyle::Filled,
        },
        text((22, 6), "x^2 + y_{out}\n\\omega = 2\\pi f", 14, 0),
    ];
    for shape in shapes {
        add_painting(&mut s, shape).expect("a valid shape");
    }
    let mut f = app();
    show(&mut f, s);
    let part = Rect::from_two_pos(
        f.grid_to_screen(GridPoint::new(-1, -2)),
        f.grid_to_screen(GridPoint::new(33, 17)),
    );
    let canvas = f.app().canvas.canvas_rect.expect("canvas");
    capture(
        &mut f,
        "painting-text-arc",
        &["R1", "C1", "π"],
        Region::Part(part.intersect(canvas)),
    );

    let id = f.app().doc.schematic.paintings[0].id;
    let opened = PaintingDialog::open(&f.app().doc.schematic, id);
    f.app_mut().painting_dialog = opened;
    settle(&mut f);
    let region = dialog(&f, egui::Id::unique("painting_dialog"));
    capture(
        &mut f,
        "painting-text-dialog",
        &["Edit Text Properties", "Rotation Angle"],
        region,
    );
}

#[test]
fn painting_image_dialog_scene() {
    let mut f = app();
    show(&mut f, annotated_filter());
    let id = f
        .app()
        .doc
        .schematic
        .paintings
        .last()
        .expect("the image")
        .id;
    let mut opened = PaintingDialog::open(&f.app().doc.schematic, id).expect("a dialog");
    if let Shape::Image { opacity, .. } = &mut opened.shape {
        *opacity = Alpha::new(70).expect("a percentage");
    }
    f.app_mut().painting_dialog = Some(opened);
    settle(&mut f);
    let region = dialog(&f, egui::Id::unique("painting_dialog"));
    capture(
        &mut f,
        "painting-image-dialog",
        &["Image Properties", "Keep aspect ratio", "Opacity"],
        region,
    );
}

/// Opens the dialog of the painting at `index` and captures it.
fn painting_dialog_scene(name: &str, index: usize, required: &[&str]) {
    let mut f = app();
    show(&mut f, annotated_filter());
    let id = f.app().doc.schematic.paintings[index].id;
    let opened = PaintingDialog::open(&f.app().doc.schematic, id);
    f.app_mut().painting_dialog = opened;
    settle(&mut f);
    let region = dialog(&f, egui::Id::unique("painting_dialog"));
    capture(&mut f, name, required, region);
}

#[test]
fn painting_dialog_scenes() {
    painting_dialog_scene(
        "painting-fill-dialog",
        1,
        &["Edit Rectangle Properties", "enable filling", "Fill Style"],
    );
    painting_dialog_scene(
        "painting-arrow-dialog",
        4,
        &["Edit Arrow Properties", "Head Length", "Arrow head"],
    );
}

#[test]
fn painting_transparency_scene() {
    let mut f = app();
    let mut s = examples::rc_lowpass(Stage::Complete);
    let ink = |red, green, blue, alpha| Ink {
        color: InkColor::Rgb(red, green, blue),
        alpha: Alpha::new(alpha).expect("a percentage"),
    };
    // A colored area over each part of the filter, and a wide arrow across one of them.
    let areas = [
        ((7, 3), (13, 9), ink(255, 200, 40, 30), FillPattern::Solid),
        (
            (13, 5),
            (20, 12),
            ink(60, 160, 255, 45),
            FillPattern::Backward,
        ),
    ];
    for (a, b, color, pattern) in areas {
        let rectangle = Shape::Rectangle {
            area: Area::new(units(a.0, a.1), units(b.0, b.1)),
            stroke: Stroke {
                ink: color,
                width: LineWidth::new(3).expect("a width"),
                style: LineStyle::Dash,
            },
            fill: Fill {
                enabled: true,
                ink: color,
                pattern,
            },
        };
        add_painting(&mut s, rectangle).expect("a valid shape");
    }
    let arrow = Shape::Arrow {
        a: units(24, 2),
        b: units(14, 6),
        stroke: Stroke {
            ink: ink(255, 90, 60, 50),
            width: LineWidth::new(5).expect("a width"),
            ..Stroke::default()
        },
        head_length: HeadSize::new(20).expect("a size"),
        head_width: HeadSize::new(9).expect("a size"),
        head_style: HeadStyle::Filled,
    };
    add_painting(&mut s, arrow).expect("a valid shape");
    show(&mut f, s);
    let part = Rect::from_two_pos(
        f.grid_to_screen(GridPoint::new(0, 0)),
        f.grid_to_screen(GridPoint::new(27, 17)),
    );
    let canvas = f.app().canvas.canvas_rect.expect("canvas");
    capture(
        &mut f,
        "painting-transparency",
        &["R1", "C1"],
        Region::Part(part.intersect(canvas)),
    );
}

// ---------------------------------------------------------------- application scenes

#[test]
fn main_window_scene() {
    let mut f = app();
    show(&mut f, examples::rc_lowpass(Stage::Complete));
    simulate(&mut f);
    analysis(&mut f, AnalysisKind::Transient);
    display(&mut f, &["v(in)", "v(out)"]);
    f.app_mut().canvas.fit_request = true;
    settle(&mut f);
    capture(
        &mut f,
        "main-window",
        &["File", "Help", "Simulation succeeded"],
        Region::Window,
    );
}

#[test]
fn menu_scenes() {
    let mut f = app();
    show(&mut f, examples::rc_lowpass(Stage::Complete));
    click(&mut f, "File");
    capture_as_is(
        &mut f,
        "file-menu",
        &["New", "Open…", "Save As…", "Ctrl+Q"],
        Region::Part(Rect::from_min_size(pos2(0.0, 0.0), vec2(420.0, 280.0))),
    );

    let mut f = app();
    show(&mut f, examples::rc_lowpass(Stage::Complete));
    click(&mut f, "Help");
    capture_as_is(
        &mut f,
        "help-menu",
        &["User Manual", "F1", "About RigelSpice", "RigelSpice "],
        Region::Part(Rect::from_min_size(pos2(0.0, 0.0), vec2(520.0, 180.0))),
    );

    let mut f = app();
    *f.browser.failure.lock().expect("lock") = Some("no web browser was found".to_owned());
    f.key(Key::F1, Modifiers::NONE);
    settle(&mut f);
    let region = app_dialog(&f);
    capture(
        &mut f,
        "manual-address",
        &["Cannot open the user manual", "Copy address"],
        region,
    );

    let mut f = app();
    f.app_mut()
        .execute(&egui::Context::default(), Command::About);
    settle(&mut f);
    let region = app_dialog(&f);
    capture(
        &mut f,
        "about-dialog",
        &[
            "About RigelSpice",
            "Julio C. B. Gardona",
            "Components",
            "Close",
        ],
        region,
    );

    let mut f = app();
    f.app_mut()
        .execute(&egui::Context::default(), Command::Settings);
    settle(&mut f);
    let region = app_dialog(&f);
    capture(
        &mut f,
        "settings-dialog",
        &["ngspice path", "Will use", "Compatibility mode", "Not set"],
        region,
    );

    // Taller than usual, so that the whole list opens below the dialog's controls.
    let mut f = app_sized(1200.0, common::settings());
    open_settings(&mut f);
    open_compat_list(&mut f);
    let id = f.app().dialog.as_ref().expect("a dialog").area_id();
    let mut shown = dialog_rect(&f, id);
    let list = compat_list(&f).expect("a list").rect();
    for mode in CompatMode::ALL {
        let entry = f
            .harness
            .query_all_by_label(mode.label())
            .last()
            .expect("an entry")
            .rect();
        assert!(
            entry.top() >= list.bottom(),
            "{mode:?} is not below the list"
        );
        shown = shown.union(entry);
    }
    let region = Region::Part(shown.expand(16.0));
    let labels = CompatMode::ALL.map(CompatMode::label);
    capture(&mut f, "compatibility-list", &labels, region);
}

#[test]
fn theme_scenes() {
    let mut f = app();
    show(&mut f, examples::rc_lowpass(Stage::Complete));
    click(&mut f, "Theme");
    capture_as_is(
        &mut f,
        "theme-menu",
        &["System", "Dark", "Light"],
        Region::Part(Rect::from_min_size(pos2(0.0, 0.0), vec2(420.0, 180.0))),
    );

    let mut f = plot_app();
    show(&mut f, examples::rc_lowpass(Stage::Complete));
    let ctx = f.harness.ctx.clone();
    f.app_mut()
        .execute(&ctx, Command::Theme(ThemeChoice::Light));
    simulate(&mut f);
    analysis(&mut f, AnalysisKind::Transient);
    display(&mut f, &["v(in)", "v(out)"]);
    f.app_mut().canvas.fit_request = true;
    settle(&mut f);
    capture(
        &mut f,
        "light-theme",
        &["Theme", "Simulation succeeded"],
        Region::Window,
    );
}

#[test]
fn file_scene() {
    let mut f = app();
    let netlist = repo_path("crates/rigelspice-core/tests/data/import/rc_with_diode.cir");
    f.app_mut().open_path(&netlist);
    settle(&mut f);
    capture(
        &mut f,
        "import-report",
        &["Netlist imported"],
        Region::Window,
    );
}

#[test]
fn simulation_scenes() {
    let mut f = app();
    let mut schematic = Schematic::new("unfinished");
    place_component(
        &mut schematic,
        ComponentKind::Resistor,
        GridPoint::new(10, 10),
        Orientation::default(),
    );
    show(&mut f, schematic);
    f.key(Key::F5, Modifiers::NONE);
    settle(&mut f);
    let region = app_dialog(&f);
    capture(
        &mut f,
        "run-warnings",
        &["Check before simulation", "Run anyway"],
        region,
    );

    let mut f = app();
    show(&mut f, examples::rc_lowpass(Stage::Complete));
    f.key(Key::L, Modifiers::COMMAND);
    settle(&mut f);
    let region = app_dialog(&f);
    capture(&mut f, "netlist-view", &["R1 in out 1k"], region);

    let mut f = app_sized(
        HEIGHT,
        Settings {
            bottom_height: 340.0,
            ..Settings::default()
        },
    );
    show(&mut f, examples::rc_lowpass(Stage::Complete));
    simulate(&mut f);
    // The run opened the plot pane; the picture is about the panel under the schematic.
    f.app_mut().settings.plot_visible = false;
    f.app_mut().settings.bottom_open = true;
    f.app_mut().canvas.fit_request = true;
    settle(&mut f);
    // The start of the log: its end names temporary files, which differ in every run.
    let stop = f.harness.get_by_label("Stop").rect();
    let over = stop.center() + vec2(0.0, 100.0);
    f.harness.event(egui::Event::PointerMoved(over));
    f.harness.event(egui::Event::MouseWheel {
        unit: egui::MouseWheelUnit::Point,
        delta: vec2(0.0, 100_000.0),
        modifiers: Modifiers::NONE,
        phase: egui::TouchPhase::Move,
        source: egui::MouseWheelSource::Wheel,
    });
    f.frames(30);
    capture(
        &mut f,
        "output-log",
        &["Simulate", "Stop", "Simulation succeeded", "Compiler"],
        Region::Window,
    );

    let mut f = app_sized(
        HEIGHT,
        Settings {
            ngspice_path: Some(PathBuf::from("/opt/ngspice/bin/ngspice")),
            ..common::settings()
        },
    );
    show(&mut f, examples::rc_lowpass(Stage::Complete));
    f.key(Key::F5, Modifiers::NONE);
    settle(&mut f);
    let region = app_dialog(&f);
    capture(
        &mut f,
        "simulator-missing",
        &["Cannot run ngspice", "/opt/ngspice/bin/ngspice"],
        region,
    );
}

// ---------------------------------------------------------------- plot scenes

/// The application with the results of an example and these signals on show.
fn plotted(schematic: Schematic, kind: AnalysisKind, signals: &[&str]) -> Fixture {
    let mut f = plot_app();
    show(&mut f, schematic);
    simulate(&mut f);
    analysis(&mut f, kind);
    display(&mut f, signals);
    f.app_mut().canvas.fit_request = true;
    settle(&mut f);
    f
}

fn filter(kind: AnalysisKind) -> Fixture {
    plotted(
        examples::rc_lowpass(Stage::Complete),
        kind,
        &["v(in)", "v(out)"],
    )
}

/// The plot pane alone: below the menu bar and above the schematic.
fn pane(f: &Fixture) -> Region {
    let menu = f.harness.get_by_label("File").rect();
    let canvas = f.app().canvas.canvas_rect.expect("canvas");
    Region::Part(Rect::from_min_max(
        pos2(0.0, menu.bottom() + 5.0),
        pos2(canvas.right(), canvas.top()),
    ))
}

#[test]
fn walkthrough_plot_scenes() {
    let mut f = filter(AnalysisKind::Transient);
    capture(
        &mut f,
        "walkthrough-plot",
        &["Signals 2/", "v(out)"],
        Region::Window,
    );

    let mut f = plotted(
        examples::rc_lowpass(Stage::Complete),
        AnalysisKind::Ac,
        &["v(out)"],
    );
    measure(&mut f, "v(out)");
    choose(&mut f, "Upper cutoff");
    capture(
        &mut f,
        "walkthrough-measure",
        &["Measurements", "Upper cutoff", "1.00"],
        Region::Window,
    );
}

#[test]
fn plot_pane_scenes() {
    let amplifier = || {
        plotted(
            examples::amplifier(),
            AnalysisKind::Transient,
            &["v(in)", "v(out)", "v(load)"],
        )
    };
    let mut f = amplifier();
    let region = pane(&f);
    capture(&mut f, "plot-pane", &["Signals 3/", "Reset view"], region);

    let mut f = amplifier();
    open_signals(&mut f);
    capture(
        &mut f,
        "signal-list",
        &["Show listed", "Hide all"],
        Region::Window,
    );

    let mut f = plotted(
        examples::rectifier(),
        AnalysisKind::Transient,
        &["v(in)", "v(out)", "i(v1)"],
    );
    f.app_mut().plot.set_layout(Layout::Stacked);
    settle(&mut f);
    let region = pane(&f);
    capture(&mut f, "stacked-plots", &["Signals 3/"], region);

    // A signal sent to a plot of its own, with a right axis (spec 026).
    let mut f = plotted(
        examples::amplifier(),
        AnalysisKind::Transient,
        &["v(in)", "v(out)", "v(load)"],
    );
    let slot = f.app().plot.free_slot().expect("room for a plot");
    assert!(f.app_mut().plot.send_to_plot("v(out)", slot));
    assert!(f.app_mut().plot.send_to_plot("v(load)", slot));
    settle(&mut f);
    assert!(
        f.app_mut()
            .plot
            .set_side("v(load)", rigelspice::ui::plot_pane::Side::Right)
    );
    settle(&mut f);
    let region = pane(&f);
    capture(&mut f, "stacked-axes", &["Signals 3/"], region);

    let mut f = filter(AnalysisKind::Ac);
    f.app_mut().plot.set_ac_mode(AcMode::DbPhase);
    settle(&mut f);
    click(&mut f, "Reset view");
    let region = pane(&f);
    capture(
        &mut f,
        "ac-plot",
        &["dB + Phase", "v(out) dB", "v(out) phase"],
        region,
    );

    let mut f = filter(AnalysisKind::Ac);
    f.app_mut().plot.set_ac_mode(AcMode::LinearPhase);
    settle(&mut f);
    ac_view_list(&f).expect("the AC view list").click();
    settle(&mut f);
    let region = pane(&f);
    capture(
        &mut f,
        "ac-view-list",
        &[
            "dB",
            "Linear",
            "Phase",
            "dB + Phase",
            "Linear + Phase",
            "v(out) mag",
        ],
        region,
    );
}

#[test]
fn measurement_scenes() {
    let mut f = filter(AnalysisKind::Transient);
    f.app_mut().plot.place_x(0, 3.25e-3);
    f.app_mut().plot.place_x(1, 3.75e-3);
    f.app_mut().plot.place_y(0, 0.5);
    f.app_mut().plot.place_y(1, 0.2);
    settle(&mut f);
    let region = pane(&f);
    capture(
        &mut f,
        "cursors",
        &["Cursors", "X1", "X2", "Y1 ", "Y2 ", "ΔY "],
        region,
    );

    // X2 after the view: its tab in the top right corner brings it back (spec 027, US3).
    f.app_mut().plot.y_cursors = [None, None];
    f.app_mut().plot.zoom_x(2.5e-3, 3.5e-3);
    settle(&mut f);
    assert!(f.harness.query_by_label("Bring X2 into view").is_some());
    capture(&mut f, "cursor-off-view", &["X1", "X2\u{203a}"], region);

    // A taller pane, so that every line of the measurements is in sight.
    let mut f = app_sized(
        HEIGHT,
        Settings {
            plot_size: 560.0,
            ..common::settings()
        },
    );
    show(&mut f, examples::rectifier());
    simulate(&mut f);
    display(&mut f, &["v(in)", "v(out)"]);
    measure(&mut f, "v(in)");
    let region = pane(&f);
    capture(
        &mut f,
        "measure-panel",
        &["Measurements", "Peak-to-peak", "Frequency", "50 Hz"],
        region,
    );
}

#[test]
fn math_spectrum_and_export_scenes() {
    let mut f = filter(AnalysisKind::Transient);
    f.app_mut().plot.math_dialog = Some(MathDialog {
        name: "across_r1".to_owned(),
        expression: "v(in) - v(out)".to_owned(),
        ..MathDialog::default()
    });
    settle(&mut f);
    let region = dialog(&f, egui::Id::unique("math_dialog"));
    capture(&mut f, "math-dialog", &["Math signals", "Add"], region);

    let mut f = plotted(examples::rectifier(), AnalysisKind::Transient, &["v(out)"]);
    click(&mut f, "Spectrum");
    let region = pane(&f);
    capture(&mut f, "spectrum", &["Window", "Log frequency"], region);

    let mut f = filter(AnalysisKind::Transient);
    click(&mut f, "Export");
    let region = pane(&f);
    capture_as_is(
        &mut f,
        "export-controls",
        &["Data (whole result)…", "Image…"],
        region,
    );
}

#[test]
fn example_circuit_scene() {
    let mut f = app_sized(
        HEIGHT,
        Settings {
            plot_size: 230.0,
            ..common::settings()
        },
    );
    f.app_mut().open_path(&repo_path(
        "examples/general-electronics/schmitt-trigger.cir",
    ));
    settle(&mut f);
    assert!(f.app().dialog.is_none(), "{:?}", f.app().dialog);
    simulate(&mut f);
    display(&mut f, &["v(input)", "v(output)"]);
    // The circuit with its title, large enough to read; the script lies below.
    let canvas = f.app().canvas.canvas_rect.expect("the canvas was drawn");
    let s = &f.app().doc.schematic;
    let grid = |p: GridPoint| vec2(p.x as f32, p.y as f32);
    let (mut min, mut max) = (vec2(f32::MAX, f32::MAX), vec2(f32::MIN, f32::MIN));
    for c in &s.components {
        min = min.min(grid(c.position) - vec2(3.0, 3.0));
        max = max.max(grid(c.position) + vec2(7.0, 2.0));
    }
    for painting in &s.paintings {
        if let Shape::Text { at, text, .. } = &painting.shape
            && text == "Schmitt trigger"
        {
            min = min.min(vec2(at.x as f32, at.y as f32) / 10.0);
        }
    }
    f.app_mut().canvas.view.fit(canvas, min, max);
    // Long enough for the zoom to rest, so that the text has its exact size.
    f.frames(30);
    capture(
        &mut f,
        "example-circuit",
        &["Schmitt trigger", "Simulation succeeded", "v(output)"],
        Region::Window,
    );
}

// ---------------------------------------------------------------- model library

/// A non-inverting follower around the library part LM324, with its supplies.
fn library_follower() -> Schematic {
    let library = ModelLibrary::bundled().expect("the built-in library loads");
    let lm324 = &library.entry("SpiceOpamp", "LM324").expect("LM324").part;
    let mut s = Schematic::new("follower");
    let at = GridPoint::new;
    let amplifier = place_component(
        &mut s,
        ComponentKind::OpAmp,
        at(20, 12),
        Orientation::default(),
    );
    s.component_mut(amplifier)
        .expect("placed")
        .params
        .set_library_part(lm324.clone())
        .expect("an op-amp part");
    for wire in [
        vec![at(18, 11), at(16, 11), at(16, 7), at(24, 7), at(24, 12)],
        vec![at(22, 12), at(26, 12)],
        vec![at(18, 13), at(13, 13)],
        vec![at(20, 10), at(20, 9)],
        vec![at(20, 14), at(20, 16)],
    ] {
        add_wire(&mut s, &wire).expect("a wire");
    }
    for (x, label, volts) in [(33, "vcc", "15"), (41, "vee", "-15"), (8, "in", "1")] {
        let source = place_component(
            &mut s,
            ComponentKind::DcVoltageSource,
            at(x, 14),
            Orientation::default(),
        );
        set_param(&mut s, source, "dc", Value::new(volts));
        add_label(&mut s, at(x, 12), NodeName::new(label).expect("a name"));
        place_component(
            &mut s,
            ComponentKind::Ground,
            at(x, 16),
            Orientation::default(),
        );
    }
    for (point, name) in [
        (at(20, 9), "vcc"),
        (at(20, 16), "vee"),
        (at(13, 13), "in"),
        (at(26, 12), "out"),
    ] {
        add_label(&mut s, point, NodeName::new(name).expect("a name"));
    }
    s
}

#[test]
fn model_library_scenes() {
    let mut f = app();
    wait_for_library(&mut f);
    let mut schematic = Schematic::new("rectifier");
    let diode = place_component(
        &mut schematic,
        ComponentKind::Diode,
        GridPoint::new(10, 10),
        Orientation::default(),
    );
    show(&mut f, schematic);
    f.app_mut().param_dialog = ParamDialog::open(&f.app().doc.schematic, diode);
    settle(&mut f);
    click(&mut f, "External");
    let field = |f: &Fixture| {
        f.harness
            .get_by_role_and_label(Role::TextInput, "Search parts")
            .focus();
    };
    field(&f);
    settle(&mut f);
    f.harness
        .get_by_role_and_label(Role::TextInput, "Search parts")
        .type_text("1N41");
    settle(&mut f);
    click(&mut f, "1N4148");
    let region = dialog(&f, egui::Id::unique("param_dialog"));
    capture(
        &mut f,
        "model-list",
        &["1N41", "1N4148 · Diodes", "Show model", "Clear"],
        region,
    );
    click(&mut f, "Show model");
    let region = dialog(&f, egui::Id::unique("model_window"));
    capture(
        &mut f,
        "model-window",
        &["Diodes / 1N4148", "SPICE", "Corrected"],
        region,
    );

    let mut f = app();
    show(&mut f, library_follower());
    let canvas = f.app().canvas.canvas_rect.expect("canvas");
    capture(
        &mut f,
        "library-op-amp",
        &["X1", "LM324", "vcc", "vee"],
        Region::Part(canvas),
    );
}

// ---------------------------------------------------------------- meter scenes (spec 018)

/// A source feeding two resistors through an ammeter, with a voltmeter across the lower one.
fn metered_divider(analysis: &str, source: ComponentKind) -> Schematic {
    let mut s = Schematic::new("meters");
    let place = |s: &mut Schematic, kind, x, y, o| {
        place_component(s, kind, GridPoint::new(x, y), o);
    };
    let wire = |s: &mut Schematic, points: &[(i32, i32)]| {
        let points: Vec<GridPoint> = points.iter().map(|&(x, y)| GridPoint::new(x, y)).collect();
        add_wire(s, &points).expect("wire");
    };
    let across = Orientation::default();
    place(&mut s, source, 0, 10, across);
    place(&mut s, ComponentKind::Ammeter, 8, 2, across);
    place(&mut s, ComponentKind::Resistor, 16, 8, examples::upright());
    place(&mut s, ComponentKind::Resistor, 16, 14, examples::upright());
    place(&mut s, ComponentKind::Voltmeter, 25, 13, across);
    place(&mut s, ComponentKind::Ground, 16, 18, across);
    wire(&mut s, &[(0, 8), (0, 2), (6, 2)]);
    wire(&mut s, &[(10, 2), (16, 2), (16, 6)]);
    wire(&mut s, &[(16, 10), (16, 12)]);
    wire(&mut s, &[(16, 11), (23, 11), (23, 13)]);
    wire(&mut s, &[(0, 12), (0, 17), (16, 17)]);
    wire(&mut s, &[(16, 16), (16, 18)]);
    wire(&mut s, &[(27, 13), (27, 17), (16, 17)]);
    add_text_block(&mut s, GridPoint::new(2, 21), analysis, TextOrigin::User);
    s
}

#[test]
fn meter_scenes() {
    let scene = |analysis: &str, source| {
        let mut f = app_sized(
            HEIGHT,
            Settings {
                plot_size: 260.0,
                ..common::settings()
            },
        );
        show(&mut f, metered_divider(analysis, source));
        simulate(&mut f);
        f.app_mut().canvas.fit_request = true;
        settle(&mut f);
        f
    };
    let mut f = scene(".op", ComponentKind::DcVoltageSource);
    capture(&mut f, "meter-values", &["AM1", "VM1"], Region::Window);

    let mut f = scene(".tran 10u 3m", ComponentKind::AcVoltageSource);
    let meter = first_of(&f, ComponentKind::Voltmeter);
    let pos = f.grid_to_screen(meter);
    f.click_at(pos);
    assert!(f.app().active_meter().is_some());
    capture(&mut f, "meter-selected", &["v(vm1)"], Region::Window);
}

// ---------------------------------------------------------------- probe scenes (spec 028)

/// A source feeding two resistors, with the net between the resistors labeled `out` and the
/// net after the source labeled `in`, and no meters.
fn labeled_divider(analysis: &str, source: ComponentKind) -> Schematic {
    let mut s = Schematic::new("probes");
    let place = |s: &mut Schematic, kind, x, y, o| {
        place_component(s, kind, GridPoint::new(x, y), o);
    };
    let wire = |s: &mut Schematic, points: &[(i32, i32)]| {
        let points: Vec<GridPoint> = points.iter().map(|&(x, y)| GridPoint::new(x, y)).collect();
        add_wire(s, &points).expect("wire");
    };
    let across = Orientation::default();
    place(&mut s, source, 0, 10, across);
    place(&mut s, ComponentKind::Resistor, 16, 8, examples::upright());
    place(&mut s, ComponentKind::Resistor, 16, 14, examples::upright());
    place(&mut s, ComponentKind::Ground, 16, 18, across);
    wire(&mut s, &[(0, 8), (0, 2), (16, 2), (16, 6)]);
    wire(&mut s, &[(16, 10), (16, 12)]);
    wire(&mut s, &[(0, 12), (0, 17), (16, 17)]);
    wire(&mut s, &[(16, 16), (16, 18)]);
    add_label(
        &mut s,
        GridPoint::new(8, 2),
        NodeName::new("in").expect("a name"),
    );
    add_label(
        &mut s,
        GridPoint::new(16, 11),
        NodeName::new("out").expect("a name"),
    );
    add_text_block(&mut s, GridPoint::new(2, 21), analysis, TextOrigin::User);
    s
}

#[test]
fn probe_scenes() {
    let scene = |analysis: &str, source| {
        let mut f = app_sized(
            HEIGHT,
            Settings {
                plot_size: 260.0,
                ..common::settings()
            },
        );
        show(&mut f, labeled_divider(analysis, source));
        simulate(&mut f);
        f.app_mut().canvas.fit_request = true;
        settle(&mut f);
        f
    };
    let mut f = scene(".tran 10u 3m", ComponentKind::AcVoltageSource);
    f.app_mut().plot.selected.clear();
    f.frames(2);
    let pos = f.grid_to_screen(GridPoint::new(12, 2));
    f.click_at(pos);
    assert!(f.app().plot.selected.contains("v(in)"));
    capture(&mut f, "probe-net", &["v(in)"], Region::Window);
    // A click on the node label does the same, and the label takes the glow color (spec 035).
    f.key(eframe::egui::Key::Escape, eframe::egui::Modifiers::NONE);
    let pos = f.grid_to_screen(GridPoint::new(9, 1));
    f.click_at(pos);
    assert!(f.app().plot.selected.contains("v(in)"));
    capture(&mut f, "probe-label", &["v(in)"], Region::Window);
}

// ---------------------------------------------------------------- operating point (spec 029)

#[test]
fn operating_point_scenes() {
    let mut f = app_sized(
        820.0,
        Settings {
            bottom_height: 300.0,
            ..common::settings()
        },
    );
    show(
        &mut f,
        labeled_divider(".op", ComponentKind::DcVoltageSource),
    );
    simulate(&mut f);
    // The run retracted the panel; the picture is about the operating point beside the results list.
    f.app_mut().settings.bottom_open = true;
    f.app_mut().bottom.tab = rigelspice::ui::bottom_panel::BottomTab::Results;
    f.app_mut().canvas.fit_request = true;
    settle(&mut f);
    f.harness.get_by_label_contains("v(out)").click();
    settle(&mut f);
    capture(
        &mut f,
        "operating-point-tab",
        &["Node voltages", "Branch currents", "v(out) ="],
        Region::Window,
    );
}

// ---------------------------------------------------------------- results list (spec 030)

#[test]
fn results_list_scene() {
    let mut f = app_sized(
        820.0,
        Settings {
            bottom_height: 300.0,
            ..common::settings()
        },
    );
    show(
        &mut f,
        labeled_divider(".tran 10u 1m\n.op", ComponentKind::DcVoltageSource),
    );
    simulate(&mut f);
    // The run retracted the panel; the picture is about the list in its Results tab.
    f.app_mut().settings.bottom_open = true;
    f.app_mut().bottom.tab = rigelspice::ui::bottom_panel::BottomTab::Results;
    f.app_mut().canvas.fit_request = true;
    settle(&mut f);
    capture(
        &mut f,
        "results-tab",
        &["Results", "Transient Analysis"],
        Region::Window,
    );
}

/// The position of the first component of this kind.
fn first_of(f: &Fixture, kind: ComponentKind) -> GridPoint {
    f.app()
        .doc
        .schematic
        .components
        .iter()
        .find(|c| c.kind() == kind)
        .expect("the component")
        .position
}

/// Feature 023: the popup of a library device, the gallery and the symbols on the canvas.
#[test]
fn file_component_scenes() {
    let model = repo_path("docs/manual/examples/regulator-models.lib");
    let mut f = app_sized(900.0, common::settings());
    let mut schematic = Schematic::new("file components");
    let at = GridPoint::new(10, 10);
    let id = place_component(
        &mut schematic,
        ComponentKind::SpiceLibrary,
        at,
        Orientation::default(),
    );
    show(&mut f, schematic);
    let ctx = f.harness.ctx.clone();
    let folder = model.parent().expect("a folder");
    let open = |f: &mut Fixture| {
        let popup = FileComponentDialog::open(&f.app().doc.schematic, id, Some(folder), &ctx);
        f.app_mut().file_component_dialog = popup;
        settle(f);
    };
    open(&mut f);
    f.dialogs
        .model
        .lock()
        .expect("lock")
        .push_back(model.clone());
    let wait = |f: &mut Fixture| {
        let start = Instant::now();
        while f
            .app()
            .file_component_dialog
            .as_ref()
            .is_some_and(|d| d.is_reading())
        {
            assert!(start.elapsed() < Duration::from_secs(30), "file not read");
            std::thread::sleep(Duration::from_millis(5));
            f.frames(1);
        }
        settle(f);
    };
    // The popup keeps the path relative to the circuit's folder, here that of the examples.
    click(&mut f, "Browse…");
    wait(&mut f);
    click(&mut f, "demo_regulator");
    let popup = egui::Id::unique("file_component_dialog");
    let region = dialog(&f, popup);
    capture(
        &mut f,
        "library-device",
        &["regulator-models.lib", "demo_regulator", "in, gnd, out"],
        region,
    );

    click(&mut f, "Gallery…");
    let region = dialog(&f, egui::Id::unique("symbol_gallery"));
    capture(&mut f, "symbol-gallery", &["Symbol gallery"], region);
    click(&mut f, "Close");
    click(&mut f, "OK");

    let mut schematic = f.app().doc.schematic.clone();
    for (x, kind) in [
        (24, ComponentKind::SpiceGeneric),
        (38, ComponentKind::XspiceGeneric),
    ] {
        place_component(
            &mut schematic,
            kind,
            GridPoint::new(x, 10),
            Orientation::default(),
        );
    }
    show(&mut f, schematic);
    let canvas = f.app().canvas.canvas_rect.expect("canvas");
    capture(
        &mut f,
        "file-symbols",
        &["demo_regulator", "generic_model"],
        Region::Part(canvas),
    );
}

/// Feature 036: a library device with the LM555 of the bundled model library.
#[test]
fn kicad_model_scene() {
    let model = repo_path("models/Timers/timers.lib");
    let mut f = app_sized(900.0, common::settings());
    let mut schematic = Schematic::new("kicad models");
    let id = place_component(
        &mut schematic,
        ComponentKind::SpiceLibrary,
        GridPoint::new(10, 10),
        Orientation::default(),
    );
    show(&mut f, schematic);
    let ctx = f.harness.ctx.clone();
    // The circuit's folder is the repository, so the path reads `models/Timers/timers.lib`.
    let root = repo_path("models");
    let root = root.parent().expect("the repository");
    f.app_mut().file_component_dialog =
        FileComponentDialog::open(&f.app().doc.schematic, id, Some(root), &ctx);
    settle(&mut f);
    f.dialogs.model.lock().expect("lock").push_back(model);
    click(&mut f, "Browse…");
    let start = Instant::now();
    while f
        .app()
        .file_component_dialog
        .as_ref()
        .is_some_and(|d| d.is_reading())
    {
        assert!(start.elapsed() < Duration::from_secs(30), "file not read");
        std::thread::sleep(Duration::from_millis(5));
        f.frames(1);
    }
    settle(&mut f);
    f.harness
        .get_by_role_and_label(Role::TextInput, "Search parts")
        .focus();
    settle(&mut f);
    f.harness
        .get_by_role_and_label(Role::TextInput, "Search parts")
        .type_text("LM555");
    settle(&mut f);
    click(&mut f, "LM555");
    let region = dialog(&f, egui::Id::unique("file_component_dialog"));
    capture(
        &mut f,
        "kicad-device-lm555",
        &[
            "models/Timers/timers.lib",
            "LM555",
            "1, 2, 3, 4, 5, 6, 7, 8",
        ],
        region,
    );
}

/// A regulator drawn with named pins, saved where the dialogs can find it.
fn regulator_symbol(dir: &TempDir) -> PathBuf {
    use rigelspice_core::symbol::{Align, Item, Pin, Point, Symbol, format};
    let mut symbol = Symbol::new("regulator");
    let p = Point::new;
    symbol.items = vec![
        Item::Rect {
            a: p(-400, -200),
            b: p(400, 200),
            filled: false,
        },
        Item::Line {
            a: p(-500, 0),
            b: p(-400, 0),
        },
        Item::Line {
            a: p(400, 0),
            b: p(500, 0),
        },
        Item::Line {
            a: p(0, 200),
            b: p(0, 300),
        },
        Item::Ellipse {
            a: p(-370, -170),
            b: p(-310, -110),
            filled: true,
        },
        Item::Text {
            at: p(0, -100),
            text: "REG".into(),
            size: 150,
            align: Align::Center,
        },
    ];
    for (name, at, side) in [
        ("in", p(-500, 0), Align::Left),
        ("gnd", p(0, 300), Align::Bottom),
        ("out", p(500, 0), Align::Right),
    ] {
        // The names stand inside the box, past the lead.
        let label = match side {
            Align::Left => p(120, 0),
            Align::Right => p(-120, 0),
            _ => p(0, -120),
        };
        symbol.pins.push(Pin {
            name: name.into(),
            at,
            label,
            align: side,
            show: true,
        });
    }
    let path = dir.path().join("regulator.rsym");
    format::save(&symbol, &path).expect("saved");
    path
}

/// Feature 034: the Symbol Editor and its pin dialog.
#[test]
fn symbol_editor_scenes() {
    let dir = TempDir::new("symbol");
    let mut f = app();
    f.key(Key::Num2, Modifiers::COMMAND);
    f.dialogs
        .symbol
        .lock()
        .expect("lock")
        .push_back(regulator_symbol(&dir));
    f.key(Key::O, Modifiers::COMMAND);
    settle(&mut f);
    capture(
        &mut f,
        "symbol-editor",
        &["Symbol Editor", "Symbol tools", "REG", "gnd"],
        Region::Window,
    );

    let symbols = &f.app().symbols;
    let rect = symbols.state.canvas_rect.expect("canvas");
    let out = symbols.state.view.to_screen(rect, vec2(5.0, 0.0));
    f.double_click_at(out);
    settle(&mut f);
    let region = dialog(&f, egui::Id::unique("symbol_dialog"));
    capture(
        &mut f,
        "symbol-pin-dialog",
        &["Pin", "Number", "Show name", "Name side"],
        region,
    );
}

/// Feature 034: a library device drawn with a symbol from a file.
#[test]
fn symbol_from_file_scene() {
    let dir = TempDir::new("symbol");
    let model = repo_path("docs/manual/examples/regulator-models.lib");
    let mut f = app_sized(900.0, common::settings());
    let mut schematic = Schematic::new("symbol from a file");
    let id = place_component(
        &mut schematic,
        ComponentKind::SpiceLibrary,
        GridPoint::new(10, 10),
        Orientation::default(),
    );
    show(&mut f, schematic);
    let ctx = f.harness.ctx.clone();
    let folder = model.parent().expect("a folder");
    f.app_mut().file_component_dialog =
        FileComponentDialog::open(&f.app().doc.schematic, id, Some(folder), &ctx);
    settle(&mut f);
    f.dialogs
        .model
        .lock()
        .expect("lock")
        .push_back(model.clone());
    click(&mut f, "Browse…");
    let start = Instant::now();
    while f
        .app()
        .file_component_dialog
        .as_ref()
        .is_some_and(|d| d.is_reading())
    {
        assert!(start.elapsed() < Duration::from_secs(30), "file not read");
        std::thread::sleep(Duration::from_millis(5));
        f.frames(1);
    }
    settle(&mut f);
    click(&mut f, "demo_regulator");
    click(&mut f, "Gallery…");
    f.dialogs
        .symbol
        .lock()
        .expect("lock")
        .push_back(regulator_symbol(&dir));
    click(&mut f, "From file…");
    let region = dialog(&f, egui::Id::unique("file_component_dialog"));
    capture(
        &mut f,
        "symbol-from-file",
        &["regulator", "Terminal 1 (in)"],
        region,
    );
    click(&mut f, "OK");
    let canvas = f.app().canvas.canvas_rect.expect("canvas");
    capture(&mut f, "symbol-applied", &["gnd"], Region::Part(canvas));
}
