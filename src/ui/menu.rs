//! Menu bar and keyboard shortcuts (FR-002 to FR-005, contracts/ui.md).

use eframe::egui::{self, Button, Key, KeyboardShortcut, Modifiers, Ui};

use crate::settings::{DockSide, ThemeChoice};

/// Every action reachable from menus and shortcuts.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Command {
    /// File → New.
    New,
    /// File → Open….
    Open,
    /// File → Save.
    Save,
    /// File → Save As….
    SaveAs,
    /// File → Exit.
    Exit,
    /// Edit → Undo.
    Undo,
    /// Edit → Redo.
    Redo,
    /// Edit → Cut.
    Cut,
    /// Edit → Copy.
    Copy,
    /// Edit → Paste.
    Paste,
    /// Edit → Delete.
    Delete,
    /// Edit → Select All.
    SelectAll,
    /// Edit → Rotate.
    Rotate,
    /// Edit → Mirror.
    Mirror,
    /// Fit the view to the content.
    FitView,
    /// Theme → ….
    Theme(ThemeChoice),
    /// Simulation → Run.
    Run,
    /// Simulation → Stop.
    Stop,
    /// A click on an entry of the results list of the Simulation tab: shows that result.
    ShowResult(usize),
    /// Simulation → Show Netlist.
    ShowNetlist,
    /// Simulation → Show Output Log: opens the log in the bottom panel.
    ShowLog,
    /// Simulation → Plot Pane → Show/Hide.
    TogglePlot,
    /// Simulation → Plot Pane → Dock ….
    Dock(DockSide),
    /// Simulation → Settings….
    Settings,
    /// Shows the **Schematics** tab.
    ShowSchematics,
    /// Shows the **Symbol Editor** tab.
    ShowSymbolEditor,
    /// Help → User Manual.
    UserManual,
    /// Help → About RigelSpice.
    About,
}

/// State that enables or disables menu items.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct MenuState {
    /// Undo available.
    pub can_undo: bool,
    /// Redo available.
    pub can_redo: bool,
    /// Something is selected.
    pub has_selection: bool,
    /// The internal clipboard holds items.
    pub can_paste: bool,
    /// A simulation is running.
    pub running: bool,
    /// The plot pane is visible.
    pub plot_visible: bool,
    /// The theme choice, marked in the menu.
    pub theme: ThemeChoice,
}

const fn sc(modifiers: Modifiers, key: Key) -> KeyboardShortcut {
    KeyboardShortcut::new(modifiers, key)
}

const CMD: Modifiers = Modifiers::COMMAND;
const CMD_SHIFT: Modifiers = Modifiers {
    alt: false,
    ctrl: false,
    shift: true,
    mac_cmd: false,
    command: true,
};
const SHIFT: Modifiers = Modifiers::SHIFT;
const NONE: Modifiers = Modifiers::NONE;

/// Global shortcuts (work even while typing in a text field), most specific first.
const GLOBAL: [(KeyboardShortcut, Command); 12] = [
    (sc(CMD, Key::Num1), Command::ShowSchematics),
    (sc(CMD, Key::Num2), Command::ShowSymbolEditor),
    (sc(CMD_SHIFT, Key::S), Command::SaveAs),
    (sc(CMD, Key::S), Command::Save),
    (sc(CMD, Key::N), Command::New),
    (sc(CMD, Key::O), Command::Open),
    (sc(CMD, Key::Q), Command::Exit),
    (sc(SHIFT, Key::F5), Command::Stop),
    (sc(NONE, Key::F5), Command::Run),
    (sc(CMD, Key::L), Command::ShowNetlist),
    (sc(NONE, Key::F6), Command::TogglePlot),
    (sc(NONE, Key::F1), Command::UserManual),
];

/// Schematic shortcuts (ignored while a text field has keyboard focus), most specific first.
const SCHEMATIC: [(KeyboardShortcut, Command); 11] = [
    (sc(CMD_SHIFT, Key::Z), Command::Redo),
    (sc(CMD, Key::Z), Command::Undo),
    (sc(CMD, Key::Y), Command::Redo),
    (sc(CMD, Key::X), Command::Cut),
    (sc(CMD, Key::C), Command::Copy),
    (sc(CMD, Key::V), Command::Paste),
    (sc(CMD, Key::A), Command::SelectAll),
    (sc(NONE, Key::Delete), Command::Delete),
    (sc(CMD, Key::M), Command::Mirror),
    (sc(CMD, Key::R), Command::Rotate),
    (sc(NONE, Key::F), Command::FitView),
];

/// Consumes pressed shortcuts and returns their commands. Schematic shortcuts are skipped when
/// `text_focus` is set, so that Ctrl+C/V/X/A/Z act on the text being edited (contracts/ui.md).
pub fn shortcuts(ctx: &egui::Context, text_focus: bool) -> Vec<Command> {
    let mut out = Vec::new();
    ctx.input_mut(|i| {
        for (shortcut, command) in GLOBAL {
            if i.consume_shortcut(&shortcut) {
                out.push(command);
            }
        }
        if !text_focus {
            for (shortcut, command) in SCHEMATIC {
                if i.consume_shortcut(&shortcut) {
                    out.push(command);
                }
            }
        }
    });
    out
}

