//! The application: wires the document, canvas, plot pane, menus, dialogs and simulator.

use std::path::Path;
use std::sync::{Arc, Mutex};
use std::time::Duration;

use eframe::egui::{self, CentralPanel, ColorImage, Panel, ThemePreference, Ui, ViewportCommand};
use rigelspice_core::check::check;
use rigelspice_core::connectivity::Connectivity;
use rigelspice_core::document::Document;
use rigelspice_core::document::io::{load, save};
use rigelspice_core::geometry::GridPoint;
use rigelspice_core::netlist::names::dc_sweep_sources;
use rigelspice_core::netlist::writer::text_tokens;
use rigelspice_core::netlist::{MeterReading, generate, generate_lenient};
use rigelspice_core::painting::draft::PaintingTool;
use rigelspice_core::schematic::edit::{self, ClipboardContent};
use rigelspice_core::signal::unlabeled::UnlabeledNodes;
use rigelspice_core::sim::{
    LogLine, ResultSet, RunHandle, RunOutput, RunRequest, RunStatus, Simulator,
};
use rigelspice_core::symbol::UNITS_PER_GRID;

use crate::identity;
use crate::platform::desktop_theme::{DesktopTheme, NoDesktopTheme};
use crate::platform::file_dialogs::FileDialogs;
use crate::platform::web_browser::{UnavailableBrowser, WebBrowser};
use crate::settings::{Settings, ThemeChoice};
use crate::ui::bottom_panel::{
    self, BottomPanel, BottomTab, Mark, OpPanel, ResultEntry, ResultsList, RunReport,
};
use crate::ui::canvas::symbols::Palette;
use crate::ui::canvas::{self, CanvasState};
use crate::ui::dialogs::{self, Dialog, DialogOutcome, PendingAction, SettingsDialog};
use crate::ui::file_component_dialog::{self, FileComponentDialog};
use crate::ui::menu::{self, Command, MenuState};
use crate::ui::op_table::OpTableState;
use crate::ui::op_table::model::{OpRow, rows_of};
use crate::ui::painting::dialog::{self as painting_dialog, PaintingDialog, PaintingOutcome};
use crate::ui::param_dialog::{self, ParamDialog, ParamOutcome};
use crate::ui::plot_pane::{self, PlotView};
use crate::ui::symbol_editor::{self, tools as symbol_tools};
use crate::ui::theme::TextScale;
use crate::ui::view_tabs::{self, ViewTab};
use crate::ui::{component_bar, dock, theme};

mod export;
pub mod library;
mod meters;
mod probes;
pub mod symbols;

use export::ImageExport;
use library::LibraryHandle;
use meters::Meters;
use probes::Probes;
use symbols::SymbolEditor;

/// State of the last simulation, shown in the status bar.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub enum RunState {
    /// No simulation yet.
    #[default]
    Idle,
    /// A simulation is running.
    Running,
    /// The last simulation succeeded.
    Succeeded,
    /// The last simulation failed, with the reason.
    Failed(String),
    /// The last simulation was stopped by the user.
    Stopped,
}

/// The RigelSpice application.
pub struct RigelApp {
    /// The open document.
    pub doc: Document,
    /// Persisted settings.
    pub settings: Settings,
    /// Canvas state (view, tool, selection).
    pub canvas: CanvasState,
    /// The view that the central area shows.
    pub view_tab: ViewTab,
    /// The Symbol Editor.
    pub symbols: SymbolEditor,
    /// Plot pane state.
    pub plot: PlotView,
    /// Output of the last successful run, which holds its results. Kept behind the shared
    /// pointer so that large results are never copied.
    pub last_success: Option<Arc<RunOutput>>,
    /// Output of the last finished run.
    pub last_output: Option<Arc<RunOutput>>,
    /// State of the last run.
    pub run_state: RunState,
    /// State of the bottom panel.
    pub bottom: BottomPanel,
    /// The designer's choices about the operating-point table (spec 029).
    pub op_table: OpTableState,
    /// The rows of the operating point of the last run, and what they were built from.
    op_rows: Option<(u64, Vec<OpRow>)>,
    /// The signal of the table's picked row that stands out on the drawing.
    op_pin: Option<String>,
    /// The picked row that the status bar last said something about.
    op_announced: Option<String>,
    /// The lines received from the running simulation.
    live_log: Vec<LogLine>,
    /// How far the running simulation has come.
    progress: Option<String>,
    /// Transient status message (for example a refused Run).
    pub status_message: Option<String>,
    /// The open dialog, if any.
    pub dialog: Option<Dialog>,
    /// The open parameter popup, if any.
    pub param_dialog: Option<ParamDialog>,
    /// The open popup of a file component.
    pub file_component_dialog: Option<FileComponentDialog>,
    /// The open properties dialog of a painting, if any.
    pub painting_dialog: Option<PaintingDialog>,
    /// Internal clipboard.
    pub clipboard: ClipboardContent,
    /// Set when the user confirmed leaving the application.
    pub exit_confirmed: bool,
    /// The component model library, which is read in the background.
    pub library: LibraryHandle,
    /// Whether a failure to read the library has been reported.
    library_error_reported: bool,
    simulator: Box<dyn Simulator>,
    file_dialogs: Box<dyn FileDialogs>,
    web_browser: Box<dyn WebBrowser>,
    desktop_theme: Box<dyn DesktopTheme>,
    /// The theme last given to the window, so that it is given again only when it changes.
    applied_theme: Option<ThemePreference>,
    run: Option<Box<dyn RunHandle>>,
    /// The netlist given to the running or last simulation.
    run_netlist: String,
    /// The nodes of that netlist that the user did not name.
    run_unlabeled: UnlabeledNodes,
    /// The meters of the open circuit.
    meters: Meters,
    /// The probe of a net or a part (spec 028).
    probes: Probes,
    /// The meters of the netlist of the running or last simulation.
    run_meters: Vec<MeterReading>,
    /// The image export under way, and where the picture of the screen arrives.
    image_export: Option<ImageExport>,
    screenshot: Arc<Mutex<Option<Arc<ColorImage>>>>,
    title: String,
    shown_plot_once: bool,
    theme_installed: bool,
    text_scale: TextScale,
}

