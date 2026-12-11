//! Feature 005, US2: Noto Sans, the text scale, and layouts that fit it.

mod common;

use std::sync::{Arc, Mutex};

use common::{
    FakeBrowser, FakeDialogs, FakeSimulator, Fixture, assert_inside, drawn_texts, fixture,
    fixture_with_settings, fixture_with_size, open_signals, settle, signal_row, signals_button,
    simulate, tran_results, window_rect,
};
use eframe::egui::accesskit::Toggled;
use eframe::egui::{
    self, FontDefinitions, FontFamily, FontId, Key, Modifiers, Rect, TextStyle, Theme, vec2,
};
use eframe::egui::{Color32, PointerButton};
use egui_kittest::Harness;
use egui_kittest::kittest::{NodeT, Queryable};
use rigelspice::app::RigelApp;
use rigelspice::platform::desktop_theme::DesktopTheme;
use rigelspice::settings::{DockSide, Settings, ThemeChoice};
use rigelspice::ui::component_bar::PanelGroup;
use rigelspice::ui::dialogs::{Dialog, PendingAction, SettingsDialog};
use rigelspice::ui::painting::dialog::PaintingDialog;
use rigelspice::ui::param_dialog::ParamDialog;
use rigelspice::ui::plot_pane::MathDialog;
use rigelspice::ui::theme;
use rigelspice_core::geometry::{GridPoint, Orientation};
use rigelspice_core::netlist::ImportReport;
use rigelspice_core::painting::PaintPoint;
use rigelspice_core::schematic::ComponentKind;
use rigelspice_core::schematic::edit::place_component;

const FILE: &[u8] = include_bytes!("../assets/fonts/noto-sans/NotoSans-Regular.ttf");

#[test]
fn noto_sans_comes_first_and_the_default_fonts_follow() {
    let ours = theme::font_definitions();
    let default = FontDefinitions::default();
    let proportional = &ours.families[&FontFamily::Proportional];
    assert_eq!(proportional[0], theme::NOTO_SANS);
    let mut fallbacks = default.families[&FontFamily::Proportional].clone();
    fallbacks.push("Hack".to_owned());
    assert_eq!(proportional[1..], fallbacks);
    assert_eq!(
        ours.families[&FontFamily::Monospace],
        default.families[&FontFamily::Monospace],
        "fixed-width text keeps its font"
    );
    assert_eq!(ours.font_data[theme::NOTO_SANS].bytes(), FILE);
}

#[test]
fn the_application_uses_these_fonts() {
    let f = fixture();
    let in_use = f.harness.ctx.fonts(|fonts| fonts.definitions().clone());
    assert_eq!(in_use.families, theme::font_definitions().families);
    assert_eq!(in_use.font_data[theme::NOTO_SANS].bytes(), FILE);
}

#[test]
fn every_symbol_of_the_interface_can_be_drawn() {
    let f = fixture();
    let font = FontId::new(15.0, FontFamily::Proportional);
    for symbol in "µμΩ°—•…→²Δ−".chars() {
        let known = f
            .harness
            .ctx
            .fonts_mut(|fonts| fonts.has_glyphs(&font, &symbol.to_string()));
        assert!(known, "no glyph for {symbol}");
    }
}

#[test]
fn both_themes_have_the_text_scale_and_room_for_it() {
    let f = fixture();
    for theme in [Theme::Dark, Theme::Light] {
        let style = f.harness.ctx.style_of(theme);
        let size = |text: TextStyle| style.text_styles[&text].size;
        assert_eq!(size(TextStyle::Small), 13.0);
        assert_eq!(size(TextStyle::Body), 15.0);
        assert_eq!(size(TextStyle::Button), 15.0);
        assert_eq!(size(TextStyle::Monospace), 15.0);
        assert_eq!(size(TextStyle::Heading), 20.0);
        assert!(style.text_styles.values().all(|font| font.size >= 13.0));
        let spacing = &style.spacing;
        assert_eq!(spacing.item_spacing, vec2(8.0, 4.0));
        assert_eq!(spacing.button_padding, vec2(8.0, 4.0));
        assert_eq!(spacing.interact_size, vec2(44.0, 24.0));
        assert_eq!(spacing.icon_width, 18.0);
        assert_eq!(spacing.icon_width_inner, 10.0);
        assert_eq!(spacing.icon_spacing, 6.0);
    }
}