/// A shortcut as the menus write it, for example `Ctrl+Shift+S`.
fn shortcut_text(shortcut: KeyboardShortcut) -> String {
    let modifiers = shortcut.modifiers;
    let mut text = String::new();
    if modifiers.command || modifiers.ctrl {
        text.push_str("Ctrl+");
    }
    if modifiers.shift {
        text.push_str("Shift+");
    }
    text.push_str(match shortcut.logical_key {
        Key::Delete => "Del",
        key => key.name(),
    });
    text
}

/// Every keyboard shortcut of the menus and the schematic, as the menus write them.
pub fn shortcut_texts() -> Vec<String> {
    GLOBAL
        .iter()
        .chain(&SCHEMATIC)
        .map(|&(shortcut, _)| shortcut_text(shortcut))
        .collect()
}

fn item(
    ui: &mut Ui,
    enabled: bool,
    label: &str,
    shortcut: &str,
    command: Command,
    out: &mut Vec<Command>,
) {
    let mut button = Button::new(label);
    if !shortcut.is_empty() {
        button = button.shortcut_text(shortcut);
    }
    if ui.add_enabled(enabled, button).clicked() {
        out.push(command);
        ui.close();
    }
}

/// Shows the menu bar and returns the chosen commands.
pub fn menu_bar(ui: &mut Ui, state: MenuState) -> Vec<Command> {
    let mut out = Vec::new();
    egui::MenuBar::new().ui(ui, |ui| {
        ui.menu_button("File", |ui| {
            item(ui, true, "New", "Ctrl+N", Command::New, &mut out);
            item(ui, true, "Open…", "Ctrl+O", Command::Open, &mut out);
            item(ui, true, "Save", "Ctrl+S", Command::Save, &mut out);
            item(
                ui,
                true,
                "Save As…",
                "Ctrl+Shift+S",
                Command::SaveAs,
                &mut out,
            );
            ui.separator();
            item(ui, true, "Exit", "Ctrl+Q", Command::Exit, &mut out);
        });
        ui.menu_button("Edit", |ui| {
            item(
                ui,
                state.can_undo,
                "Undo",
                "Ctrl+Z",
                Command::Undo,
                &mut out,
            );
            item(
                ui,
                state.can_redo,
                "Redo",
                "Ctrl+Y",
                Command::Redo,
                &mut out,
            );
            ui.separator();
            item(
                ui,
                state.has_selection,
                "Cut",
                "Ctrl+X",
                Command::Cut,
                &mut out,
            );
            item(
                ui,
                state.has_selection,
                "Copy",
                "Ctrl+C",
                Command::Copy,
                &mut out,
            );
            item(
                ui,
                state.can_paste,
                "Paste",
                "Ctrl+V",
                Command::Paste,
                &mut out,
            );
            item(
                ui,
                state.has_selection,
                "Delete",
                "Del",
                Command::Delete,
                &mut out,
            );
            ui.separator();
            item(
                ui,
                true,
                "Select All",
                "Ctrl+A",
                Command::SelectAll,
                &mut out,
            );
            item(ui, true, "Rotate", "Ctrl+R", Command::Rotate, &mut out);
            item(ui, true, "Mirror", "Ctrl+M", Command::Mirror, &mut out);
            ui.separator();
            item(ui, true, "Fit View", "F", Command::FitView, &mut out);
        });
        ui.menu_button("Simulation", |ui| {
            item(ui, !state.running, "Run", "F5", Command::Run, &mut out);
            item(
                ui,
                state.running,
                "Stop",
                "Shift+F5",
                Command::Stop,
                &mut out,
            );
            ui.separator();
            item(
                ui,
                true,
                "Show Netlist",
                "Ctrl+L",
                Command::ShowNetlist,
                &mut out,
            );
            item(ui, true, "Show Output Log", "", Command::ShowLog, &mut out);
            ui.menu_button("Plot Pane", |ui| {
                let toggle = if state.plot_visible { "Hide" } else { "Show" };
                item(ui, true, toggle, "F6", Command::TogglePlot, &mut out);
                ui.separator();
                for side in DockSide::ALL {
                    item(ui, true, side.label(), "", Command::Dock(side), &mut out);
                }
            });
            ui.separator();
            item(ui, true, "Settings…", "", Command::Settings, &mut out);
        });
        ui.menu_button("Theme", |ui| {
            for choice in ThemeChoice::ALL {
                if ui.radio(state.theme == choice, choice.label()).clicked() {
                    out.push(Command::Theme(choice));
                    ui.close();
                }
            }
        });
        ui.menu_button("Help", |ui| {
            item(ui, true, "User Manual", "F1", Command::UserManual, &mut out);
            item(ui, true, "About RigelSpice", "", Command::About, &mut out);
            ui.separator();
            // The installed version, to compare with the one the manual describes.
            ui.add_enabled(
                false,
                egui::Label::new(concat!("RigelSpice ", env!("CARGO_PKG_VERSION"))),
            );
        });
    });
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn shortcuts_are_written_as_in_the_menus() {
        let texts = shortcut_texts();
        for expected in [
            "Ctrl+1",
            "Ctrl+2",
            "Ctrl+Shift+S",
            "Ctrl+N",
            "Shift+F5",
            "F1",
            "Del",
            "Ctrl+R",
        ] {
            assert!(texts.iter().any(|t| t == expected), "{expected}: {texts:?}");
        }
    }
}
