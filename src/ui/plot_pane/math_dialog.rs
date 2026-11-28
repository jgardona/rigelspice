//! The **Math…** dialog: listing, adding, editing and removing math signals.

use eframe::egui::{self, Color32, Ui};
use rigelspice_core::signal::math::Expression;
use rigelspice_core::sim::{PlotData, Quantity};

use super::view::PlotView;

/// What is being written in the dialog.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct MathDialog {
    /// The name field; empty to use the expression.
    pub name: String,
    /// The expression field.
    pub expression: String,
    /// The math signal being edited, `None` when adding one.
    pub editing: Option<usize>,
    /// Why the last attempt failed.
    pub error: Option<String>,
}

enum Action {
    Save,
    Edit(usize),
    Remove(usize),
    Close,
}

/// Width of the dialog's contents in points, where the window allows it.
const WIDTH: f32 = 440.0;
/// Room in points that the dialog leaves around its scrolling part, for its title and buttons.
const FRAME: f32 = 150.0;
const ERROR: Color32 = Color32::from_rgb(220, 60, 60);

/// A text field over the whole width, under its label.
fn field(ui: &mut Ui, label: &str, text: &mut String, hint: &str) {
    ui.add_space(4.0);
    let label = ui.label(label);
    ui.add(
        egui::TextEdit::singleline(text)
            .desired_width(f32::INFINITY)
            .hint_text(hint),
    )
    .labelled_by(label.id);
}

/// Appends the signal `name` to an expression, in quotes when it cannot be written otherwise.
fn insert(expression: &mut String, name: &str, plot: &PlotData) {
    let plain = Expression::parse(name).is_ok_and(|e| e.unit(plot).is_ok());
    if !expression.is_empty() && !expression.ends_with([' ', '(']) {
        expression.push(' ');
    }
    if plain {
        expression.push_str(name);
    } else {
        expression.push('"');
        expression.push_str(name);
        expression.push('"');
    }
}

/// Examples written with signals of the results, where they have ones that fit.
fn examples(plot: &PlotData) -> [(&'static str, String); 3] {
    let of = |quantity: Quantity| {
        plot.vectors
            .iter()
            .filter(move |v| v.quantity == quantity)
            .map(|v| v.name.as_str())
    };
    let mut voltages = of(Quantity::Voltage);
    let first = voltages.next().unwrap_or("v(a)");
    let second = voltages.next().unwrap_or("v(b)");
    let current = of(Quantity::Current).next().unwrap_or("i(v1)");
    [
        ("Voltage between two nodes", format!("{first} - {second}")),
        ("Power", format!("{first} * {current}")),
        ("Size without the sign", format!("abs({first})")),
    ]
}

/// How to write an expression: the signals to click, the operators and examples.
fn help(ui: &mut Ui, expression: &mut String, plot: &PlotData) {
    ui.add_space(6.0);
    ui.label("Insert a signal:");
    ui.horizontal_wrapped(|ui| {
        for v in &plot.vectors {
            if ui.button(format!("+ {}", v.name)).clicked() {
                insert(expression, &v.name, plot);
            }
        }
    });
    ui.add_space(6.0);
    ui.label(
        "You can use + - * / ( ) and abs( ). Numbers may end in k, m, u, n, p or meg, such \
         as 1k or 4.7u.",
    );
    ui.add_space(4.0);
    egui::Grid::new("math_examples")
        .num_columns(2)
        .show(ui, |ui| {
            for (what, example) in examples(plot) {
                ui.weak(what);
                ui.monospace(example);
                ui.end_row();
            }
        });
}

/// Shows the dialog when it is open.
pub(super) fn show(ui: &mut Ui, view: &mut PlotView, plot: &PlotData) {
    let Some(mut dialog) = view.math_dialog.take() else {
        return;
    };
    let mut action = None;
    egui::Modal::new(egui::Id::unique("math_dialog")).show(ui.ctx(), |ui| {
        let screen = ui.ctx().content_rect();
        // Set, not only allowed: the fields would otherwise shrink to the shortest text.
        ui.set_width(WIDTH.min(screen.width() - 40.0));
        ui.heading("Math signals");
        egui::ScrollArea::vertical()
            .max_height((screen.height() - FRAME).max(80.0))
            .show(ui, |ui| {
                ui.label(
                    "Make a new signal from the simulated ones. It can be plotted, read with \
                     the cursors and measured like any other.",
                );
                if !view.math.is_empty() {
                    ui.separator();
                    ui.strong("Your math signals");
                    for (i, m) in view.math.iter().enumerate() {
                        ui.horizontal_wrapped(|ui| {
                            ui.monospace(format!("{} = {}", m.name, m.expression));
                            if ui.button(format!("Edit {}", m.name)).clicked() {
                                action = Some(Action::Edit(i));
                            }
                            if ui.button(format!("Remove {}", m.name)).clicked() {
                                action = Some(Action::Remove(i));
                            }
                        });
                    }
                }
                ui.separator();
                field(
                    ui,
                    "Expression",
                    &mut dialog.expression,
                    "what to calculate, such as v(a) - v(b)",
                );
                field(
                    ui,
                    "Name",
                    &mut dialog.name,
                    "optional: the expression is used when empty",
                );
                if let Some(error) = &dialog.error {
                    ui.colored_label(ERROR, error);
                }
                help(ui, &mut dialog.expression, plot);
            });
        ui.separator();
        ui.horizontal(|ui| {
            let confirm = if dialog.editing.is_some() {
                "Apply"
            } else {
                "Add"
            };
            if ui.button(confirm).clicked() {
                action = Some(Action::Save);
            }
            if ui.button("Close").clicked() {
                action = Some(Action::Close);
            }
        });
    });
    match action {
        Some(Action::Save) => {
            match view.save_math(dialog.editing, &dialog.name, &dialog.expression, plot) {
                Ok(()) => dialog = MathDialog::default(),
                Err(e) => dialog.error = Some(e.to_string()),
            }
        }
        Some(Action::Edit(i)) => {
            if let Some(m) = view.math.get(i) {
                dialog = MathDialog {
                    name: m.name.clone(),
                    expression: m.expression.clone(),
                    editing: Some(i),
                    error: None,
                };
            }
        }
        Some(Action::Remove(i)) => {
            view.remove_math(i);
            // The position being edited may have moved.
            dialog = MathDialog::default();
        }
        Some(Action::Close) => return,
        None => {}
    }
    view.math_dialog = Some(dialog);
}