/// The font sizes with which `text` is laid out among the shapes.
fn sizes_of(shape: &egui::Shape, text: &str, found: &mut Vec<f32>) {
    match shape {
        egui::Shape::Vec(shapes) => shapes.iter().for_each(|s| sizes_of(s, text, found)),
        egui::Shape::Text(t) if t.galley.text() == text => {
            found.extend(t.galley.job.sections.iter().map(|s| s.format.font_id.size));
        }
        _ => {}
    }
}

#[test]
fn the_first_frame_already_has_the_look() {
    let mut app = RigelApp::new(
        Box::new(FakeSimulator::default()),
        Box::new(FakeDialogs::default()),
        Settings::default(),
    );
    let ctx = egui::Context::default();
    let input = egui::RawInput {
        screen_rect: Some(egui::Rect::from_min_size(
            egui::Pos2::ZERO,
            vec2(1280.0, 820.0),
        )),
        ..Default::default()
    };
    let mut output = ctx.run_ui(input, |ui| app.show(ui));
    let mut found = Vec::new();
    for clipped in &output.shapes {
        sizes_of(&clipped.shape, "File", &mut found);
    }
    output.textures_delta.clear();
    assert_eq!(found, [15.0]);
}

/// The buttons of the plot header for a transient result.
const HEADER: [&str; 12] = [
    "Math…",
    "Spectrum",
    "Reset view",
    "Clear cursors",
    "X1",
    "X2",
    "Y1",
    "Y2",
    "View",
    "Measure",
    "Export",
    "Signals ",
];

/// The application at the given size with results shown in a pane docked on `side`.
fn plotting(width: f32, height: f32, side: DockSide) -> Fixture {
    let mut f = fixture_with_size(width, height);
    f.app_mut().settings.dock_side = side;
    simulate(&mut f, tran_results());
    settle(&mut f);
    f
}

fn header_rects(f: &Fixture) -> Vec<(&'static str, Rect)> {
    HEADER
        .iter()
        .map(|label| {
            let node = if label.ends_with(' ') {
                signals_button(f)
            } else {
                f.harness.get_by_label_contains(label)
            };
            (*label, node.rect())
        })
        .collect()
}

#[track_caller]
fn assert_apart(rects: &[(&str, Rect)]) {
    for (i, (a_name, a)) in rects.iter().enumerate() {
        for (b_name, b) in &rects[i + 1..] {
            assert!(
                !a.shrink(0.5).intersects(b.shrink(0.5)),
                "{a_name} {a:?} overlaps {b_name} {b:?}"
            );
        }
    }
}

#[test]
fn the_header_controls_are_reachable_in_the_smallest_window() {
    for side in DockSide::ALL {
        let mut f = plotting(640.0, 420.0, side);
        for label in HEADER {
            if !label.ends_with(' ') {
                f.harness.get_by_label_contains(label).scroll_to_me();
            } else {
                signals_button(&f).scroll_to_me();
            }
            f.frames(30);
            let rect = header_rects(&f)
                .into_iter()
                .find(|(name, _)| *name == label)
                .expect(label)
                .1;
            assert_inside(window_rect(&f), rect, &format!("{side:?} {label}"));
            let canvas = f.app().canvas.canvas_rect.expect("canvas drawn");
            assert!(
                !canvas.shrink(0.5).intersects(rect.shrink(0.5)),
                "{side:?}: {label} {rect:?} is outside the plot pane, over {canvas:?}"
            );
        }
        assert_apart(&header_rects(&f));
    }
}

#[test]
fn the_plot_keeps_room_in_the_smallest_window() {
    for side in DockSide::ALL {
        let f = plotting(640.0, 420.0, side);
        let plot = f.app().plot.transform().expect("plot drawn");
        assert!(
            plot.frame().height() >= 40.0 && plot.frame().width() >= 40.0,
            "{side:?}: {:?}",
            plot.frame()
        );
    }
}

#[test]
fn the_signal_list_opens_inside_the_smallest_window() {
    for side in DockSide::ALL {
        let mut f = plotting(640.0, 420.0, side);
        signals_button(&f).scroll_to_me();
        f.frames(30);
        open_signals(&mut f);
        let row = signal_row(&f, "v(in)").rect();
        assert_inside(window_rect(&f), row, &format!("{side:?} signal row"));
    }
}

/// The lowest widget with this text: the status bar, which the bottom panel can repeat.
fn lowest_text(f: &Fixture, text: &str) -> eframe::egui::Rect {
    f.harness
        .query_all_by_label(text)
        .map(|node| node.rect())
        .max_by(|a, b| a.top().total_cmp(&b.top()))
        .expect("the status")
}

