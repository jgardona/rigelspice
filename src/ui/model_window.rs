//! The window that shows the code of a library part (feature 010, contracts/ui.md, "Model
//! window").

use eframe::egui::{self, TextWrapMode, Ui};

use super::modal::{self, DialogSize};

/// What the window shows.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ModelText {
    /// `<library> / <part>`.
    pub title: String,
    /// The description of the library.
    pub description: Vec<String>,
    /// Which values were corrected, for a corrected part.
    pub correction: Option<String>,
    /// The definition used for simulation.
    pub spice: String,
}

/// The identifier of the window.
fn id() -> egui::Id {
    egui::Id::unique("model_window")
}

/// A read-only box of code, which can be selected and copied. Long lines are wrapped to the
/// window; what is copied keeps the lines as they are. `name` is its accessible name.
fn code(ui: &mut Ui, name: &str, text: &str) {
    // A buffer that cannot be written to makes the field read-only.
    let mut buffer = text;
    let field = ui.add(
        egui::TextEdit::multiline(&mut buffer)
            .code_editor()
            .desired_width(ui.available_width())
            .desired_rows(1),
    );
    ui.ctx()
        .accesskit_node_builder(field.id, |node| node.set_label(name));
}

fn body(ui: &mut Ui, text: &ModelText) {
    // Everything wraps within the window, which then scrolls up and down only.
    ui.set_max_width(ui.available_width());
    ui.scope(|ui| {
        ui.style_mut().wrap_mode = Some(TextWrapMode::Wrap);
        for line in &text.description {
            ui.label(line);
        }
        if let Some(note) = &text.correction {
            ui.label(format!("Corrected: {note}"));
        }
    });
    ui.add_space(4.0);
    ui.strong("SPICE");
    code(ui, "SPICE code", &text.spice);
}

/// Shows the window and returns `true` when it is to be closed, with **Close** or Escape. The
/// Escape key is taken, so that nothing below reacts to it.
pub fn show(ctx: &egui::Context, text: &ModelText) -> bool {
    let mut close = ctx.input_mut(|i| i.consume_key(egui::Modifiers::NONE, egui::Key::Escape));
    modal::show(
        ctx,
        id(),
        &text.title,
        DialogSize::Reading,
        &mut close,
        |ui, _| body(ui, text),
        |ui, close| {
            if ui.add(modal::button("Close")).clicked() {
                *close = true;
            }
        },
    );
    close
}
