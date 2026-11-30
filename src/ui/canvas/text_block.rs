//! In-canvas editing of text blocks (FR-022).

use eframe::egui::{self, Key, Rect, Ui};
use rigelspice_core::document::Document;
use rigelspice_core::schematic::TextBlockId;
use rigelspice_core::schematic::edit::set_text;

use super::interaction::CanvasState;
use super::symbols::{text_block_editor_font, text_block_size};
use super::{grid_rect, gv};

/// A text block being edited.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct TextEditState {
    /// The block.
    pub id: TextBlockId,
    /// Text being edited.
    pub buffer: String,
    focused_once: bool,
}

impl TextEditState {
    /// Starts editing `id` with its current text.
    pub fn new(id: TextBlockId, text: &str) -> Self {
        Self {
            id,
            buffer: text.to_owned(),
            focused_once: false,
        }
    }
}

/// Shows the editor over the block. The edit is committed as one undo step when focus leaves
/// the editor or Esc is pressed. Tab indents.
pub fn show_editor(ui: &mut Ui, state: &mut CanvasState, doc: &mut Document, canvas: Rect) {
    let Some(edit) = state.text_edit.as_mut() else {
        return;
    };
    let Some(block) = doc.schematic.text_blocks.iter().find(|t| t.id == edit.id) else {
        state.text_edit = None;
        return;
    };
    let mut preview = block.clone();
    preview.text = edit.buffer.clone();
    let size = text_block_size(&preview);
    let rect = grid_rect(
        &state.view,
        canvas,
        gv(block.position),
        gv(block.position) + size,
    )
    .expand(4.0);
    let font = text_block_editor_font(&state.view);
    let response = ui.put(
        rect,
        egui::TextEdit::multiline(&mut edit.buffer)
            .font(font)
            .desired_width(rect.width())
            // Otherwise Tab would move the keyboard to the next widget and end the edit.
            .lock_focus(true)
            .id(egui::Id::unique(("text_block_editor", edit.id.0))),
    );
    if !edit.focused_once {
        response.request_focus();
        edit.focused_once = true;
        return;
    }
    let escape = ui.input(|i| i.key_pressed(Key::Escape));
    if response.lost_focus() || escape {
        let id = edit.id;
        let text = edit.buffer.clone();
        state.text_edit = None;
        doc.apply(|s| set_text(s, id, text));
    }
}
