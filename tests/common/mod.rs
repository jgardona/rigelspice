//! Shared support for the UI integration tests: a scripted simulator, fake file dialogs and a
//! harness around [`RigelApp`].

#![allow(dead_code)] // reason: each test binary uses a different subset of these helpers.

use std::collections::VecDeque;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, AtomicU64, Ordering};
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

use eframe::egui::accesskit::Role;
use eframe::egui::{self, Key, Modifiers, Pos2, Rect, vec2};
use egui_kittest::kittest::Queryable;
use egui_kittest::{Harness, Node};
use rigelspice::app::RigelApp;
use rigelspice::platform::file_dialogs::{ExportKind, FileDialogs};
use rigelspice::platform::web_browser::{BrowserError, WebBrowser};
use rigelspice::settings::Settings;
use rigelspice::ui::menu::Command;
use rigelspice_core::geometry::{GridPoint, Orientation};
use rigelspice_core::schematic::edit::{add_label, add_text_block, place_component};
use rigelspice_core::schematic::{ComponentKind, NodeName, TextOrigin};
use rigelspice_core::sim::rawfile::read_raw;
use rigelspice_core::sim::{
    AnalysisKind, CompatMode, LogLine, LogUpdate, PlotData, Quantity, ResultSet, RunHandle,
    RunOutput, RunRequest, RunStatus, SimError, Simulator, Stream, Vector, VectorData,
};

/// A simulator whose runs follow a script: each `start` takes the next script, and each `poll`
/// returns the next status of that script (the last one repeats). It honors the simulator
/// contract: terminal states are final and `cancel` leads to `Stopped`.
#[derive(Clone, Default)]
pub struct FakeSimulator {
    /// Every request received.
    pub requests: Arc<Mutex<Vec<RunRequest>>>,
    scripts: Arc<Mutex<VecDeque<Vec<RunStatus>>>>,
    /// Set when a run was cancelled.
    pub cancelled: Arc<AtomicBool>,
    /// What the next calls of `read_output` return.
    pub updates: Arc<Mutex<VecDeque<LogUpdate>>>,
}

impl FakeSimulator {
    /// Queues the statuses of the next run.
    pub fn script(&self, statuses: Vec<RunStatus>) {
        self.scripts.lock().unwrap().push_back(statuses);
    }

    /// Number of runs started.
    pub fn runs(&self) -> usize {
        self.requests.lock().unwrap().len()
    }
}

struct FakeRun {
    statuses: VecDeque<RunStatus>,
    cancelled: Arc<AtomicBool>,
    updates: Arc<Mutex<VecDeque<LogUpdate>>>,
    /// The lines given so far, which a stopped run keeps in its log.
    given: Vec<LogLine>,
}

impl RunHandle for FakeRun {
    fn read_output(&mut self) -> LogUpdate {
        let update = self.updates.lock().unwrap().pop_front();
        let update = update.unwrap_or_default();
        self.given.extend(update.lines.iter().cloned());
        update
    }

    fn poll(&mut self) -> RunStatus {
        if self.statuses.len() > 1 {
            self.statuses.pop_front().unwrap()
        } else {
            self.statuses.front().cloned().unwrap_or(RunStatus::Running)
        }
    }

    fn cancel(&mut self) {
        self.cancelled.store(true, Ordering::SeqCst);
        if !self.statuses.front().is_some_and(RunStatus::is_terminal) {
            let output = RunOutput {
                log: self.given.clone(),
                ..RunOutput::default()
            };
            self.statuses = VecDeque::from([RunStatus::Stopped(Arc::new(output))]);
        }
    }
}

impl Simulator for FakeSimulator {
    fn start(&self, request: RunRequest) -> Result<Box<dyn RunHandle>, SimError> {
        self.requests.lock().unwrap().push(request);
        let statuses = self
            .scripts
            .lock()
            .unwrap()
            .pop_front()
            .unwrap_or_else(|| vec![RunStatus::Running]);
        Ok(Box::new(FakeRun {
            statuses: statuses.into(),
            cancelled: Arc::clone(&self.cancelled),
            updates: Arc::clone(&self.updates),
            given: Vec::new(),
        }))
    }
}