impl RigelApp {
    /// Creates the application with injected services.
    pub fn new(
        simulator: Box<dyn Simulator>,
        file_dialogs: Box<dyn FileDialogs>,
        settings: Settings,
    ) -> Self {
        Self {
            doc: Document::new(),
            settings,
            canvas: CanvasState::default(),
            view_tab: ViewTab::default(),
            symbols: SymbolEditor::default(),
            plot: PlotView::default(),
            last_success: None,
            last_output: None,
            run_state: RunState::Idle,
            bottom: BottomPanel::default(),
            op_table: OpTableState::default(),
            op_rows: None,
            op_pin: None,
            op_announced: None,
            live_log: Vec::new(),
            progress: None,
            status_message: None,
            dialog: None,
            param_dialog: None,
            file_component_dialog: None,
            painting_dialog: None,
            clipboard: ClipboardContent::default(),
            exit_confirmed: false,
            library: LibraryHandle::bundled(),
            library_error_reported: false,
            simulator,
            file_dialogs,
            web_browser: Box::new(UnavailableBrowser),
            desktop_theme: Box::new(NoDesktopTheme),
            applied_theme: None,
            run: None,
            run_netlist: String::new(),
            run_unlabeled: UnlabeledNodes::default(),
            meters: Meters::default(),
            probes: Probes::default(),
            run_meters: Vec::new(),
            image_export: None,
            screenshot: Arc::default(),
            title: String::new(),
            shown_plot_once: false,
            theme_installed: false,
            text_scale: TextScale::default(),
        }
    }

    /// Draws the interface at these text sizes instead of the default ones. Call it before the
    /// first frame.
    #[must_use]
    pub fn with_text_scale(mut self, scale: TextScale) -> Self {
        self.text_scale = scale;
        self
    }

    /// Opens web pages with this browser. Without it none can be opened.
    #[must_use]
    pub fn with_web_browser(mut self, browser: Box<dyn WebBrowser>) -> Self {
        self.web_browser = browser;
        self
    }

    /// Takes the preference of the **System** theme from this desktop. Without it, or when the
    /// desktop says nothing, the theme that the window system reports applies.
    #[must_use]
    pub fn with_desktop_theme(mut self, desktop: Box<dyn DesktopTheme>) -> Self {
        self.desktop_theme = desktop;
        self
    }

    /// Gives the window the theme of the current choice when it differs from the last one given.
    fn apply_theme(&mut self, ctx: &egui::Context) {
        let wanted = match self.settings.theme {
            ThemeChoice::System => self
                .desktop_theme
                .theme()
                .map_or(ThemePreference::System, ThemePreference::from),
            choice => choice.preference(),
        };
        if self.applied_theme != Some(wanted) {
            ctx.set_theme(wanted);
            self.applied_theme = Some(wanted);
            // What this frame has drawn so far may have the theme from before.
            ctx.request_repaint();
        }
    }

    /// The results the plot pane shows: those of the last successful run.
    pub fn shown_results(&self) -> Option<&ResultSet> {
        self.last_success.as_ref().and_then(|o| o.results.as_ref())
    }

    /// Whether a simulation is running.
    pub fn is_running(&self) -> bool {
        self.run.is_some()
    }

