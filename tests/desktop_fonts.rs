//! Feature 005, FR-019: on KDE the text sizes follow the desktop's font settings (research R9).

mod common;

use std::collections::HashMap;
use std::path::Path;

use common::{
    FakeBrowser, FakeDialogs, FakeSimulator, Fixture, TempDir, ac_view_list, assert_inside,
    compat_list, dialog_rect, drawn_texts, settle, simulate, window_rect,
};
use eframe::egui::{self, TextStyle, Theme, vec2};
use egui_kittest::Harness;
use egui_kittest::kittest::Queryable;
use rigelspice::app::RigelApp;
use rigelspice::platform::desktop_fonts::{FontSizes, kde_font_sizes_with};
use rigelspice::settings::Settings;
use rigelspice::ui::dialogs::{Dialog, PendingAction, SettingsDialog};
use rigelspice::ui::plot_pane::AcMode;
use rigelspice::ui::theme::TextScale;
use rigelspice_core::sim::{
    AnalysisKind, CompatMode, Complex64, PlotData, Quantity, ResultSet, Vector, VectorData,
};

/// One KDE point in interface points: 96 to the inch against 72.
const POINT: f32 = 4.0 / 3.0;

/// Configuration directories with a `kdeglobals` file each, the user's first.
struct Desktop {
    dir: TempDir,
    env: HashMap<&'static str, String>,
}

impl Desktop {
    fn kde() -> Self {
        let dir = TempDir::new("kde");
        let path = |name: &str| dir.path().join(name).display().to_string();
        let env = HashMap::from([
            ("XDG_CURRENT_DESKTOP", "KDE".to_owned()),
            ("XDG_CONFIG_HOME", path("user")),
            (
                "XDG_CONFIG_DIRS",
                format!("{}:{}", path("site"), path("distro")),
            ),
        ]);
        Self { dir, env }
    }

    fn file(self, directory: &str, text: &str) -> Self {
        let directory = self.dir.path().join(directory);
        std::fs::create_dir_all(&directory).unwrap();
        std::fs::write(directory.join("kdeglobals"), text).unwrap();
        self
    }

    fn with(mut self, name: &'static str, value: &str) -> Self {
        self.env.insert(name, value.to_owned());
        self
    }

    fn sizes(&self) -> Option<FontSizes> {
        kde_font_sizes_with(
            |name| self.env.get(name).cloned(),
            |path: &Path| std::fs::read_to_string(path).ok(),
        )
    }
}

#[track_caller]
fn check(sizes: Option<FontSizes>, general: f32, fixed: f32, smallest: f32) {
    let sizes = sizes.expect("a KDE desktop");
    for (found, expected, what) in [
        (sizes.general, general, "general"),
        (sizes.fixed, fixed, "fixed"),
        (sizes.smallest, smallest, "smallest"),
    ] {
        assert!(
            (found - expected).abs() < 0.01,
            "{what}: {found} for {expected}"
        );
    }
}

const THREE: &str = "[General]\n\
    font=Noto Sans,12,-1,5,50,0,0,0,0,0\n\
    fixed=Noto Sans Mono,11,-1,5,400,0,0,0,0,0,0,0,0,0,0,1\n\
    smallestReadableFont=Noto Sans,9,-1,5,50,0,0,0,0,0\n";

#[test]
fn the_three_sizes_are_read_and_converted() {
    let sizes = Desktop::kde().file("user", THREE).sizes();
    check(sizes, 12.0 * POINT, 11.0 * POINT, 9.0 * POINT);
}

#[test]
fn other_desktops_are_left_alone() {
    for desktop in ["GNOME", "", "XFCE", "NOTKDEISH"] {
        let found = Desktop::kde()
            .file("user", THREE)
            .with("XDG_CURRENT_DESKTOP", desktop)
            .sizes();
        assert_eq!(found, None, "{desktop}");
    }
    assert_eq!(kde_font_sizes_with(|_| None, |_| None), None);
}

#[test]
fn kde_may_be_one_of_several_desktop_names() {
    let sizes = Desktop::kde()
        .file("user", THREE)
        .with("XDG_CURRENT_DESKTOP", "X-Fedora:kde")
        .sizes();
    check(sizes, 16.0, 11.0 * POINT, 12.0);
}