#[test]
fn header_status_and_component_panel_fit_the_default_window() {
    let f = plotting(1280.0, 820.0, DockSide::Top);
    let mut rects = header_rects(&f);
    rects.push(("status", lowest_text(&f, "Simulation succeeded")));
    for (name, rect) in &rects {
        assert_inside(window_rect(&f), *rect, name);
    }
    assert_apart(&rects);
    let titles = PanelGroup::ALL.map(PanelGroup::title);
    for title in std::iter::once("Components").chain(titles) {
        let rect = f.harness.get_by_label(title).rect();
        assert_inside(window_rect(&f), rect, title);
        assert!(rect.width() <= 190.0, "{title}: {}", rect.width());
    }
}

#[test]
fn the_component_panel_items_are_reachable_in_the_smallest_window() {
    let mut f = fixture_with_size(640.0, 420.0);
    for group in PanelGroup::ALL {
        for item in group.items() {
            f.harness.get_by_label(item.name()).scroll_to_me();
            f.frames(30);
            let rect = f.harness.get_by_label(item.name()).rect();
            assert_inside(window_rect(&f), rect, item.name());
        }
    }
}

#[test]
fn every_menu_entry_is_inside_the_smallest_window() {
    let menus: [(&str, &[&str]); 3] = [
        ("File", &["New", "Open…", "Save As…", "Exit"]),
        (
            "Edit",
            &["Undo", "Paste", "Select All", "Mirror", "Fit View"],
        ),
        (
            "Simulation",
            &["Run F5", "Show Netlist", "Plot Pane", "Settings…"],
        ),
    ];
    for (menu, entries) in menus {
        let mut f = fixture_with_size(640.0, 420.0);
        common::open_menu(&f, menu);
        f.frames(4);
        for entry in entries {
            let rect = f.harness.get_by_label_contains(entry).rect();
            assert_inside(window_rect(&f), rect, entry);
        }
    }
}

#[test]
fn the_names_of_close_cursors_do_not_overlap() {
    let mut f = plotting(1280.0, 820.0, DockSide::Top);
    let plot = &mut f.app_mut().plot;
    plot.place_x(0, 2e-3);
    plot.place_x(1, 2e-3);
    f.frames(3);
    let middle = f.app().plot.transform().expect("plot").bounds().center().y;
    f.app_mut().plot.place_y(0, middle);
    f.app_mut().plot.place_y(1, middle);
    f.frames(3);
    let frame = *f.app().plot.transform().expect("plot").frame();
    let at = |name: &str| {
        drawn_texts(&f)
            .into_iter()
            .find(|(text, pos)| {
                (text == name || text.starts_with(&format!("{name} "))) && frame.contains(*pos)
            })
            .unwrap_or_else(|| panic!("{name} is not drawn on the plot"))
            .1
    };
    // The tab of X2 goes one tab, 13 points, below that of X1 (spec 027, research R5); a Y
    // label carries its level after its name.
    assert!(at("X2").y - at("X1").y >= 13.0);
    assert!(at("Y2").x - at("Y1").x >= 20.0);
}

/// The font size of the schematic text that starts with `name`.
fn schematic_text_size(f: &Fixture, name: &str) -> f32 {
    fn walk(shape: &egui::Shape, name: &str, found: &mut Option<f32>) {
        match shape {
            egui::Shape::Vec(shapes) => shapes.iter().for_each(|s| walk(s, name, found)),
            egui::Shape::Text(t) if t.galley.text().starts_with(name) => {
                *found = t.galley.job.sections.first().map(|s| s.format.font_id.size);
            }
            _ => {}
        }
    }
    let mut found = None;
    for clipped in &f.harness.output().shapes {
        walk(&clipped.shape, name, &mut found);
    }
    found.expect("text drawn")
}

#[test]
fn schematic_text_follows_the_zoom() {
    let mut f = fixture();
    f.app_mut().doc.apply(|s| {
        place_component(
            s,
            ComponentKind::Resistor,
            GridPoint::new(10, 10),
            Orientation::default(),
        )
    });
    f.app_mut().canvas.view.zoom = 12.0;
    f.key(Key::Escape, Modifiers::NONE);
    let small = schematic_text_size(&f, "R1\n");
    f.app_mut().canvas.view.zoom = 24.0;
    f.frames(2);
    assert!(schematic_text_size(&f, "R1\n") > 1.5 * small);
}

// ---------------------------------------------------------------- feature 008: theme choice

/// Chooses an entry of the **Theme** menu.
fn choose_theme(f: &mut Fixture, choice: &str) {
    open_theme_menu(f);
    f.harness.get_by_label(choice).click();
    f.frames(3);
}