    /// Window title: `RigelSpice — <name>[*]` (FR-006), of the document that is shown.
    pub fn window_title(&self) -> String {
        let (name, dirty) = match self.view_tab {
            ViewTab::Schematics => (self.doc.display_name(), self.doc.is_dirty()),
            ViewTab::SymbolEditor => (self.symbols.doc.display_name(), self.symbols.doc.is_dirty()),
        };
        format!("RigelSpice — {name}{}", if dirty { "*" } else { "" })
    }

    /// Status bar text.
    pub fn status_text(&self) -> String {
        if let Some(m) = &self.status_message {
            return m.clone();
        }
        self.run_text()
    }

    /// What became of the current or last run.
    fn run_text(&self) -> String {
        match &self.run_state {
            RunState::Idle => "Ready".to_owned(),
            RunState::Running => "Simulation running…".to_owned(),
            RunState::Succeeded => "Simulation succeeded".to_owned(),
            RunState::Failed(reason) => format!("Simulation failed: {reason}"),
            RunState::Stopped => "Simulation stopped".to_owned(),
        }
    }

    /// Draws one frame and handles its input.
    pub fn show(&mut self, ui: &mut Ui) {
        let ctx = ui.ctx().clone();
        // Here rather than at start-up, so that every host of the application gets the look.
        if !self.theme_installed {
            theme::install(&ctx, self.text_scale);
            self.theme_installed = true;
            // This pass already has the sizes from before; another one draws the first frame.
            ctx.request_discard("the theme was installed");
        }
        self.apply_theme(&ctx);
        self.library.start(&ctx);
        if !self.library_error_reported
            && let Some(error) = self.library.error()
        {
            self.status_message = Some(format!("The model library cannot be used: {error}"));
            self.library_error_reported = true;
        }
        self.handle_close_request(&ctx);
        self.poll_run(&ctx);
        let title = self.window_title();
        if title != self.title {
            ctx.send_viewport_cmd(ViewportCommand::Title(title.clone()));
            self.title = title;
        }

        let modal_open = self.dialog.is_some()
            || self.param_dialog.is_some()
            || self.file_component_dialog.is_some()
            || self.painting_dialog.is_some()
            || self.plot.math_dialog.is_some()
            || self.symbols.state.dialog.is_some();
        // Known from the last frame; the plot pane sets it again while it shows the list.
        let list_open = std::mem::take(&mut self.plot.signal_list_open);
        let mut commands = Vec::new();
        let editing = self.view_tab == ViewTab::SymbolEditor;
        if !modal_open {
            let text_focus = list_open
                || ctx.egui_wants_keyboard_input()
                || !editing
                    && (self.canvas.text_edit.is_some() || self.canvas.label_prompt.is_some());
            commands.extend(menu::shortcuts(&ctx, text_focus));
        }

        let (can_undo, can_redo, has_selection, can_paste) = if editing {
            let symbols = &self.symbols;
            (
                symbols.doc.can_undo(),
                symbols.doc.can_redo(),
                !symbols.state.selection.is_empty(),
                !symbols.state.clipboard.is_empty(),
            )
        } else {
            (
                self.doc.can_undo(),
                self.doc.can_redo(),
                !self.canvas.selection.is_empty(),
                !self.clipboard.is_empty(),
            )
        };
        let menu_state = MenuState {
            can_undo,
            can_redo,
            has_selection,
            can_paste,
            running: self.is_running(),
            plot_visible: self.settings.plot_visible,
            theme: self.settings.theme,
        };
        Panel::top("menu_bar").show(ui, |ui| {
            commands.extend(menu::menu_bar(ui, menu_state));
        });
        let status = self.status_text();
        let hover = if editing {
            let grid = |v: i32| f64::from(v) / f64::from(UNITS_PER_GRID);
            let hover = self.symbols.state.hover;
            hover.map(|h| format!("x {} y {}", grid(h.x), grid(h.y)))
        } else {
            self.canvas.hover.map(|h| format!("x {} y {}", h.x, h.y))
        };
        Panel::bottom("status_bar").show(ui, |ui| {
            ui.horizontal(|ui| {
                ui.label(status);
                if let Some(position) = hover {
                    ui.separator();
                    ui.label(position);
                }
            });
        });
        Panel::right("component_bar")
            .resizable(false)
            .exact_size(match self.view_tab {
                ViewTab::Schematics => component_bar::panel_width(ui.style()),
                ViewTab::SymbolEditor => symbol_tools::panel_width(ui.style()),
            })
            .show(ui, |ui| match self.view_tab {
                ViewTab::Schematics => component_bar::show(ui, &mut self.canvas),
                ViewTab::SymbolEditor => {
                    symbol_tools::show(ui, &mut self.symbols.state, &self.symbols.doc);
                }
            });
        // After the component bar, which keeps the whole height of the window.
        commands.extend(self.show_bottom_panel(ui));
        {
            let results = self.last_success.as_ref().and_then(|o| o.results.as_ref());
            let plot = &mut self.plot;
            // An operating point has no plot: while it is chosen the pane is not drawn (spec 030).
            let hide = results.is_some_and(|r| {
                r.plots
                    .get(plot.plot_index)
                    .is_some_and(|p| p.is_operating_point())
            });
            dock::show_plot_panel(ui, &mut self.settings, hide, |ui| {
                plot_pane::show(ui, results, plot)
            });
            if let Some(message) = plot.message.take() {
                self.status_message = Some(message);
                // The status bar is already drawn for this frame.
                ui.ctx().request_repaint();
            }
        }
        // The canvas reads its keys before a dialog takes them: the settings and About dialogs
        // close on Escape, which must not also drop the tool in use.
        self.canvas.keyboard_taken = self.plot.signal_list_open
            || self.painting_dialog.is_some()
            || matches!(self.dialog, Some(Dialog::Settings(_) | Dialog::About));
        let palette = Palette::for_dark_mode(ui.visuals().dark_mode);
        self.sync_op_pin();
        if self.update_meters(ui.visuals().dark_mode) {
            // The plot is already drawn for this frame.
            ctx.request_repaint();
        }
        // A dialog or an open list has the keyboard.
        let taken = self.canvas.keyboard_taken || modal_open;
        // The canvases paint over this color, which stays behind the tabs.
        let behind = egui::Frame::new().fill(view_tabs::bar_color(ui.visuals()));
        let out = CentralPanel::no_frame()
            .frame(behind)
            .show(ui, |ui| {
                if view_tabs::show(ui, &mut self.view_tab) {
                    // The panels of this frame are those of the other view.
                    ui.ctx().request_repaint();
                }
                match self.view_tab {
                    ViewTab::Schematics => {
                        canvas::interaction::show(ui, &mut self.canvas, &mut self.doc, &palette)
                    }
                    ViewTab::SymbolEditor => {
                        let SymbolEditor { doc, state } = &mut self.symbols;
                        if let Some(message) =
                            symbol_editor::canvas::show(ui, state, doc, &palette, taken)
                        {
                            self.status_message = Some(message);
                        }
                        canvas::CanvasOutput::default()
                    }
                }
            })
            .inner;
        self.export(&ctx);
        if let Some(clicked) = out.meter_click {
            self.handle_meter_click(clicked);
            ctx.request_repaint();
        }
        if let Some(hit) = out.probe_click {
            self.handle_probe_click(hit);
            ctx.request_repaint();
        }
        if let Some(id) = out.open_params {
            self.select_meter(id);
            let folder = self.doc.path().and_then(Path::parent);
            self.file_component_dialog =
                FileComponentDialog::open(&self.doc.schematic, id, folder, &ctx);
            if self.file_component_dialog.is_none() {
                self.param_dialog = ParamDialog::open(&self.doc.schematic, id);
            }
        }
        if let Some(id) = out.open_painting {
            self.painting_dialog = PaintingDialog::open(&self.doc.schematic, id);
        }
        if let Some((tool, at)) = out.new_painting {
            self.painting_dialog = match tool {
                PaintingTool::Text => Some(PaintingDialog::new_text(at)),
                PaintingTool::Image => PaintingDialog::new_image(at),
                // The other paintings are described by their clicks.
                _ => None,
            };
        }

        if !commands.is_empty() {
            // What this frame has drawn may be out of date after them.
            ctx.request_repaint();
        }
        for command in commands {
            self.execute(&ctx, command);
        }

        if let Some(dlg) = self.param_dialog.as_mut() {
            match param_dialog::show(&ctx, dlg, &mut self.doc, self.library.get()) {
                ParamOutcome::Open => {}
                ParamOutcome::Applied | ParamOutcome::Cancelled => self.param_dialog = None,
            }
        }
        if let Some(dlg) = self.file_component_dialog.as_mut() {
            let files = self.file_dialogs.as_mut();
            if file_component_dialog::show(&ctx, dlg, &mut self.doc, files) {
                self.file_component_dialog = None;
            }
        }
        if let Some(dlg) = self.painting_dialog.as_mut() {
            let files = self.file_dialogs.as_mut();
            match painting_dialog::show(&ctx, dlg, &mut self.doc, &palette, files) {
                PaintingOutcome::Open => {}
                PaintingOutcome::Applied | PaintingOutcome::Cancelled => {
                    self.painting_dialog = None;
                }
                PaintingOutcome::Added(id) => {
                    self.painting_dialog = None;
                    self.canvas.selection = edit::Selection {
                        paintings: [id].into(),
                        ..edit::Selection::default()
                    };
                }
            }
        }
        {
            let SymbolEditor { doc, state } = &mut self.symbols;
            symbol_editor::dialogs::show(&ctx, state, doc);
        }
        self.show_dialog(&ctx);
    }

