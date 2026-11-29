//! Feature 005, US2: Noto Sans, the text scale, and layouts that fit it.

mod common;

use common::{
    FakeDialogs, FakeSimulator, Fixture, assert_inside, drawn_texts, fixture, fixture_with_size,
    open_signals, settle, signal_row, signals_button, simulate, tran_results, window_rect,
};
use eframe::egui::{
    self, FontDefinitions, FontFamily, FontId, Key, Modifiers, Rect, TextStyle, Theme, vec2,
};
use egui_kittest::kittest::Queryable;
use rigelspice::app::RigelApp;
use rigelspice::settings::{DockSide, Settings};
use rigelspice::ui::component_bar::PanelGroup;
use rigelspice::ui::theme;
use rigelspice_core::geometry::{GridPoint, Orientation};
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

#[test]
fn header_status_and_component_panel_fit_the_default_window() {
    let f = plotting(1280.0, 820.0, DockSide::Top);
    let mut rects = header_rects(&f);
    rects.push((
        "status",
        f.harness.get_by_label("Simulation succeeded").rect(),
    ));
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
        f.harness.get_by_label(menu).click();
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
            .find(|(text, pos)| text == name && frame.contains(*pos))
            .unwrap_or_else(|| panic!("{name} is not drawn on the plot"))
            .1
    };
    let height = f
        .harness
        .ctx
        .fonts_mut(|fonts| fonts.row_height(&FontId::new(15.0, FontFamily::Monospace)));
    assert!(at("X2").y - at("X1").y >= height);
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
