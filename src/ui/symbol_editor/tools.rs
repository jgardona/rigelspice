//! The **Symbol tools** panel, which takes the place of the component panel, and what each tool
//! makes of its clicks (feature 034, contracts/user-interface.md).

use std::f32::consts::TAU;

use eframe::egui::{self, Role, Sense, StrokeKind, Ui, WidgetInfo, vec2};
use rigelspice_core::symbol::{FULL_TURN, Item, Point};

use super::EditorState;
use super::dialogs::EditorDialog;
use crate::app::symbols::SymbolDocument;
use crate::ui::component_bar::{self, BUTTON_SIZE};
use crate::ui::icons;

/// Gap between panel buttons, in points.
const GAP: f32 = 4.0;
/// Buttons in a row.
const COLUMNS: u8 = 4;

/// A tool of the Symbol Editor.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum SymbolTool {
    /// Select, move and resize.
    #[default]
    Select,
    /// Add a pin.
    Pin,
    /// A straight line.
    Line,
    /// An outlined rectangle.
    Rectangle,
    /// A filled rectangle.
    FilledRectangle,
    /// An outlined ellipse.
    Ellipse,
    /// A filled ellipse.
    FilledEllipse,
    /// A part of an ellipse.
    Arc,
    /// An outlined triangle.
    Triangle,
    /// A filled triangle.
    FilledTriangle,
    /// The windings of a coil.
    Coil,
    /// The zigzag of a resistor.
    Zigzag,
    /// A line of text.
    Text,
}

impl SymbolTool {
    /// Every tool, in panel order.
    pub const ALL: [Self; 13] = [
        Self::Select,
        Self::Pin,
        Self::Line,
        Self::Rectangle,
        Self::FilledRectangle,
        Self::Ellipse,
        Self::FilledEllipse,
        Self::Arc,
        Self::Triangle,
        Self::FilledTriangle,
        Self::Coil,
        Self::Zigzag,
        Self::Text,
    ];

    /// The name shown in the tooltip and given to assistive technology.
    pub fn name(self) -> &'static str {
        match self {
            Self::Select => "Select",
            Self::Pin => "Pin",
            Self::Line => "Line",
            Self::Rectangle => "Rectangle",
            Self::FilledRectangle => "Filled Rectangle",
            Self::Ellipse => "Ellipse",
            Self::FilledEllipse => "Filled Ellipse",
            Self::Arc => "Arc",
            Self::Triangle => "Triangle",
            Self::FilledTriangle => "Filled Triangle",
            Self::Coil => "Coil",
            Self::Zigzag => "Zigzag",
            Self::Text => "Text",
        }
    }

    /// The hint shown above the canvas while the tool is in use.
    pub fn hint(self) -> Option<String> {
        let steps = match self {
            Self::Select => return None,
            Self::Pin => "click where it connects",
            Self::Line => "click the start, then the end",
            Self::Rectangle
            | Self::FilledRectangle
            | Self::Ellipse
            | Self::FilledEllipse
            | Self::Coil
            | Self::Zigzag => "click one corner, then the opposite one",
            Self::Arc => "click two corners, then where the arc starts and ends",
            Self::Triangle | Self::FilledTriangle => "click the three corners",
            Self::Text => "click where it goes",
        };
        Some(format!("{} — {steps}, Esc to stop", self.name()))
    }

    /// The item with these points, the last of which completes it; `None` for the tools that are
    /// not described by points alone.
    fn item(self, points: &[Point]) -> Option<Item> {
        Some(match (self, points) {
            (Self::Line, &[a, b]) => Item::Line { a, b },
            (Self::Rectangle | Self::FilledRectangle, &[a, b]) => Item::Rect {
                a,
                b,
                filled: self == Self::FilledRectangle,
            },
            (Self::Ellipse | Self::FilledEllipse, &[a, b]) => Item::Ellipse {
                a,
                b,
                filled: self == Self::FilledEllipse,
            },
            (Self::Coil, &[a, b]) => Item::Coil { a, b },
            (Self::Zigzag, &[a, b]) => Item::Zigzag { a, b },
            (Self::Triangle | Self::FilledTriangle, &[p, q, r]) => Item::Triangle {
                p,
                q,
                r,
                filled: self == Self::FilledTriangle,
            },
            _ => return None,
        })
    }
}

/// The direction from the middle of the box from `a` to `b` to `pointer`, in symbol units, as
/// sixteenths of a degree counterclockwise from the positive x axis.
fn direction(a: Point, b: Point, pointer: (f32, f32)) -> i32 {
    let (cx, cy) = ((a.x + b.x) as f32 / 2.0, (a.y + b.y) as f32 / 2.0);
    let angle = (cy - pointer.1).atan2(pointer.0 - cx);
    (angle / TAU * FULL_TURN as f32).round() as i32
}

/// The arc in the box from `a` to `b` from `start` to the direction of the pointer.
fn arc(a: Point, b: Point, start: i32, pointer: (f32, f32)) -> Option<Item> {
    let item = Item::Arc {
        a,
        b,
        start: start.rem_euclid(FULL_TURN),
        span: direction(a, b, pointer) - start,
    };
    item.validate().ok().map(|()| item)
}