fn open_theme_menu(f: &mut Fixture) {
    f.harness.get_by_label("Theme").click();
    f.frames(3);
}

/// The theme in use, checked against the visuals that draw it.
fn theme_in_use(f: &Fixture) -> Theme {
    let theme = f.harness.ctx.theme();
    let dark = f.harness.ctx.global_style().visuals.dark_mode;
    assert_eq!(dark, theme == Theme::Dark);
    theme
}

#[test]
fn the_theme_menu_offers_the_themes_and_marks_the_current_one() {
    let mut f = fixture();
    open_theme_menu(&mut f);
    for choice in ThemeChoice::ALL {
        let marked = f
            .harness
            .get_by_label(choice.label())
            .accesskit_node()
            .toggled()
            == Some(Toggled::True);
        assert_eq!(marked, choice == ThemeChoice::System, "{choice:?}");
    }
    let labels: Vec<&str> = ThemeChoice::ALL.map(ThemeChoice::label).to_vec();
    assert_eq!(labels, ["System", "Dark", "Light"]);
}

#[test]
fn a_choice_applies_at_once_and_leaves_the_circuit_alone() {
    let mut f = fixture();
    for (choice, label, theme) in [
        (ThemeChoice::Light, "Light", Theme::Light),
        (ThemeChoice::Dark, "Dark", Theme::Dark),
        (ThemeChoice::Light, "Light", Theme::Light),
        (ThemeChoice::System, "System", Theme::Dark),
    ] {
        choose_theme(&mut f, label);
        assert_eq!(f.app().settings.theme, choice);
        assert_eq!(theme_in_use(&f), theme, "{label}");
    }
    assert!(!f.app().doc.is_dirty());
}

#[test]
fn the_stored_choice_applies_from_the_start() {
    for (choice, theme) in [
        (ThemeChoice::Light, Theme::Light),
        (ThemeChoice::Dark, Theme::Dark),
    ] {
        let f = fixture_with_settings(Settings {
            theme: choice,
            ..common::settings()
        });
        assert_eq!(theme_in_use(&f), theme);
    }
}

#[test]
fn system_follows_a_reported_theme_and_is_dark_without_one() {
    let mut f = fixture();
    assert_eq!(theme_in_use(&f), Theme::Dark, "nothing reports one");
    f.harness.input_mut().system_theme = Some(Theme::Light);
    f.frames(2);
    assert_eq!(theme_in_use(&f), Theme::Light);
    choose_theme(&mut f, "Dark");
    assert_eq!(theme_in_use(&f), Theme::Dark, "a choice wins");
}

/// A desktop whose preference a test sets.
#[derive(Clone, Default)]
struct FakeDesktop(Arc<Mutex<Option<Theme>>>);

impl FakeDesktop {
    fn prefers(&self, theme: Option<Theme>) {
        *self.0.lock().unwrap() = theme;
    }
}

impl DesktopTheme for FakeDesktop {
    fn theme(&self) -> Option<Theme> {
        *self.0.lock().unwrap()
    }
}

/// The application on a desktop with this preference.
fn on_desktop(preference: Option<Theme>, choice: ThemeChoice) -> (Fixture, FakeDesktop) {
    let desktop = FakeDesktop::default();
    desktop.prefers(preference);
    let settings = Settings {
        theme: choice,
        ..common::settings()
    };
    let sim = FakeSimulator::default();
    let dialogs = FakeDialogs::default();
    let app = RigelApp::new(Box::new(sim.clone()), Box::new(dialogs.clone()), settings)
        .with_desktop_theme(Box::new(desktop.clone()));
    let mut harness = Harness::builder()
        .with_size(vec2(1280.0, 820.0))
        .with_accessibility_check(false)
        .with_max_steps(64)
        .build_ui_state(|ui: &mut egui::Ui, app: &mut RigelApp| app.show(ui), app);
    harness.run_steps(2);
    let f = Fixture {
        harness,
        sim,
        dialogs,
        browser: FakeBrowser::default(),
    };
    (f, desktop)
}

/// Regression: **System** stayed dark on Linux, where the window system reports no theme.
#[test]
fn system_follows_the_desktop_from_the_start_and_while_running() {
    let (mut f, desktop) = on_desktop(Some(Theme::Light), ThemeChoice::System);
    assert_eq!(theme_in_use(&f), Theme::Light);
    for preference in [Theme::Dark, Theme::Light] {
        desktop.prefers(Some(preference));
        f.frames(2);
        assert_eq!(theme_in_use(&f), preference);
    }
    desktop.prefers(None);
    f.frames(2);
    assert_eq!(theme_in_use(&f), Theme::Dark, "no preference");
    assert_eq!(f.app().settings.theme, ThemeChoice::System);
    assert!(!f.app().doc.is_dirty());
}

