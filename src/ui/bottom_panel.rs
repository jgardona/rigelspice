//! The panel at the bottom of the window, with the Simulation, Results and Compiler tabs (feature 020,
//! contracts/bottom-panel.md); the Results tab holds the list of results and, beside it, the operating-point table
//! (spec 031). The layout follows the messages dock of Qucs-S
//! (`../qucs_s/qucs/messagedock.cpp`); no code is taken from it.

use eframe::egui::{
    self, Align, Align2, Color32, Label, Layout, Panel, Rect, Response, RichText, ScrollArea,
    Sense, TextStyle, Ui, WidgetInfo, accesskit::Role, vec2,
};
use rigelspice_core::sim::{LogLine, Stream};

use super::dialogs::{ERROR, warning_color};
use super::icons::{self, Glyph};
use super::menu::Command;
use super::op_table::{self, OpTableInput, OpTableState, model::OpRow};
use crate::settings::Settings;

/// The least height of the open panel, in points.
pub const MIN_HEIGHT: f32 = 120.0;

/// The largest share of the free height that the open panel takes.
pub const MAX_SHARE: f32 = 0.6;

/// The height that the open panel leaves above it, as far as its own least height allows, in
/// points.
pub const ROOM_ABOVE: f32 = 260.0;

/// The height that it leaves to the schematic and the view tabs above it beside a plot pane above
/// or below them, in points.
const CANVAS_ROOM: f32 = 150.0;

/// The side of an icon, in points.
const ICON: f32 = 16.0;

/// A tab of the panel.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum BottomTab {
    /// Buttons, status and log of the simulation.
    #[default]
    Simulation,
    /// The list of the results of the last run, to choose the one to show (spec 030), with the
    /// table of the operating point beside it (specs 029 and 031).
    Results,
    /// Not available yet.
    Compiler,
}

impl BottomTab {
    const ALL: [Self; 3] = [Self::Simulation, Self::Results, Self::Compiler];

    fn label(self) -> &'static str {
        match self {
            Self::Simulation => "Simulation",
            Self::Results => "Results",
            Self::Compiler => "Compiler",
        }
    }
}

/// State of the panel that is not persisted.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct BottomPanel {
    /// The selected tab.
    pub tab: BottomTab,
}

/// The state of the current or last run, as the status line marks it.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Mark {
    /// No simulation yet.
    Idle,
    /// A simulation is running.
    Running,
    /// It succeeded.
    Succeeded,
    /// It failed.
    Failed,
    /// The user stopped it.
    Stopped,
}

/// One result of a run, as a row of the Results tab.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ResultEntry {
    /// The name of the result.
    pub name: String,
    /// What kind of analysis gave it, in words: "transient", "operating point" and so on.
    pub kind: &'static str,
}

/// The results of the last run, which the Results tab lists so that one can be chosen.
#[derive(Clone, Copy, Debug, Default)]
pub struct ResultsList<'a> {
    /// The results, in the order the run produced them; empty without results.
    pub entries: &'a [ResultEntry],
    /// The position in `entries` of the result shown; ignored when `entries` is empty.
    pub shown: usize,
}

/// What the Simulation tab shows.
#[derive(Clone, Copy, Debug)]
pub struct RunReport<'a> {
    /// The state of the run.
    pub mark: Mark,
    /// The text of the status line.
    pub status: &'a str,
    /// How far a running simulation has come.
    pub progress: Option<&'a str>,
    /// The log of the current or last run.
    pub lines: &'a [LogLine],
    /// The results of the last run.
    pub results: ResultsList<'a>,
}

/// What the operating-point side of the Results tab shows and keeps.
pub struct OpPanel<'a> {
    /// The rows of the operating point of the run, or `None` when the run has none; the side
    /// then says so.
    pub rows: Option<&'a [OpRow]>,
    /// The netlist that gave the rows.
    pub netlist: &'a str,
    /// The designer's choices about the table.
    pub state: &'a mut OpTableState,
}

/// What the operating-point side of the Results tab says when the run has none.
const NO_OP_HINT: &str = "This run has no operating point. Add .op to see one.";