/// File dialogs that return queued paths.
#[derive(Clone, Default)]
pub struct FakeDialogs {
    /// Paths returned by `pick_open`.
    pub open: Arc<Mutex<VecDeque<PathBuf>>>,
    /// Paths returned by `pick_save`.
    pub save: Arc<Mutex<VecDeque<PathBuf>>>,
    /// Paths returned by `pick_executable`.
    pub executable: Arc<Mutex<VecDeque<PathBuf>>>,
    /// Paths returned by `pick_export`.
    pub export: Arc<Mutex<VecDeque<PathBuf>>>,
    /// Paths returned by `pick_image`.
    pub image: Arc<Mutex<VecDeque<PathBuf>>>,
    /// Paths returned by `pick_model_file`.
    pub model: Arc<Mutex<VecDeque<PathBuf>>>,
    /// The start folder of every `pick_model_file` call, in order.
    pub model_start: Arc<Mutex<Vec<Option<PathBuf>>>>,
    /// Paths returned by `pick_symbol`.
    pub symbol: Arc<Mutex<VecDeque<PathBuf>>>,
    /// Paths returned by `pick_symbol_save`.
    pub symbol_save: Arc<Mutex<VecDeque<PathBuf>>>,
    /// Number of save dialogs shown.
    pub save_asked: Arc<AtomicU64>,
}

impl FileDialogs for FakeDialogs {
    fn pick_symbol(&mut self) -> Option<PathBuf> {
        self.symbol.lock().unwrap().pop_front()
    }
    fn pick_symbol_save(&mut self, _suggested: &str) -> Option<PathBuf> {
        self.symbol_save.lock().unwrap().pop_front()
    }
    fn pick_open(&mut self) -> Option<PathBuf> {
        self.open.lock().unwrap().pop_front()
    }
    fn pick_save(&mut self, _suggested: &str) -> Option<PathBuf> {
        self.save_asked.fetch_add(1, Ordering::SeqCst);
        self.save.lock().unwrap().pop_front()
    }
    fn pick_executable(&mut self) -> Option<PathBuf> {
        self.executable.lock().unwrap().pop_front()
    }
    fn pick_export(&mut self, _suggested: &str, _kind: ExportKind) -> Option<PathBuf> {
        self.export.lock().unwrap().pop_front()
    }
    fn pick_model_file(&mut self, start: Option<&Path>) -> Option<PathBuf> {
        self.model_start
            .lock()
            .unwrap()
            .push(start.map(Path::to_path_buf));
        self.model.lock().unwrap().pop_front()
    }
    fn pick_image(&mut self) -> Option<PathBuf> {
        self.image.lock().unwrap().pop_front()
    }
}

/// A web browser that records what it is asked to open, and fails on request.
#[derive(Clone, Default)]
pub struct FakeBrowser {
    /// Every address it was asked to open.
    pub opened: Arc<Mutex<Vec<String>>>,
    /// The reason to fail with; `None` succeeds.
    pub failure: Arc<Mutex<Option<String>>>,
}

impl WebBrowser for FakeBrowser {
    fn open(&mut self, url: &str) -> Result<(), BrowserError> {
        self.opened.lock().unwrap().push(url.to_owned());
        match self.failure.lock().unwrap().clone() {
            Some(reason) => Err(BrowserError::new(reason)),
            None => Ok(()),
        }
    }
}

/// A harness with fakes it can script.
pub struct Fixture {
    /// The harness (its state is the app).
    pub harness: Harness<'static, RigelApp>,
    /// The simulator.
    pub sim: FakeSimulator,
    /// The dialogs.
    pub dialogs: FakeDialogs,
    /// The web browser.
    pub browser: FakeBrowser,
}

/// The default settings with the bottom panel retracted, so that the canvas and the plot have
/// the room that most tests were written for.
pub fn settings() -> Settings {
    Settings {
        bottom_open: false,
        ..Settings::default()
    }
}

/// A line of simulator output.
pub fn log_line(text: &str) -> LogLine {
    LogLine {
        stream: Stream::Stdout,
        text: text.to_owned(),
    }
}

/// Builds the application in a 1280 × 820 harness.
pub fn fixture() -> Fixture {
    fixture_with_settings(settings())
}

/// Builds the application with the bottom panel open.
pub fn fixture_with_bottom_panel() -> Fixture {
    fixture_with_settings(Settings::default())
}

/// Builds the application with given settings.
pub fn fixture_with_settings(settings: Settings) -> Fixture {
    build(vec2(1280.0, 820.0), settings)
}

/// Builds the application with a plot pane tall enough to show a long readout without
/// scrolling.
pub fn fixture_with_tall_pane() -> Fixture {
    fixture_with_settings(Settings {
        plot_size: 600.0,
        ..settings()
    })
}

/// Builds the application in a harness of the given size.
pub fn fixture_with_size(width: f32, height: f32) -> Fixture {
    build(vec2(width, height), settings())
}