    fn show_bottom_panel(&mut self, ui: &mut Ui) -> Vec<Command> {
        self.refresh_op_rows();
        let mark = match self.run_state {
            RunState::Idle => Mark::Idle,
            RunState::Running => Mark::Running,
            RunState::Succeeded => Mark::Succeeded,
            RunState::Failed(_) => Mark::Failed,
            RunState::Stopped => Mark::Stopped,
        };
        let status = match self.run_state {
            RunState::Idle => "No simulation has run yet".to_owned(),
            _ => self.run_text(),
        };
        let lines = if self.run.is_some() {
            &self.live_log
        } else {
            self.last_output.as_ref().map_or(&[][..], |o| &o.log)
        };
        let entries = self.result_entries();
        let report = RunReport {
            mark,
            status: &status,
            progress: self.progress.as_deref(),
            lines,
            results: ResultsList {
                entries: &entries,
                shown: self.plot.plot_index,
            },
        };
        let rows = self.op_rows.as_ref().map(|(_, rows)| rows.as_slice());
        let op = OpPanel {
            rows,
            netlist: &self.meters_result_netlist(),
            state: &mut self.op_table,
        };
        bottom_panel::show(ui, &mut self.settings, &mut self.bottom, report, op)
    }

    /// The rows of the Results tab: the plots of the shown results, with their kind.
    fn result_entries(&self) -> Vec<ResultEntry> {
        use rigelspice_core::sim::AnalysisKind;
        self.shown_results()
            .map(|r| {
                r.plots
                    .iter()
                    .map(|p| ResultEntry {
                        name: p.name.clone(),
                        kind: match p.analysis {
                            AnalysisKind::Transient => "transient",
                            AnalysisKind::Ac => "ac",
                            AnalysisKind::DcSweep => "dc sweep",
                            AnalysisKind::Op => "operating point",
                            AnalysisKind::Spectrum => "spectrum",
                            AnalysisKind::Other(_) => "other",
                        },
                    })
                    .collect()
            })
            .unwrap_or_default()
    }