#[test]
fn a_choice_wins_over_the_desktop_until_system_is_chosen_again() {
    let (mut f, desktop) = on_desktop(Some(Theme::Light), ThemeChoice::Dark);
    assert_eq!(theme_in_use(&f), Theme::Dark);
    desktop.prefers(Some(Theme::Dark));
    f.frames(2);
    choose_theme(&mut f, "Light");
    assert_eq!(theme_in_use(&f), Theme::Light);
    f.frames(2);
    assert_eq!(theme_in_use(&f), Theme::Light);
    choose_theme(&mut f, "System");
    assert_eq!(theme_in_use(&f), Theme::Dark, "as the desktop");
}

#[test]
fn a_desktop_without_a_preference_leaves_the_choice_to_the_window_system() {
    let (mut f, _) = on_desktop(None, ThemeChoice::System);
    f.harness.input_mut().system_theme = Some(Theme::Light);
    f.frames(2);
    assert_eq!(theme_in_use(&f), Theme::Light);
}

// ---------------------------------------------------------------- bug theme-accent-contrast

const fn rgb(value: u32) -> Color32 {
    Color32::from_rgb((value >> 16) as u8, (value >> 8) as u8, value as u8)
}

/// The accent: borders of controls, the focused field, the text cursor.
const ACCENT: Color32 = rgb(0x35_84_e4);
/// The darker accent behind white text, at rest, hovered and pressed.
const FILL: Color32 = rgb(0x1c_71_d8);
const FILL_HOVERED: Color32 = rgb(0x1a_5f_b4);
const FILL_PRESSED: Color32 = rgb(0x15_50_8f);

const THEMES: [(Theme, ThemeChoice); 2] = [
    (Theme::Dark, ThemeChoice::Dark),
    (Theme::Light, ThemeChoice::Light),
];

/// The application in the chosen theme.
fn themed(choice: ThemeChoice) -> Fixture {
    fixture_with_settings(Settings {
        theme: choice,
        ..common::settings()
    })
}

/// The WCAG 2 contrast of two opaque colors.
fn contrast(a: Color32, b: Color32) -> f32 {
    fn luminance(color: Color32) -> f32 {
        let linear = |c: u8| {
            let c = f32::from(c) / 255.0;
            if c <= 0.040_45 {
                c / 12.92
            } else {
                ((c + 0.055) / 1.055).powf(2.4)
            }
        };
        0.2126 * linear(color.r()) + 0.7152 * linear(color.g()) + 0.0722 * linear(color.b())
    }
    let (a, b) = (luminance(a), luminance(b));
    (a.max(b) + 0.05) / (a.min(b) + 0.05)
}

#[test]
fn both_themes_have_the_accent_colors_from_the_start() {
    let f = fixture();
    for (theme, ..) in THEMES {
        let dark = theme == Theme::Dark;
        let pick = |d: u32, l: u32| rgb(if dark { d } else { l });
        let visuals = f.harness.ctx.style_of(theme).visuals.clone();
        assert_eq!(visuals.dark_mode, dark);
        assert_eq!(visuals.selection.bg_fill, FILL);
        assert_eq!(visuals.selection.stroke.color, Color32::WHITE);
        let widgets = &visuals.widgets;
        for rest in [&widgets.inactive, &widgets.open] {
            assert_eq!(rest.weak_bg_fill, pick(0x1f_34_50, 0xe8_f1_fd));
            assert_eq!((rest.bg_stroke.width, rest.bg_stroke.color), (1.0, ACCENT));
        }
        assert_eq!(widgets.inactive.bg_fill, pick(0x3d_6b_a8, 0x99_c1_f1));
        let hovered = &widgets.hovered;
        assert_eq!(hovered.weak_bg_fill, pick(0x2a_52_8a, 0xcd_e1_fa));
        assert_eq!(hovered.bg_fill, pick(0x4a_82_c8, 0x7f_b0_ee));
        assert_eq!(hovered.bg_stroke.width, 1.5);
        assert_eq!(hovered.bg_stroke.color, pick(0x62_a0_ea, 0x1c_71_d8));
        let active = &widgets.active;
        assert_eq!(active.weak_bg_fill, pick(0x1c_71_d8, 0xa9_cb_f5));
        assert_eq!(active.bg_fill, pick(0x1c_71_d8, 0xa9_cb_f5));
        assert_eq!(active.bg_stroke.width, 1.5);
        assert_eq!(active.bg_stroke.color, pick(0x99_c1_f1, 0x1a_5f_b4));
        assert_eq!(visuals.hyperlink_color, pick(0x62_a0_ea, 0x1a_5f_b4));
        assert_eq!(visuals.text_cursor.stroke.width, 2.0);
        assert_eq!(visuals.text_cursor.stroke.color, ACCENT);
        // egui writes strong text in this color, so it has to stand out from the panels.
        assert!(contrast(visuals.strong_text_color(), visuals.panel_fill) >= 7.0);
    }
}

