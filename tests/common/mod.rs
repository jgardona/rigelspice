//! Shared support for the UI integration tests: a scripted simulator, fake file dialogs and a
//! harness around [`RigelApp`].

#![allow(dead_code)] // reason: each test binary uses a different subset of these helpers.

use std::collections::VecDeque;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, AtomicU64, Ordering};
use std::sync::{Arc, Mutex};

use eframe::egui::{self, Pos2, vec2};
use egui_kittest::Harness;
use rigelspice::app::RigelApp;
use rigelspice::platform::file_dialogs::FileDialogs;
use rigelspice::settings::Settings;
use rigelspice_core::geometry::GridPoint;
use rigelspice_core::sim::{RunHandle, RunOutput, RunRequest, RunStatus, SimError, Simulator};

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
}

impl RunHandle for FakeRun {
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
            self.statuses = VecDeque::from([RunStatus::Stopped(Arc::new(RunOutput::default()))]);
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
    /// Number of save dialogs shown.
    pub save_asked: Arc<AtomicU64>,
}

impl FileDialogs for FakeDialogs {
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
}

/// A harness with fakes it can script.
pub struct Fixture {
    /// The harness (its state is the app).
    pub harness: Harness<'static, RigelApp>,
    /// The simulator.
    pub sim: FakeSimulator,
    /// The dialogs.
    pub dialogs: FakeDialogs,
}

/// Builds the application in a 1280 × 820 harness.
pub fn fixture() -> Fixture {
    fixture_with_settings(Settings::default())
}

/// Builds the application with given settings.
pub fn fixture_with_settings(settings: Settings) -> Fixture {
    build(vec2(1280.0, 820.0), settings)
}

/// Builds the application in a harness of the given size.
pub fn fixture_with_size(width: f32, height: f32) -> Fixture {
    build(vec2(width, height), Settings::default())
}

fn build(size: egui::Vec2, settings: Settings) -> Fixture {
    let sim = FakeSimulator::default();
    let dialogs = FakeDialogs::default();
    let app = RigelApp::new(Box::new(sim.clone()), Box::new(dialogs.clone()), settings);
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