    /// Shows the result at `index` of the shown results: an operating point in its tab, a plot in
    /// the plot pane, which a plot brings back when it was hidden.
    fn show_result(&mut self, index: usize) {
        let Some(plot) = self.shown_results().and_then(|r| r.plots.get(index)) else {
            return;
        };
        let is_op = plot.is_operating_point();
        self.plot.select_plot(index);
        // The table of an operating point is beside the list, so it needs no tab change.
        if !is_op {
            self.settings.plot_visible = true;
        }
    }

    /// Builds the rows of the operating point of the shown results, again only when the results
    /// are new, and lets go of a picked row whose signal is gone.
    fn refresh_op_rows(&mut self) {
        let generation = self.plot.generation();
        if self.op_rows.as_ref().map(|(g, _)| *g) != Some(generation) || self.last_success.is_none()
        {
            self.op_rows = self
                .shown_results()
                .and_then(|r| r.plots.iter().find(|p| p.is_operating_point()))
                .map(|plot| (generation, rows_of(plot, self.plot.hidden())));
        }
        if let Some((_, rows)) = &self.op_rows {
            self.op_table.resolve(rows);
        } else {
            self.op_table.selected = None;
        }
    }

    /// Makes the picked row of the table stand out on the drawing while the table is shown, and
    /// says on the status bar why nothing does when it cannot.
    pub(super) fn sync_op_pin(&mut self) {
        self.sync_meters();
        let shown = self.settings.bottom_open
            && self.bottom.tab == BottomTab::Results
            && self.op_rows.is_some();
        let selected = self.op_table.selected.clone();
        let current = self.meters_are_current();
        if selected != self.op_announced {
            self.op_announced.clone_from(&selected);
            if let Some(signal) = selected.as_ref().filter(|_| shown) {
                if !current {
                    self.status_message = Some("The drawing changed since this run".to_owned());
                } else if !self.signal_has_place(signal) {
                    self.status_message =
                        Some(format!("Nothing to show on the drawing for {signal}"));
                }
            }
        }
        self.op_pin = selected.filter(|s| shown && current && self.signal_has_place(s));
    }