fn build(size: egui::Vec2, settings: Settings) -> Fixture {
    let sim = FakeSimulator::default();
    let dialogs = FakeDialogs::default();
    let browser = FakeBrowser::default();
    let app = RigelApp::new(Box::new(sim.clone()), Box::new(dialogs.clone()), settings)
        .with_web_browser(Box::new(browser.clone()));
    let mut harness = Harness::builder()
        .with_size(size)
        .with_accessibility_check(false)
        .with_max_steps(64)
        .with_step_dt(1.0 / 60.0)
        .build_ui_state(|ui: &mut egui::Ui, app: &mut RigelApp| app.show(ui), app);
    harness.run_steps(2);
    Fixture {
        harness,
        sim,
        dialogs,
        browser,
    }
}

impl Fixture {
    /// The application.
    pub fn app(&self) -> &RigelApp {
        self.harness.state()
    }

    /// The application, mutably.
    pub fn app_mut(&mut self) -> &mut RigelApp {
        self.harness.state_mut()
    }

    /// Runs a few frames.
    pub fn frames(&mut self, n: usize) {
        self.harness.run_steps(n);
    }

    /// Screen position of a grid point on the canvas.
    pub fn grid_to_screen(&self, p: GridPoint) -> Pos2 {
        let canvas = &self.app().canvas;
        let rect = canvas.canvas_rect.expect("canvas drawn");
        canvas.view.point_to_screen(rect, p)
    }

    /// Clicks with the primary button at a screen position.
    pub fn click_at(&mut self, pos: Pos2) {
        self.harness.event(egui::Event::PointerMoved(pos));
        self.frames(1);
        self.press(pos, true);
        self.press(pos, false);
        self.frames(2);
    }

    /// Double-clicks at a screen position.
    pub fn double_click_at(&mut self, pos: Pos2) {
        self.harness.event(egui::Event::PointerMoved(pos));
        self.frames(1);
        for _ in 0..2 {
            self.press(pos, true);
            self.press(pos, false);
        }
        self.frames(2);
    }

    fn press(&mut self, pos: Pos2, pressed: bool) {
        self.harness.event(egui::Event::PointerButton {
            pos,
            button: egui::PointerButton::Primary,
            pressed,
            modifiers: egui::Modifiers::NONE,
        });
        self.frames(1);
    }

    /// Drags with the primary button from `a` to `b`, with modifiers.
    pub fn drag(&mut self, a: Pos2, b: Pos2, modifiers: egui::Modifiers) {
        // Keyboard modifiers are input state, held for the whole drag.
        self.harness.event(egui::Event::ModifiersChanged(modifiers));
        self.harness.event(egui::Event::PointerMoved(a));
        self.frames(1);
        self.harness.event(egui::Event::PointerButton {
            pos: a,
            button: egui::PointerButton::Primary,
            pressed: true,
            modifiers,
        });
        self.frames(1);
        let steps = 6;
        for i in 1..=steps {
            let t = i as f32 / steps as f32;
            self.harness
                .event(egui::Event::PointerMoved(a + (b - a) * t));
            self.frames(1);
        }
        self.harness.event(egui::Event::PointerButton {
            pos: b,
            button: egui::PointerButton::Primary,
            pressed: false,
            modifiers,
        });
        self.frames(2);
        self.harness
            .event(egui::Event::ModifiersChanged(egui::Modifiers::NONE));
        self.frames(1);
    }

    /// Presses a key with modifiers.
    pub fn key(&mut self, key: egui::Key, modifiers: egui::Modifiers) {
        self.harness.key_press_modifiers(modifiers, key);
        self.frames(2);
    }
}

/// Waits until the application has read its model library.
pub fn wait_for_library(f: &mut Fixture) {
    let start = std::time::Instant::now();
    while f.app().library.get().is_none() {
        assert!(
            start.elapsed() < std::time::Duration::from_secs(30),
            "the model library was not read: {:?}",
            f.app().library.error()
        );
        std::thread::sleep(std::time::Duration::from_millis(5));
        f.frames(1);
    }
}

/// The transient result of the stored raw file: `v(in)`, `v(out)` and `i(v1)`.
pub fn tran_results() -> ResultSet {
    let path = concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/crates/rigelspice-core/tests/data/raw/tran_binary.raw"
    );
    read_raw(&std::fs::read(path).unwrap()).unwrap()
}

/// A successful run that returns `results`.
pub fn success(results: ResultSet) -> RunStatus {
    RunStatus::Succeeded(Arc::new(RunOutput {
        results: Some(results),
        ..RunOutput::default()
    }))
}