#[test]
fn controls_stand_out_and_their_text_can_be_read_in_both_themes() {
    let f = fixture();
    for (theme, ..) in THEMES {
        let visuals = f.harness.ctx.style_of(theme).visuals.clone();
        let widgets = &visuals.widgets;
        // WCAG 2 asks 3 : 1 for the boundary of a control and 4.5 : 1 for text.
        for boundary in [widgets.inactive.bg_stroke.color, visuals.selection.bg_fill] {
            let ratio = contrast(boundary, visuals.panel_fill);
            assert!(ratio >= 3.0, "{theme:?} {boundary:?}: {ratio:.2}");
        }
        for state in [&widgets.inactive, &widgets.hovered, &widgets.active] {
            let ratio = contrast(state.fg_stroke.color, state.weak_bg_fill);
            assert!(ratio >= 4.5, "{theme:?} {state:?}: {ratio:.2}");
        }
        let selection = &visuals.selection;
        assert!(contrast(selection.stroke.color, selection.bg_fill) >= 4.5);
        for fill in [FILL, FILL_HOVERED, FILL_PRESSED] {
            assert!(contrast(Color32::WHITE, fill) >= 4.5, "{fill:?}");
        }
    }
}

/// The fill and the outline color of every rectangle drawn at `at` in the last frame.
fn boxes(f: &Fixture, at: Rect) -> Vec<(Color32, Color32)> {
    fn walk(shape: &egui::Shape, at: Rect, found: &mut Vec<(Color32, Color32)>) {
        match shape {
            egui::Shape::Vec(shapes) => shapes.iter().for_each(|s| walk(s, at, found)),
            egui::Shape::Rect(r)
                if (r.rect.min - at.min).length() <= 2.5
                    && (r.rect.max - at.max).length() <= 2.5 =>
            {
                let outline = if r.stroke.width > 0.0 {
                    r.stroke.color
                } else {
                    Color32::TRANSPARENT
                };
                found.push((r.fill, outline));
            }
            _ => {}
        }
    }
    let mut found = Vec::new();
    for clipped in &f.harness.output().shapes {
        walk(&clipped.shape, at, &mut found);
    }
    found
}

/// The fill of the button named `label`.
#[track_caller]
fn fill_of(f: &Fixture, label: &str) -> Color32 {
    let rect = f.harness.get_by_label(label).rect();
    let found = boxes(f, rect);
    found
        .first()
        .unwrap_or_else(|| panic!("no frame of {label} at {rect:?}"))
        .0
}

/// The color in which the text of the button named `label` is drawn.
#[track_caller]
fn text_color_of(f: &Fixture, label: &str) -> Color32 {
    fn walk(shape: &egui::Shape, label: &str, at: Rect, found: &mut Option<Color32>) {
        match shape {
            egui::Shape::Vec(shapes) => shapes.iter().for_each(|s| walk(s, label, at, found)),
            egui::Shape::Text(t) if t.galley.text() == label && at.contains(t.pos) => {
                let own = t.galley.job.sections[0].format.color;
                *found = Some(
                    t.override_text_color
                        .unwrap_or(if own == Color32::PLACEHOLDER {
                            t.fallback_color
                        } else {
                            own
                        }),
                );
            }
            _ => {}
        }
    }
    let rect = f.harness.get_by_label(label).rect();
    let mut found = None;
    for clipped in &f.harness.output().shapes {
        walk(&clipped.shape, label, rect, &mut found);
    }
    found.unwrap_or_else(|| panic!("{label} is not drawn"))
}

/// Opens one dialog of the application.
type Open = fn(&mut Fixture);

fn dialog(f: &mut Fixture, dialog: Dialog) {
    f.app_mut().dialog = Some(dialog);
}