/// The least width of the results list beside the table, in points.
const LIST_MIN_WIDTH: f32 = NAME_COLUMN + 120.0;

/// The least width of the operating-point table beside the list, in points.
const TABLE_MIN_WIDTH: f32 = 240.0;

/// Draws the panel and returns the commands of its buttons. Must be called after the panels it
/// does not extend under, and before those above it.
pub fn show(
    ui: &mut Ui,
    settings: &mut Settings,
    state: &mut BottomPanel,
    report: RunReport<'_>,
    op: OpPanel<'_>,
) -> Vec<Command> {
    let mut commands = Vec::new();
    if !settings.bottom_open {
        // Its own id, so that the open panel keeps its size.
        Panel::bottom("bottom_panel_tabs")
            .resizable(false)
            .show(ui, |ui| tab_strip(ui, settings, state));
        return commands;
    }
    let free = ui.available_height();
    // A plot pane above or below the schematic takes height too: the panel gives way to it.
    let above = if settings.plot_visible && settings.dock_side.is_horizontal() {
        ROOM_ABOVE.max(settings.plot_size + CANVAS_ROOM)
    } else {
        ROOM_ABOVE
    };
    let most = (free * MAX_SHARE).min(free - above).max(MIN_HEIGHT);
    let response = Panel::bottom("bottom_panel")
        .resizable(true)
        .default_size(settings.bottom_height.clamp(MIN_HEIGHT, most))
        .size_range(MIN_HEIGHT..=most)
        .show(ui, |ui| {
            Panel::bottom("bottom_panel_open_tabs")
                .resizable(false)
                .show(ui, |ui| tab_strip(ui, settings, state));
            // Whatever a tab draws stays above the strip, however small the panel is.
            let room = ui.available_rect_before_wrap();
            ui.set_clip_rect(ui.clip_rect().intersect(room));
            match state.tab {
                BottomTab::Simulation => simulation(ui, report, &mut commands),
                BottomTab::Results => results_with_op(ui, report.results, op, &mut commands),
                BottomTab::Compiler => {
                    ui.label("The compiler is not available yet.");
                }
            }
            // The panel keeps its height whatever the tab holds.
            ui.allocate_space(ui.available_size());
        });
    settings.bottom_height = response.response.rect.height();
    commands
}

fn tab_strip(ui: &mut Ui, settings: &mut Settings, state: &mut BottomPanel) {
    // The arrow first, so that it stays in view when the tabs do not fit: it is the way to
    // retract the panel.
    ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
        let (glyph, label) = if settings.bottom_open {
            (Glyph::ChevronDown, "Retract panel")
        } else {
            (Glyph::ChevronUp, "Expand panel")
        };
        if icon_button(ui, glyph, label, false).clicked() {
            settings.bottom_open = !settings.bottom_open;
        }
        ui.with_layout(Layout::left_to_right(Align::Center), |ui| {
            for tab in BottomTab::ALL {
                let selected = state.tab == tab;
                if ui.selectable_label(selected, tab.label()).clicked() {
                    // A click on the tab already shown retracts the panel.
                    settings.bottom_open = !(selected && settings.bottom_open);
                    state.tab = tab;
                }
            }
        });
    });
}

/// A button with an icon and, when `with_text`, its label beside it. The label is always its
/// accessible name.
fn icon_button(ui: &mut Ui, glyph: Glyph, label: &str, with_text: bool) -> Response {
    let padding = ui.spacing().button_padding;
    let font = TextStyle::Button.resolve(ui.style());
    let galley = with_text.then(|| {
        ui.painter()
            .layout_no_wrap(label.to_owned(), font, Color32::PLACEHOLDER)
    });
    let gap = ui.spacing().icon_spacing;
    let text = galley.as_ref().map_or(vec2(0.0, 0.0), |g| g.size());
    let width = ICON + galley.as_ref().map_or(0.0, |_| gap + text.x);
    let size = vec2(width, ICON.max(text.y)) + 2.0 * padding;
    let (rect, response) = ui.allocate_exact_size(size, Sense::click());
    let enabled = ui.is_enabled();
    response.widget_info(|| WidgetInfo::labeled(Role::Button, enabled, label));
    let visuals = *ui.style().interact(&response);
    if response.hovered() || response.has_focus() {
        ui.painter()
            .rect_filled(rect, visuals.corner_radius, visuals.weak_bg_fill);
    }
    let color = visuals.text_color();
    let icon = egui::Rect::from_min_size(
        egui::pos2(rect.left() + padding.x, rect.center().y - ICON / 2.0),
        vec2(ICON, ICON),
    );
    icons::glyph(ui.painter(), icon, glyph, color);
    if let Some(galley) = galley {
        let at = egui::pos2(icon.right() + gap, rect.center().y - text.y / 2.0);
        ui.painter().galley(at, galley, color);
    }
    response
}