    /// After a run: selects the Results tab, which holds the operating-point table, when the run
    /// has an operating point and the panel is open; with the panel retracted, says that there is
    /// one.
    fn show_operating_point_tab(&mut self) {
        let has = self
            .shown_results()
            .is_some_and(|r| r.plots.iter().any(|p| p.is_operating_point()));
        if has && self.settings.bottom_open {
            self.bottom.tab = BottomTab::Results;
        } else if has {
            self.status_message = Some("Operating point ready".to_owned());
        }
    }

    /// Opens the bottom panel on the Simulation tab.
    fn open_simulation_tab(&mut self) {
        self.settings.bottom_open = true;
        self.bottom.tab = BottomTab::Simulation;
    }

    /// Records that a run could not be started: nothing of an earlier log stays under it.
    fn start_failed(&mut self, reason: String) {
        self.last_output = None;
        self.run_state = RunState::Failed(reason);
    }

    fn handle_close_request(&mut self, ctx: &egui::Context) {
        let requested = ctx.input(|i| i.viewport().close_requested());
        let unsaved = self.doc.is_dirty() || self.symbols.doc.is_dirty();
        if requested && unsaved && !self.exit_confirmed {
            ctx.send_viewport_cmd(ViewportCommand::CancelClose);
            self.ask_exit(ctx);
        }
    }

    fn poll_run(&mut self, ctx: &egui::Context) {
        let Some(handle) = self.run.as_mut() else {
            return;
        };
        match handle.poll() {
            RunStatus::Running => {
                let update = handle.read_output();
                self.live_log.extend(update.lines);
                self.progress = update.progress;
                ctx.request_repaint_after(Duration::from_millis(50));
            }
            RunStatus::Succeeded(mut out) => {
                // Dropping the handle gives up its share of the output, which can then be
                // changed without copying it.
                self.run = None;
                // Voltages of unlabeled nodes and currents inside subcircuits are not offered
                // anywhere (spec 011).
                let mut results = Arc::make_mut(&mut out).results.as_mut();
                if let Some(results) = results.as_deref_mut() {
                    results.name_readings(&self.run_meters);
                }
                let (hidden, stash) = results.map(|r| self.run_unlabeled.split_from(r)).unzip();
                self.probes.set_stash(stash.unwrap_or_default());
                if let Some(results) = &out.results {
                    self.plot.meter_signals = self.meter_signals();
                    self.plot.on_new_results(results);
                    self.plot.set_hidden(hidden.unwrap_or_default());
                    self.plot
                        .name_sweeps(results, &dc_sweep_sources(&self.run_netlist));
                    self.last_success = Some(Arc::clone(&out));
                    self.meters_after_run();
                }
                self.show_operating_point_tab();
                if !self.shown_plot_once {
                    self.settings.plot_visible = true;
                    self.shown_plot_once = true;
                }
                self.last_output = Some(out);
                self.run_state = RunState::Succeeded;
            }
            RunStatus::Failed(out, err) => {
                self.run = None;
                self.last_output = Some(out);
                self.run_state = RunState::Failed(err.to_string());
                self.open_simulation_tab();
            }
            RunStatus::Stopped(out) => {
                self.run = None;
                self.last_output = Some(out);
                self.run_state = RunState::Stopped;
            }
        }
        self.drop_live_output();
    }

    /// Forgets what was read from a run that is over; its output holds the complete log.
    fn drop_live_output(&mut self) {
        if self.run.is_none() {
            self.live_log = Vec::new();
            self.progress = None;
        }
    }