/// Runs a simulation (warnings accepted) that returns `results`.
pub fn simulate(f: &mut Fixture, results: ResultSet) {
    if f.app().doc.schematic.components.is_empty() {
        f.app_mut().doc.apply(|s| {
            place_component(
                s,
                ComponentKind::Resistor,
                GridPoint::new(0, 0),
                Orientation::default(),
            );
            add_text_block(
                s,
                GridPoint::new(0, 8),
                ".tran 10u 5m uic",
                TextOrigin::User,
            );
        });
    }
    f.sim.script(vec![success(results)]);
    f.key(Key::F5, Modifiers::NONE);
    if f.harness.query_by_label("Run anyway").is_some() {
        f.harness.get_by_label("Run anyway").click();
    }
    f.frames(4);
}

/// Draws one resistor whose left node is labeled `Vin`, so that its right node gets the generated
/// name `n001`, with an analysis in a text block.
pub fn draw_labeled(f: &mut Fixture) {
    f.app_mut().doc.apply(|s| {
        place_component(
            s,
            ComponentKind::Resistor,
            GridPoint::new(0, 0),
            Orientation::default(),
        );
        add_label(s, GridPoint::new(-2, 0), NodeName::new("Vin").unwrap());
        add_text_block(
            s,
            GridPoint::new(0, 8),
            ".tran 10u 5m uic",
            TextOrigin::User,
        );
    });
}

/// Labels the right node of the resistor of [`draw_labeled`].
pub fn label_right_node(f: &mut Fixture, name: &str) {
    f.app_mut().doc.apply(|s| {
        add_label(s, GridPoint::new(2, 0), NodeName::new(name).unwrap());
    });
}

/// A transient result with the signals `names`, each of its quantity.
pub fn transient(names: &[(&str, Quantity)]) -> ResultSet {
    let vector = |name: &str, quantity, level: f64| Vector {
        name: name.into(),
        quantity,
        data: VectorData::Real(vec![0.0, level, 0.0]),
    };
    ResultSet {
        plots: vec![PlotData {
            name: "Transient Analysis".into(),
            analysis: AnalysisKind::Transient,
            scale: Vector {
                name: "time".into(),
                quantity: Quantity::Time,
                data: VectorData::Real(vec![0.0, 1e-3, 2e-3]),
            },
            vectors: names
                .iter()
                .zip(1..)
                .map(|((name, quantity), i)| vector(name, quantity.clone(), f64::from(i)))
                .collect(),
        }],
    }
}

/// The button of the plot header that opens the signal list.
pub fn signals_button(f: &Fixture) -> Node<'_> {
    f.harness.get_by_label_contains("Signals ")
}

/// Opens the signal list.
pub fn open_signals(f: &mut Fixture) {
    signals_button(f).click();
    f.frames(3);
}

/// The check box of `name` in the open signal list. The list lies under its button in the
/// accessibility tree, which tells it from the plot legend entry of the same name.
pub fn signal_row<'a>(f: &'a Fixture, name: &'a str) -> Node<'a> {
    signals_button(f).get_by_role_and_label(Role::CheckBox, name)
}

/// Shows a hidden signal, or hides a displayed one, through the signal list.
pub fn toggle_signal(f: &mut Fixture, name: &str) {
    open_signals(f);
    signal_row(f, name).click_accesskit();
    f.frames(2);
    f.key(Key::Escape, Modifiers::NONE);
}

/// The names of the AC views, in the order in which they are offered.
pub const AC_VIEWS: [&str; 5] = ["dB", "Linear", "Phase", "dB + Phase", "Linear + Phase"];

/// The closed AC view list of the plot header, told from the other drop-down lists by its value,
/// when there is one.
pub fn ac_view_list(f: &Fixture) -> Option<Node<'_>> {
    f.harness.query_all_by_role(Role::ComboBox).find(|node| {
        node.value()
            .is_some_and(|value| AC_VIEWS.contains(&value.as_str()))
    })
}

/// Chooses the view of an AC result by its name.
pub fn choose_ac_view(f: &mut Fixture, label: &str) {
    ac_view_list(f).expect("an AC view list").click();
    f.frames(3);
    f.harness.get_by_label(label).click();
    f.frames(4);
}

/// Opens **Simulation → Settings…**.
pub fn open_settings(f: &mut Fixture) {
    f.app_mut()
        .execute(&egui::Context::default(), Command::Settings);
    settle(f);
}