fn parameters(f: &mut Fixture) {
    let id = f.app_mut().doc.apply(|s| {
        place_component(
            s,
            ComponentKind::Resistor,
            GridPoint::new(10, 10),
            Orientation::default(),
        )
    });
    f.app_mut().param_dialog = ParamDialog::open(&f.app().doc.schematic, id);
}

/// Every dialog with the button that confirms it and the buttons that do not.
fn dialogs() -> Vec<(&'static str, Open, &'static [&'static str])> {
    vec![
        (
            "OK",
            |f| {
                dialog(
                    f,
                    Dialog::Error {
                        title: "Error".to_owned(),
                        message: "message".to_owned(),
                    },
                )
            },
            &[],
        ),
        (
            "OK",
            |f| {
                dialog(
                    f,
                    Dialog::ImportReport {
                        report: ImportReport::default(),
                        warnings: Vec::new(),
                    },
                )
            },
            &[],
        ),
        (
            "OK",
            |f| dialog(f, Dialog::LoadWarnings(vec!["warning".to_owned()])),
            &[],
        ),
        (
            "OK",
            |f| {
                dialog(
                    f,
                    Dialog::ManualAddress {
                        url: "https://example.org".to_owned(),
                        reason: "no browser".to_owned(),
                    },
                )
            },
            &["Copy address"],
        ),
        ("Close", |f| dialog(f, Dialog::About), &[]),
        (
            "Run anyway",
            |f| dialog(f, Dialog::Warnings(Vec::new())),
            &["Cancel"],
        ),
        (
            "Save",
            |f| dialog(f, Dialog::Unsaved(PendingAction::New)),
            &["Discard", "Cancel"],
        ),
        (
            "OK",
            |f| dialog(f, Dialog::Settings(SettingsDialog::default())),
            &["Browse…", "Use PATH", "Cancel"],
        ),
        ("OK", parameters, &["Cancel"]),
        (
            "OK",
            |f| {
                f.app_mut().painting_dialog = Some(PaintingDialog::new_text(PaintPoint::new(0, 0)));
            },
            &["Cancel"],
        ),
        (
            "Add",
            |f| {
                simulate(f, tran_results());
                f.app_mut().plot.math_dialog = Some(MathDialog::default());
            },
            &["Close"],
        ),
        (
            "OK",
            |f| {
                f.key(Key::N, Modifiers::NONE);
                let at = f.grid_to_screen(GridPoint::new(10, 10));
                f.click_at(at);
            },
            &["Cancel"],
        ),
    ]
}

#[test]
fn only_the_confirming_button_of_each_dialog_is_filled_with_the_accent() {
    for (theme, choice) in THEMES {
        for (index, (confirm, open, others)) in dialogs().into_iter().enumerate() {
            let mut f = themed(choice);
            open(&mut f);
            settle(&mut f);
            let what = format!("{theme:?}, dialog {index}");
            assert_eq!(fill_of(&f, confirm), FILL, "{what}: {confirm}");
            assert_eq!(text_color_of(&f, confirm), Color32::WHITE, "{what}");
            for other in others {
                assert_ne!(fill_of(&f, other), FILL, "{what}: {other}");
                assert_ne!(text_color_of(&f, other), Color32::WHITE, "{what}: {other}");
            }
        }
    }
}

/// The settings dialog in the given theme.
fn settings_dialog(choice: ThemeChoice) -> Fixture {
    let mut f = themed(choice);
    dialog(&mut f, Dialog::Settings(SettingsDialog::default()));
    settle(&mut f);
    f
}

#[test]
fn the_confirming_button_reacts_to_the_pointer_and_the_keyboard() {
    for (_, choice) in THEMES {
        let mut f = settings_dialog(choice);
        let at = f.harness.get_by_label("OK").rect().center();
        f.harness.event(egui::Event::PointerMoved(at));
        settle(&mut f);
        assert_eq!(fill_of(&f, "OK"), FILL_HOVERED);
        f.harness.event(egui::Event::PointerButton {
            pos: at,
            button: PointerButton::Primary,
            pressed: true,
            modifiers: Modifiers::NONE,
        });
        settle(&mut f);
        assert_eq!(fill_of(&f, "OK"), FILL_PRESSED);

        let mut f = settings_dialog(choice);
        f.harness.get_by_label("OK").focus();
        settle(&mut f);
        assert_eq!(fill_of(&f, "OK"), FILL_PRESSED);
        // The look of the confirming button stays its own.
        assert_ne!(fill_of(&f, "Cancel"), FILL_PRESSED);
    }
}

#[test]
fn a_disabled_confirming_button_looks_disabled() {
    for (_, choice) in THEMES {
        let mut f = themed(choice);
        parameters(&mut f);
        settle(&mut f);
        let enabled = fill_of(&f, "OK");
        f.app_mut()
            .param_dialog
            .as_mut()
            .expect("popup open")
            .designator
            .clear();
        settle(&mut f);
        assert!(f.harness.get_by_label("OK").accesskit_node().is_disabled());
        assert_ne!(fill_of(&f, "OK"), enabled);
    }
}

#[test]
fn the_focused_text_field_is_outlined_with_the_accent() {
    for (theme, choice) in THEMES {
        let mut f = settings_dialog(choice);
        let field = |f: &Fixture| {
            f.harness
                .get_by_role(egui::accesskit::Role::TextInput)
                .rect()
        };
        let outlines = |f: &Fixture| -> Vec<Color32> {
            boxes(f, field(f))
                .into_iter()
                .map(|(_, line)| line)
                .collect()
        };
        let resting = outlines(&f);
        assert!(!resting.contains(&ACCENT), "{theme:?}: {resting:?}");
        // At rest the field still has an outline, so that it can be found.
        assert!(
            resting.iter().any(|&line| line != Color32::TRANSPARENT),
            "{theme:?}: {resting:?}"
        );
        f.harness
            .get_by_role(egui::accesskit::Role::TextInput)
            .focus();
        settle(&mut f);
        let focused = outlines(&f);
        assert!(focused.contains(&ACCENT), "{theme:?}: {focused:?}");
    }
}

#[test]
fn the_part_picker_cursor_is_ringed_with_the_accent() {
    for (theme, choice) in THEMES {
        let mut f = themed(choice);
        let id = f.app_mut().doc.apply(|s| {
            place_component(
                s,
                ComponentKind::Diode,
                GridPoint::new(10, 10),
                Orientation::default(),
            )
        });
        f.app_mut().param_dialog = ParamDialog::open(&f.app().doc.schematic, id);
        common::wait_for_library(&mut f);
        settle(&mut f);
        f.harness.get_by_label("External").click();
        settle(&mut f);
        // A click puts the cursor on the row.
        f.harness.get_by_label("Group Diodes").click();
        settle(&mut f);
        let row = f.harness.get_by_label("Group Diodes").rect();
        let rings: Vec<Color32> = boxes(&f, row).into_iter().map(|(_, line)| line).collect();
        assert!(rings.contains(&ACCENT), "{theme:?}: {rings:?}");

        // On the row of the chosen part, which is filled, the ring is white.
        f.harness.get_by_label("1N4148").click();
        settle(&mut f);
        let row = f.harness.get_by_label("1N4148").rect();
        let drawn = boxes(&f, row);
        assert!(
            drawn.iter().any(|&(fill, _)| fill == FILL),
            "{theme:?}: {drawn:?}"
        );
        assert!(
            drawn.iter().any(|&(_, line)| line == Color32::WHITE),
            "{theme:?}: {drawn:?}"
        );
    }
}

/// The plot legend draws its dots on the colors of check boxes. In the accent, the dot of a
/// hidden trace would look like a blue trace.
#[test]
fn the_plot_legend_keeps_its_neutral_dots() {
    fn circles(shape: &egui::Shape, at: Rect, found: &mut Vec<(Color32, Color32)>) {
        match shape {
            egui::Shape::Vec(shapes) => shapes.iter().for_each(|s| circles(s, at, found)),
            egui::Shape::Circle(c) if at.contains(c.center) => {
                found.push((c.fill, c.stroke.color));
            }
            _ => {}
        }
    }
    for (theme, choice) in THEMES {
        let mut f = themed(choice);
        simulate(&mut f, tran_results());
        settle(&mut f);
        let entry = |f: &Fixture| {
            f.harness
                .get_by_role_and_label(egui::accesskit::Role::CheckBox, "v(in)")
                .rect()
        };
        // Hides the trace, and moves the pointer away.
        f.harness
            .get_by_role_and_label(egui::accesskit::Role::CheckBox, "v(in)")
            .click();
        settle(&mut f);
        f.harness.event(egui::Event::PointerGone);
        settle(&mut f);
        let mut found = Vec::new();
        for clipped in &f.harness.output().shapes {
            circles(&clipped.shape, entry(&f), &mut found);
        }
        assert_eq!(found.len(), 1, "{theme:?}: the dot of a hidden trace");
        let neutral = theme.default_style().visuals.widgets.inactive.bg_fill;
        assert_eq!(found[0].0, neutral, "{theme:?}");
        assert_ne!(found[0].1, ACCENT, "{theme:?}");
    }
}