    /// Executes a menu or shortcut command.
    pub fn execute(&mut self, ctx: &egui::Context, command: Command) {
        self.status_message = None;
        if self.execute_on_symbol(ctx, command) {
            return;
        }
        match command {
            Command::New => self.guard_unsaved(ctx, PendingAction::New),
            Command::Open => self.guard_unsaved(ctx, PendingAction::Open),
            Command::Exit => self.ask_exit(ctx),
            Command::ShowSchematics => self.view_tab = ViewTab::Schematics,
            Command::ShowSymbolEditor => self.view_tab = ViewTab::SymbolEditor,
            Command::Save => {
                self.save();
            }
            Command::SaveAs => {
                self.save_as();
            }
            Command::Undo => {
                self.doc.undo();
                self.canvas.prune_selection(&self.doc.schematic);
            }
            Command::Redo => {
                self.doc.redo();
                self.canvas.prune_selection(&self.doc.schematic);
            }
            Command::Copy => {
                self.clipboard = edit::copy_items(&self.doc.schematic, &self.canvas.selection);
            }
            Command::Cut => {
                self.clipboard = edit::copy_items(&self.doc.schematic, &self.canvas.selection);
                self.delete_selection();
            }
            Command::Paste => {
                if !self.clipboard.is_empty() {
                    let clip = self.clipboard.clone();
                    let sel = self
                        .doc
                        .apply(|s| edit::paste(s, &clip, GridPoint::new(2, 2)));
                    // Successive pastes keep moving down-right.
                    self.clipboard = edit::copy_items(&self.doc.schematic, &sel);
                    self.canvas.selection = sel;
                }
            }
            Command::Delete => self.delete_selection(),
            Command::SelectAll => self.canvas.selection = edit::select_all(&self.doc.schematic),
            Command::Rotate => self.canvas.rotate(&mut self.doc),
            Command::Mirror => self.canvas.mirror(&mut self.doc),
            Command::FitView => self.canvas.fit_request = true,
            Command::Theme(choice) => {
                self.settings.theme = choice;
                self.apply_theme(ctx);
            }
            Command::Run => self.run_simulation(),
            Command::Stop => {
                if let Some(h) = self.run.as_mut() {
                    h.cancel();
                }
            }
            Command::ShowNetlist => {
                self.dialog = Some(Dialog::Netlist(
                    generate_lenient(&self.doc.schematic).text(),
                ));
            }
            Command::ShowResult(index) => self.show_result(index),
            Command::ShowLog => self.open_simulation_tab(),
            Command::TogglePlot => self.settings.plot_visible = !self.settings.plot_visible,
            Command::Dock(side) => {
                self.settings.dock_side = side;
                self.settings.plot_visible = true;
            }
            Command::Settings => {
                self.dialog = Some(Dialog::Settings(SettingsDialog {
                    path: self
                        .settings
                        .ngspice_path
                        .as_ref()
                        .map(|p| p.display().to_string())
                        .unwrap_or_default(),
                    compat_mode: self.settings.compat_mode,
                }));
            }
            Command::UserManual => self.open_manual(),
            Command::About => self.dialog = Some(Dialog::About),
        }
    }

    /// Help → User Manual: opens the online manual, or shows its address.
    fn open_manual(&mut self) {
        let url = identity::manual_url();
        match self.web_browser.open(&url) {
            Ok(()) => self.status_message = Some(format!("Opening the user manual: {url}")),
            Err(error) => {
                self.dialog = Some(Dialog::ManualAddress {
                    url,
                    reason: error.to_string(),
                });
            }
        }
    }

    fn delete_selection(&mut self) {
        let sel = std::mem::take(&mut self.canvas.selection);
        self.doc.apply(|s| edit::delete_items(s, &sel));
    }

    /// Leaves the application, asking first about each unsaved document.
    fn ask_exit(&mut self, ctx: &egui::Context) {
        if self.doc.is_dirty() {
            self.view_tab = ViewTab::Schematics;
            self.dialog = Some(Dialog::Unsaved(PendingAction::Exit));
        } else {
            self.perform(ctx, PendingAction::Exit);
        }
    }

    fn guard_unsaved(&mut self, ctx: &egui::Context, action: PendingAction) {
        if self.doc.is_dirty() {
            self.dialog = Some(Dialog::Unsaved(action));
        } else {
            self.perform(ctx, action);
        }
    }

    fn perform(&mut self, ctx: &egui::Context, action: PendingAction) {
        match action {
            PendingAction::New => self.replace_document(Document::new()),
            PendingAction::Open => self.open_file(),
            // The circuit is dealt with; the symbol may still be unsaved.
            PendingAction::Exit if self.symbols.doc.is_dirty() => {
                self.view_tab = ViewTab::SymbolEditor;
                self.dialog = Some(Dialog::Unsaved(PendingAction::ExitSymbol));
            }
            PendingAction::Exit | PendingAction::ExitSymbol => {
                self.exit_confirmed = true;
                ctx.send_viewport_cmd(ViewportCommand::Close);
            }
            PendingAction::NewSymbol => self.new_symbol(),
            PendingAction::OpenSymbol => self.open_symbol(),
        }
    }

    fn replace_document(&mut self, doc: Document) {
        self.doc = doc;
        self.canvas.selection = Default::default();
        self.canvas.text_edit = None;
        self.canvas.fit_request = true;
        self.param_dialog = None;
        self.file_component_dialog = None;
        self.painting_dialog = None;
        self.op_table.forget_circuit();
        self.clear_meters();
    }

    /// Opens a file chosen with the file dialog. Errors leave the current document unchanged.
    pub fn open_file(&mut self) {
        let Some(path) = self.file_dialogs.pick_open() else {
            return;
        };
        self.open_path(&path);
    }