/// The closed compatibility list of the settings dialog, told from other drop-down lists by its
/// value, when there is one.
pub fn compat_list(f: &Fixture) -> Option<Node<'_>> {
    f.harness.query_all_by_role(Role::ComboBox).find(|node| {
        node.value()
            .is_some_and(|value| CompatMode::ALL.iter().any(|mode| mode.label() == value))
    })
}

/// Opens the compatibility list, scrolling the dialog to it first.
pub fn open_compat_list(f: &mut Fixture) {
    compat_list(f).expect("a compatibility list").scroll_to_me();
    settle(f);
    compat_list(f).expect("a compatibility list").click();
    f.frames(3);
}

/// Chooses an entry of the compatibility list by its name.
pub fn choose_compat_mode(f: &mut Fixture, label: &str) {
    open_compat_list(f);
    f.harness.get_by_label(label).scroll_to_me();
    f.frames(3);
    f.harness.get_by_label(label).click();
    f.frames(4);
}

/// The area of the window.
pub fn window_rect(f: &Fixture) -> Rect {
    f.harness.ctx.content_rect()
}

/// The screen rectangle of the dialog whose area has `id`.
pub fn dialog_rect(f: &Fixture, id: egui::Id) -> Rect {
    f.harness
        .ctx
        .memory(|m| m.area_rect(id))
        .unwrap_or_else(|| panic!("no area was shown with {id:?}"))
}

/// Asserts that `inner` lies within `outer`.
#[track_caller]
pub fn assert_inside(outer: Rect, inner: Rect, what: &str) {
    assert!(
        outer.expand(0.5).contains_rect(inner),
        "{what}: {inner:?} is not inside {outer:?}"
    );
}

/// Runs the frames an area needs to take its size after its content changed.
pub fn settle(f: &mut Fixture) {
    f.frames(4);
}

/// Every text drawn in the last frame, with the position of its top left corner.
pub fn drawn_texts(f: &Fixture) -> Vec<(String, Pos2)> {
    fn walk(shape: &egui::Shape, out: &mut Vec<(String, Pos2)>) {
        match shape {
            egui::Shape::Vec(shapes) => shapes.iter().for_each(|s| walk(s, out)),
            egui::Shape::Text(t) => out.push((t.galley.text().to_owned(), t.pos)),
            _ => {}
        }
    }
    let mut out = Vec::new();
    for clipped in &f.harness.output().shapes {
        walk(&clipped.shape, &mut out);
    }
    out
}

/// Draws one frame, including turning its shapes into triangles, and returns how long it took.
pub fn frame_time(f: &mut Fixture) -> Duration {
    let start = Instant::now();
    f.harness.step();
    let shapes = f.harness.output().shapes.clone();
    let pixels_per_point = f.harness.output().pixels_per_point;
    let triangles = f.harness.ctx.tessellate(shapes, pixels_per_point);
    assert!(!triangles.is_empty());
    start.elapsed()
}

/// The longest that 95 % of the frames of an interaction may take (constitution, Principle X).
pub const FRAME: Duration = Duration::from_micros(16_700);

/// Checks that 95 % of the frames of an interaction took at most a frame.
#[track_caller]
pub fn assert_60_fps(what: &str, mut times: Vec<Duration>) {
    assert!(times.len() >= 20, "{what}: only {} frames", times.len());
    times.sort_unstable();
    let percentile = times[(times.len() * 95).div_ceil(100) - 1];
    assert!(percentile <= FRAME, "{what}: {percentile:?}");
}

/// A unique temporary directory removed on drop.
pub struct TempDir(PathBuf);

impl TempDir {
    /// Creates it.
    pub fn new(name: &str) -> Self {
        static N: AtomicU64 = AtomicU64::new(0);
        let dir = std::env::temp_dir().join(format!(
            "rigelspice-ui-{}-{}-{name}",
            std::process::id(),
            N.fetch_add(1, Ordering::Relaxed)
        ));
        std::fs::create_dir_all(&dir).unwrap();
        Self(dir)
    }

    /// Its path.
    pub fn path(&self) -> &Path {
        &self.0
    }
}

impl Drop for TempDir {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.0);
    }
}

/// Opens the menu of this name: the topmost widget so named, since a tab of the bottom panel
/// can have the same name.
pub fn open_menu(f: &Fixture, name: &str) {
    f.harness
        .query_all_by_label(name)
        .min_by(|a, b| a.rect().top().total_cmp(&b.rect().top()))
        .unwrap_or_else(|| panic!("no menu {name}"))
        .click();
}