#[test]
fn the_user_file_wins_key_by_key() {
    let sizes = Desktop::kde()
        .file("user", "[General]\nfont=Noto Sans,14,-1\n")
        .file("site", "[General]\nfont=A,20,-1\nfixed=B,13,-1\n")
        .file("distro", THREE)
        .sizes();
    check(sizes, 14.0 * POINT, 13.0 * POINT, 9.0 * POINT);
}

#[test]
fn a_key_found_nowhere_takes_the_kde_default() {
    check(
        Desktop::kde().sizes(),
        10.0 * POINT,
        10.0 * POINT,
        8.0 * POINT,
    );
}

#[test]
fn the_directory_in_home_is_used_without_xdg_config_home() {
    let mut desktop = Desktop::kde().file("home/.config", THREE);
    let home = desktop.dir.path().join("home").display().to_string();
    desktop.env.remove("XDG_CONFIG_HOME");
    let sizes = desktop.with("HOME", &home).sizes();
    check(sizes, 16.0, 11.0 * POINT, 12.0);
}

#[test]
fn a_pixel_size_is_used_when_there_is_no_point_size() {
    let sizes = Desktop::kde()
        .file("user", "[General]\nfont=Noto Sans,-1,18,5,50\n")
        .sizes();
    check(sizes, 18.0, 10.0 * POINT, 8.0 * POINT);
}

#[test]
fn values_that_cannot_be_read_are_ignored() {
    let sizes = Desktop::kde()
        .file(
            "user",
            "[General]\nfont=Noto Sans\nfixed=Mono,big,-1\nsmallestReadableFont=S,NaN,-1\n",
        )
        .file("distro", "[General]\nfont=Noto Sans,11,-1\nbroken line\n")
        .sizes();
    check(sizes, 11.0 * POINT, 10.0 * POINT, 8.0 * POINT);
}

#[test]
fn only_the_general_group_counts_and_markers_are_allowed() {
    let text = "[$i]\n\
        [WM]\nfont=W,30,-1\n\
        [General][$i]\n  font[$i] = Noto Sans,12,-1 \n\
        [General][Sub]\nfixed=S,30,-1\n\
        [Other]\nsmallestReadableFont=O,30,-1\n";
    let sizes = Desktop::kde().file("user", text).sizes();
    check(sizes, 16.0, 10.0 * POINT, 8.0 * POINT);
}

/// The application at this size with an injected text scale.
fn application(width: f32, height: f32, scale: TextScale) -> Fixture {
    let sim = FakeSimulator::default();
    let dialogs = FakeDialogs::default();
    let app = RigelApp::new(
        Box::new(sim.clone()),
        Box::new(dialogs.clone()),
        Settings::default(),
    )
    .with_text_scale(scale);
    let mut harness = Harness::builder()
        .with_size(vec2(width, height))
        .with_accessibility_check(false)
        .with_max_steps(64)
        .build_ui_state(|ui: &mut egui::Ui, app: &mut RigelApp| app.show(ui), app);
    harness.run_steps(2);
    Fixture {
        harness,
        sim,
        dialogs,
        browser: FakeBrowser::default(),
    }
}

#[test]
fn the_application_is_drawn_at_the_injected_sizes() {
    let f = application(1280.0, 820.0, TextScale::new(11.0, 14.0, 12.0));
    for theme in [Theme::Dark, Theme::Light] {
        let style = f.harness.ctx.style_of(theme);
        let size = |text: TextStyle| style.text_styles[&text].size;
        assert_eq!(size(TextStyle::Small), 11.0);
        assert_eq!(size(TextStyle::Body), 14.0);
        assert_eq!(size(TextStyle::Button), 14.0);
        assert_eq!(size(TextStyle::Monospace), 12.0);
        assert!((size(TextStyle::Heading) - 14.0 * POINT).abs() < 0.01);
    }
}