    /// Opens `path` (FR-031, FR-031a, FR-033).
    pub fn open_path(&mut self, path: &Path) {
        match load(path) {
            Ok(outcome) => {
                let warnings: Vec<String> =
                    outcome.warnings.iter().map(ToString::to_string).collect();
                self.replace_document(outcome.document);
                self.dialog = match outcome.import_report {
                    Some(report) => Some(Dialog::ImportReport { report, warnings }),
                    None if !warnings.is_empty() => Some(Dialog::LoadWarnings(warnings)),
                    None => None,
                };
            }
            Err(e) => {
                self.dialog = Some(Dialog::Error {
                    title: "Cannot open the file".to_owned(),
                    message: e.to_string(),
                });
            }
        }
    }

    /// Saves to the current path, or asks for one (FR-031). Returns `true` on success.
    pub fn save(&mut self) -> bool {
        match self.doc.path().map(Path::to_path_buf) {
            Some(path) => self.save_to(&path),
            None => self.save_as(),
        }
    }

    /// Asks for a path and saves there. Returns `true` on success.
    pub fn save_as(&mut self) -> bool {
        let suggested = match self.doc.path() {
            Some(_) => self.doc.display_name(),
            None => "untitled.cir".to_owned(),
        };
        let Some(mut path) = self.file_dialogs.pick_save(&suggested) else {
            return false;
        };
        if path.extension().is_none() {
            path.set_extension("cir");
        }
        self.save_to(&path)
    }

    fn save_to(&mut self, path: &Path) -> bool {
        match save(&mut self.doc, path) {
            Ok(()) => true,
            Err(e) => {
                self.dialog = Some(Dialog::Error {
                    title: "Cannot save the file".to_owned(),
                    message: e.to_string(),
                });
                false
            }
        }
    }

    /// Simulation → Run: checks, then starts ngspice (FR-027, FR-030).
    pub fn run_simulation(&mut self) {
        if self.is_running() {
            self.status_message =
                Some("A simulation is already running; stop it first.".to_owned());
            return;
        }
        let s = &self.doc.schematic;
        let conn = Connectivity::build(s, &text_tokens(s));
        let warnings = check(s, &conn);
        if warnings.is_empty() {
            self.start_run();
        } else {
            self.dialog = Some(Dialog::Warnings(warnings));
        }
    }

    fn start_run(&mut self) {
        self.open_simulation_tab();
        let netlist = match generate(&self.doc.schematic) {
            Ok(n) => n,
            Err(e) => {
                self.start_failed(e.to_string());
                self.dialog = Some(Dialog::Error {
                    title: "Cannot generate the netlist".to_owned(),
                    message: e.to_string(),
                });
                return;
            }
        };
        let request = RunRequest {
            netlist: netlist.text(),
            working_dir_hint: self
                .doc
                .path()
                .and_then(Path::parent)
                .map(Path::to_path_buf),
            ngspice_path: self.settings.ngspice_path.clone(),
            compat_mode: self.settings.compat_mode,
        };
        self.run_netlist.clone_from(&request.netlist);
        self.run_unlabeled = UnlabeledNodes::of(&netlist);
        self.run_meters.clone_from(&netlist.meters);
        match self.simulator.start(request) {
            Ok(handle) => {
                self.run = Some(handle);
                self.live_log = Vec::new();
                self.progress = None;
                self.last_output = None;
                self.run_state = RunState::Running;
            }
            Err(e) => {
                self.start_failed(e.to_string());
                self.dialog = Some(Dialog::Error {
                    title: "Cannot run ngspice".to_owned(),
                    message: e.to_string(),
                });
            }
        }
    }

    fn show_dialog(&mut self, ctx: &egui::Context) {
        let Some(dialog) = self.dialog.as_mut() else {
            return;
        };
        let outcome = dialogs::show(ctx, dialog, self.file_dialogs.as_mut());
        match outcome {
            DialogOutcome::Open => {}
            DialogOutcome::Close => self.dialog = None,
            DialogOutcome::RunAnyway => {
                self.dialog = None;
                self.start_run();
            }
            DialogOutcome::Save(action) => {
                self.dialog = None;
                let saved = if action.is_symbol() {
                    self.save_symbol()
                } else {
                    self.save()
                };
                if saved {
                    self.perform(ctx, action);
                }
            }
            DialogOutcome::Discard(action) => {
                self.dialog = None;
                self.perform(ctx, action);
            }
            DialogOutcome::SettingsOk {
                ngspice_path,
                compat_mode,
            } => {
                self.settings.ngspice_path = ngspice_path;
                self.settings.compat_mode = compat_mode;
                self.dialog = None;
            }
        }
    }
}

impl eframe::App for RigelApp {
    fn ui(&mut self, ui: &mut egui::Ui, _frame: &mut eframe::Frame) {
        self.show(ui);
    }

    fn save(&mut self, storage: &mut dyn eframe::Storage) {
        self.settings.save(storage);
    }
}