/// What to show of the item being drawn, with the pointer at `at` (snapped) and `pointer`
/// (exact).
pub(super) fn preview(state: &EditorState, at: Point, pointer: (f32, f32)) -> Option<Item> {
    let tool = state.tool;
    match *state.points.as_slice() {
        [] => None,
        [a, b] if tool == SymbolTool::Arc => match state.arc_start {
            Some(start) => arc(a, b, start, pointer),
            None => Some(Item::Ellipse {
                a,
                b,
                filled: false,
            }),
        },
        [a] if tool == SymbolTool::Arc => Some(Item::Ellipse {
            a,
            b: at,
            filled: false,
        }),
        [a] if matches!(tool, SymbolTool::Triangle | SymbolTool::FilledTriangle) => {
            Some(Item::Line { a, b: at })
        }
        _ => {
            let mut points = state.points.clone();
            points.push(at);
            tool.item(&points)
        }
    }
    .filter(|item| item.validate().is_ok())
}

/// Takes a click of a drawing tool at `at` (snapped) and `pointer` (exact, in symbol units). A
/// finished item is one undo step and becomes the selection. Returns why one could not be added.
pub(super) fn click(
    state: &mut EditorState,
    doc: &mut SymbolDocument,
    at: Point,
    pointer: (f32, f32),
) -> Option<String> {
    let tool = state.tool;
    let finished = match tool {
        SymbolTool::Select => return None,
        SymbolTool::Pin => {
            state.dialog = Some(EditorDialog::new_pin(&doc.symbol, at));
            return None;
        }
        SymbolTool::Text => {
            state.dialog = Some(EditorDialog::new_text(at));
            return None;
        }
        SymbolTool::Arc => match *state.points.as_slice() {
            [a, b] => match state.arc_start {
                Some(start) => arc(a, b, start, pointer),
                None => {
                    state.arc_start = Some(direction(a, b, pointer));
                    return None;
                }
            },
            [a] => {
                if a.x != at.x && a.y != at.y {
                    state.points.push(at);
                }
                return None;
            }
            _ => {
                state.points = vec![at];
                return None;
            }
        },
        _ => {
            let needed = match tool {
                SymbolTool::Triangle | SymbolTool::FilledTriangle => 3,
                _ => 2,
            };
            if state.points.len() + 1 < needed {
                if state.points.last() != Some(&at) {
                    state.points.push(at);
                }
                return None;
            }
            let mut points = state.points.clone();
            points.push(at);
            // A click that would leave nothing to draw is ignored.
            tool.item(&points).filter(|item| item.validate().is_ok())
        }
    };
    let item = finished?;
    state.points.clear();
    state.arc_start = None;
    match doc.apply(|s| rigelspice_core::symbol::edit::add_item(s, item)) {
        Ok(i) => {
            state.selection = rigelspice_core::symbol::edit::Selection {
                items: [i].into(),
                ..Default::default()
            };
            None
        }
        Err(e) => Some(e.to_string()),
    }
}

/// The width of the panel: no wider than its row of tools.
pub fn panel_width(style: &egui::Style) -> f32 {
    component_bar::width_of_columns(style, COLUMNS)
}

/// Shows the panel.
pub fn show(ui: &mut Ui, state: &mut EditorState, doc: &SymbolDocument) {
    egui::Frame::new()
        .inner_margin(egui::Margin {
            left: 5,
            top: 5,
            ..egui::Margin::ZERO
        })
        .show(ui, |ui| {
            ui.heading("Symbol tools");
            ui.separator();
            egui::ScrollArea::vertical()
                .auto_shrink([false, false])
                .show(ui, |ui| {
                    ui.spacing_mut().item_spacing = vec2(GAP, GAP);
                    for row in SymbolTool::ALL.chunks(usize::from(COLUMNS)) {
                        ui.horizontal(|ui| {
                            for &tool in row {
                                button(ui, state, tool);
                            }
                        });
                    }
                    ui.add_space(GAP);
                    if ui.button("Symbol properties…").clicked() {
                        state.dialog = Some(EditorDialog::properties(&doc.symbol));
                    }
                });
        });
}

fn button(ui: &mut Ui, state: &mut EditorState, tool: SymbolTool) {
    let (rect, response) = ui.allocate_exact_size(vec2(BUTTON_SIZE, BUTTON_SIZE), Sense::click());
    if response.clicked() {
        state.choose(tool);
    }
    let selected = state.tool == tool;
    response
        .widget_info(|| WidgetInfo::selected(Role::Button, ui.is_enabled(), selected, tool.name()));
    if ui.is_rect_visible(rect) {
        let visuals = ui.style().interact_selectable(&response, selected);
        ui.painter().rect(
            rect,
            visuals.corner_radius,
            visuals.weak_bg_fill,
            visuals.bg_stroke,
            StrokeKind::Inside,
        );
        icons::symbol_tool(ui.painter(), rect, tool, visuals.fg_stroke.color);
    }
    response.on_hover_text(tool.name());
}