#[test]
fn dialogs_stay_inside_the_window_at_the_smallest_and_largest_sizes() {
    let dialogs: [(Dialog, &[&str]); 5] = [
        (
            Dialog::Unsaved(PendingAction::New),
            &["Save", "Discard", "Cancel"],
        ),
        (
            Dialog::Settings(SettingsDialog::default()),
            &["OK", "Cancel"],
        ),
        (
            Dialog::LoadWarnings(vec!["warning".to_owned(); 40]),
            &["OK"],
        ),
        (Dialog::Netlist(".end\n".repeat(80)), &["Copy", "Close"]),
        (Dialog::Log, &["Close"]),
    ];
    for size in [8.0, 32.0] {
        for (width, height) in [(1280.0, 820.0), (640.0, 420.0)] {
            for (dialog, buttons) in &dialogs {
                let mut f = application(width, height, TextScale::new(size, size, size));
                let id = dialog.area_id();
                f.app_mut().dialog = Some(dialog.clone());
                settle(&mut f);
                let what = format!("{size} points, {width} wide, {id:?}");
                let rect = dialog_rect(&f, id);
                assert_inside(window_rect(&f), rect, &what);
                for button in *buttons {
                    let button = f.harness.get_by_label(button).rect();
                    assert_inside(rect, button, &what);
                }
            }
        }
    }
}

#[test]
fn the_ac_view_list_shows_its_longest_entry_at_the_largest_size() {
    // Spec 012: every entry fits the closed list, which stays narrower than the three buttons
    // it replaces; at 32 points those took 266 points.
    let mut f = application(1280.0, 820.0, TextScale::new(32.0, 32.0, 32.0));
    let value = |re: f64| Complex64::new(re, 0.0);
    let vector = |name: &str, quantity, data: [f64; 2]| Vector {
        name: name.into(),
        quantity,
        data: VectorData::Complex(data.map(value).to_vec()),
    };
    simulate(
        &mut f,
        ResultSet {
            plots: vec![PlotData {
                name: "AC Analysis".into(),
                analysis: AnalysisKind::Ac,
                scale: vector("frequency", Quantity::Frequency, [10.0, 100.0]),
                vectors: vec![vector("v(out)", Quantity::Voltage, [1.0, 0.5])],
            }],
        },
    );
    for view in AcMode::ALL {
        f.app_mut().plot.set_ac_mode(view);
        f.frames(4);
        let list = ac_view_list(&f).expect("an AC view list").rect();
        assert!(list.width() < 266.0, "{view:?}: {list:?}");
        let (text, at) = drawn_texts(&f)
            .into_iter()
            .find(|(text, at)| text == view.label() && list.contains(*at))
            .unwrap_or_else(|| panic!("{view:?} is not written in {list:?}"));
        let style = f.harness.ctx.global_style();
        let font = TextStyle::Button.resolve(&style);
        let width = f.harness.ctx.fonts_mut(|fonts| {
            fonts
                .layout_no_wrap(text, font, egui::Color32::WHITE)
                .size()
                .x
        });
        assert!(
            at.x + width <= list.right(),
            "{view:?} is cut off in {list:?}"
        );
    }
}

#[test]
fn the_compatibility_list_shows_its_longest_entry_at_the_largest_size() {
    // Spec 013: the longest name fits the closed list, which fits the dialog.
    let mode = CompatMode::LtPsNetlist;
    for (width, height) in [(1280.0, 820.0), (640.0, 420.0)] {
        let mut f = application(width, height, TextScale::new(32.0, 32.0, 32.0));
        let dialog = Dialog::Settings(SettingsDialog {
            compat_mode: mode,
            ..SettingsDialog::default()
        });
        let id = dialog.area_id();
        f.app_mut().dialog = Some(dialog);
        settle(&mut f);
        compat_list(&f).expect("a list").scroll_to_me();
        settle(&mut f);
        let rect = dialog_rect(&f, id);
        assert_inside(window_rect(&f), rect, "the dialog");
        let list = compat_list(&f).expect("a list").rect();
        assert!(
            list.left() >= rect.left() && list.right() <= rect.right(),
            "{width}: {list:?} is wider than {rect:?}"
        );
        let (text, at) = drawn_texts(&f)
            .into_iter()
            .find(|(text, at)| text == mode.label() && list.contains(*at))
            .unwrap_or_else(|| panic!("{width}: the mode is not written in {list:?}"));
        let style = f.harness.ctx.global_style();
        let font = TextStyle::Button.resolve(&style);
        let written = f.harness.ctx.fonts_mut(|fonts| {
            fonts
                .layout_no_wrap(text, font, egui::Color32::WHITE)
                .size()
                .x
        });
        assert!(
            at.x + written <= list.right(),
            "{width}: cut off in {list:?}"
        );
        let ok = f.harness.get_by_label("OK").rect();
        assert_inside(rect, ok, "OK");
    }
}