fn simulation(ui: &mut Ui, report: RunReport<'_>, commands: &mut Vec<Command>) {
    let running = report.mark == Mark::Running;
    ui.horizontal(|ui| {
        for (glyph, label, command, enabled) in [
            (Glyph::Gear, "Simulate", Command::Run, !running),
            (Glyph::Square, "Stop", Command::Stop, running),
        ] {
            let clicked = ui
                .add_enabled_ui(enabled, |ui| icon_button(ui, glyph, label, true).clicked())
                .inner;
            if clicked {
                commands.push(command);
            }
        }
    });
    ui.separator();
    status_line(ui, report);
    ui.separator();
    log(ui, report.lines);
}

/// The hint of the Results tab when there is nothing to list.
const NO_RESULTS_HINT: &str = "Run a simulation to see its results here.";

/// The room of the name column of the Results tab, in points, at least.
const NAME_COLUMN: f32 = 220.0;

/// The Results tab: the list of results at the left and, at the right, the table of the
/// operating point of the run, with a divider between them that can be dragged. Each side
/// scrolls on its own. Without results there is only the hint of the list.
fn results_with_op(
    ui: &mut Ui,
    list: ResultsList<'_>,
    op: OpPanel<'_>,
    commands: &mut Vec<Command>,
) {
    if list.entries.is_empty() {
        results_tab(ui, list, commands);
        return;
    }
    let width = ui.available_width();
    let most = (width - TABLE_MIN_WIDTH).max(LIST_MIN_WIDTH);
    Panel::left("results_list_side")
        .resizable(true)
        .default_size((width * 0.35).clamp(LIST_MIN_WIDTH, most))
        .size_range(LIST_MIN_WIDTH..=most)
        .show(ui, |ui| results_tab(ui, list, commands));
    match op.rows {
        Some(rows) => op_table::show(
            ui,
            OpTableInput {
                rows,
                netlist: op.netlist,
            },
            op.state,
        ),
        None => {
            ui.label(NO_OP_HINT);
        }
    }
}

/// The results of the last run as a table like that of the operating point: column heads, then
/// one row per result, the one shown filled. A click on another row asks to show it.
fn results_tab(ui: &mut Ui, list: ResultsList<'_>, commands: &mut Vec<Command>) {
    if list.entries.is_empty() {
        ui.label(NO_RESULTS_HINT);
        return;
    }
    let font = TextStyle::Body.resolve(ui.style());
    let row_h = ui.text_style_height(&TextStyle::Body) + 6.0;
    let kind_left = NAME_COLUMN + 8.0;
    // The heads, in the weak color of the table of the operating point.
    let (head, _) = ui.allocate_exact_size(vec2(ui.available_width(), row_h), Sense::hover());
    for (label, left) in [("Name", 8.0), ("Kind", kind_left)] {
        ui.painter().text(
            egui::pos2(head.left() + left, head.center().y),
            Align2::LEFT_CENTER,
            label,
            font.clone(),
            ui.visuals().text_color(),
        );
    }
    ScrollArea::vertical()
        .id_salt("simulation_results")
        .auto_shrink(false)
        .show_rows(ui, row_h, list.entries.len(), |ui, range| {
            for index in range {
                let entry = &list.entries[index];
                let shown = index == list.shown;
                let (rect, response) =
                    ui.allocate_exact_size(vec2(ui.available_width(), row_h), Sense::click());
                response.widget_info(|| {
                    WidgetInfo::selected(Role::Button, true, shown, entry.name.as_str())
                });
                let visuals = ui.visuals();
                let (name_color, kind_color) = if shown {
                    ui.painter()
                        .rect_filled(rect, 2.0, visuals.selection.bg_fill);
                    (
                        visuals.selection.stroke.color,
                        visuals.selection.stroke.color,
                    )
                } else {
                    if response.hovered() {
                        ui.painter()
                            .rect_filled(rect, 2.0, visuals.widgets.hovered.weak_bg_fill);
                    }
                    (visuals.text_color(), visuals.weak_text_color())
                };
                let clip =
                    Rect::from_min_size(rect.min + vec2(8.0, 0.0), vec2(NAME_COLUMN - 8.0, row_h));
                ui.painter().with_clip_rect(clip).text(
                    egui::pos2(rect.left() + 8.0, rect.center().y),
                    Align2::LEFT_CENTER,
                    &entry.name,
                    font.clone(),
                    name_color,
                );
                ui.painter().text(
                    egui::pos2(rect.left() + kind_left, rect.center().y),
                    Align2::LEFT_CENTER,
                    entry.kind,
                    font.clone(),
                    kind_color,
                );
                if response.on_hover_text(&entry.name).clicked() && !shown {
                    commands.push(Command::ShowResult(index));
                }
            }
        });
}

fn status_line(ui: &mut Ui, report: RunReport<'_>) {
    ui.horizontal(|ui| {
        let dark = ui.visuals().dark_mode;
        let mark = match report.mark {
            Mark::Idle => None,
            Mark::Running => Some((Glyph::Busy, ui.visuals().text_color())),
            Mark::Succeeded => Some((Glyph::Check, success_color(dark))),
            Mark::Failed => Some((Glyph::Cross, ERROR)),
            Mark::Stopped => Some((Glyph::Square, warning_color(dark))),
        };
        if let Some((glyph, color)) = mark {
            let (rect, _) = ui.allocate_exact_size(vec2(ICON, ICON), Sense::hover());
            icons::glyph(ui.painter(), rect, glyph, color);
        }
        let status = ui.add(Label::new(report.status).truncate());
        if report.mark == Mark::Failed {
            status.on_hover_text(report.status);
        }
        if let Some(progress) = report.progress {
            ui.add(Label::new(RichText::new(progress).monospace()).truncate());
        }
    });
}

fn success_color(dark_mode: bool) -> Color32 {
    if dark_mode {
        Color32::from_rgb(90, 200, 90)
    } else {
        Color32::from_rgb(20, 120, 40)
    }
}

/// The lines that the simulator printed, errors and warnings in color. Only the rows on screen
/// are laid out, so that a very long log stays fluid.
fn log(ui: &mut Ui, lines: &[LogLine]) {
    let row = ui.text_style_height(&TextStyle::Monospace);
    ScrollArea::both()
        .id_salt("simulation_log")
        // So that the panel can be as low as its own minimum.
        .min_scrolled_height(0.0)
        .auto_shrink(false)
        .stick_to_bottom(true)
        .show_rows(ui, row, lines.len(), |ui, range| {
            // Behind the rows, so that the menu also opens beside the text.
            let area = ui.interact(
                ui.clip_rect(),
                ui.scope_id().with("simulation_log_area"),
                Sense::click(),
            );
            area.context_menu(|ui| copy_log(ui, lines));
            for line in &lines[range] {
                let mut text = RichText::new(&line.text).monospace();
                if line.is_error() {
                    text = text.color(ERROR).strong();
                } else if line.stream == Stream::Stderr {
                    text = text.color(warning_color(ui.visuals().dark_mode));
                }
                ui.add(Label::new(text).extend())
                    .context_menu(|ui| copy_log(ui, lines));
            }
        });
}

/// Selecting reaches only the rows on screen, so the whole log is copied from a menu.
fn copy_log(ui: &mut Ui, lines: &[LogLine]) {
    if ui.button("Copy log").clicked() {
        let all: Vec<&str> = lines.iter().map(|l| l.text.as_str()).collect();
        ui.ctx().copy_text(all.join("\n"));
        ui.close();
    }
}
