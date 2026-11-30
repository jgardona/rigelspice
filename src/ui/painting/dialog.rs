//! The properties dialogs of paintings (contracts/ui.md of feature 007), after the dialogs of
//! Qucs-S (`paintings/filldialog.cpp`, `arrowdialog.cpp`, `graphictextdialog.cpp` and
//! `imagepainting.cpp`), with an alpha setting for every color and an opacity for images.

use std::ops::RangeInclusive;
use std::path::Path;

use eframe::egui::{
    self, Color32, CornerRadius, DragValue, Id, Key, Popup, Rect, Sense, Slider, Ui, Vec2,
    color_picker::color_edit_button_srgb, vec2,
};
use rigelspice_core::document::Document;
use rigelspice_core::geometry::Orientation;
use rigelspice_core::painting::hit::bounds;
use rigelspice_core::painting::{
    Alpha, Angle, Area, FillPattern, HeadSize, HeadStyle, Ink, InkColor, LineStyle, LineWidth,
    MAX_IMAGE_SIDE, PaintPoint, PaintingError, PaintingId, Picture, Shape, Stroke, TextSize,
    UNITS_PER_GRID,
};
use rigelspice_core::schematic::Schematic;
use rigelspice_core::schematic::edit::{add_painting, set_painting};

use super::{FontMetrics, PaintingCache, picture, turned};
use crate::platform::file_dialogs::FileDialogs;
use crate::ui::canvas::View;
use crate::ui::canvas::symbols::Palette;
use crate::ui::modal::{self, DialogSize};

/// Shown when **OK** is chosen for a text without text.
const EMPTY_TEXT: &str = "The text must not be empty!";
/// Shown when **OK** is chosen for an image without a picture.
const NO_PICTURE: &str = "Choose a picture first.";
/// The side of a new image before a picture is chosen.
const NEW_IMAGE_SIDE: i32 = 100;
/// The width of the content of the dialogs.
const WIDTH: f32 = 480.0;
/// The size of the preview.
const PREVIEW: Vec2 = vec2(WIDTH, 120.0);
/// Free space around the shape in the preview, in points.
const PREVIEW_MARGIN: f32 = 16.0;
/// The most points per drawing unit in the preview, so that a small shape is not enlarged much.
const PREVIEW_SCALE: f32 = 2.0;
/// The side of a square of the preview background.
const SQUARE: f32 = 10.0;
const ERROR: Color32 = Color32::from_rgb(220, 60, 60);

/// The name Qucs-S gives a line style.
fn style_name(style: LineStyle) -> &'static str {
    match style {
        LineStyle::Solid => "solid line",
        LineStyle::Dash => "dash line",
        LineStyle::Dot => "dot line",
        LineStyle::DashDot => "dash dot line",
        LineStyle::DashDotDot => "dash dot dot line",
    }
}

/// The name Qucs-S gives a fill pattern.
fn pattern_name(pattern: FillPattern) -> &'static str {
    match pattern {
        FillPattern::None => "no filling",
        FillPattern::Solid => "solid",
        FillPattern::Dense1 => "dense 1 (densest)",
        FillPattern::Dense2 => "dense 2",
        FillPattern::Dense3 => "dense 3",
        FillPattern::Dense4 => "dense 4",
        FillPattern::Dense5 => "dense 5",
        FillPattern::Dense6 => "dense 6",
        FillPattern::Dense7 => "dense 7 (least dense)",
        FillPattern::Horizontal => "horizontal line",
        FillPattern::Vertical => "vertical line",
        FillPattern::Cross => "crossed lines",
        FillPattern::Backward => "hatched backwards",
        FillPattern::Forward => "hatched forwards",
        FillPattern::DiagonalCross => "diagonal crossed",
    }
}

fn head_name(style: HeadStyle) -> &'static str {
    match style {
        HeadStyle::TwoLines => "two lines",
        HeadStyle::Filled => "filled",
    }
}

/// The title of the dialog of a shape.
fn title(shape: &Shape) -> &'static str {
    match shape {
        Shape::Line { .. } => "Edit Line Properties",
        Shape::Arrow { .. } => "Edit Arrow Properties",
        Shape::Rectangle { .. } => "Edit Rectangle Properties",
        Shape::Ellipse { .. } => "Edit Ellipse Properties",
        Shape::Arc { .. } => "Edit Arc Properties",
        Shape::Text { .. } => "Edit Text Properties",
        Shape::Image { .. } => "Image Properties",
    }
}

/// Editing state of a painting.
#[derive(Debug)]
pub struct PaintingDialog {
    /// The painting being edited; `None` for one that **OK** adds.
    pub id: Option<PaintingId>,
    /// The shape as edited so far.
    pub shape: Shape,
    /// Why **OK** could not apply the shape, or why a picture could not be used.
    error: Option<String>,
    /// The size of the picture of an image as it is, in drawing units.
    natural: Option<(i32, i32)>,
    /// Whether the shape is an image whose picture is still to be chosen. Its picture is then a
    /// stand-in that is never applied.
    missing_picture: bool,
    /// Set once the text field has been given the keyboard.
    focused: bool,
    preview: PaintingCache,
}

/// Result of one frame of the dialog.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum PaintingOutcome {
    /// Still open.
    Open,
    /// Changes applied; close.
    Applied,
    /// A new painting was added; close.
    Added(PaintingId),
    /// Cancelled; close.
    Cancelled,
}

impl PaintingDialog {
    fn with(id: Option<PaintingId>, shape: Shape) -> Self {
        let natural = match &shape {
            Shape::Image { picture, .. } => picture::decode(picture.data())
                .ok()
                .map(|decoded| decoded.natural_size()),
            _ => None,
        };
        Self {
            id,
            shape,
            natural,
            missing_picture: false,
            error: None,
            focused: false,
            preview: PaintingCache::default(),
        }
    }

    /// Opens the dialog of a painting. Returns `None` for an unknown painting.
    pub fn open(s: &Schematic, id: PaintingId) -> Option<Self> {
        let painting = s.paintings.iter().find(|p| p.id == id)?;
        Some(Self::with(Some(id), painting.shape.clone()))
    }

    /// Opens the dialog for a new text at a point.
    pub fn new_text(at: PaintPoint) -> Self {
        Self::with(
            None,
            Shape::Text {
                at,
                text: String::new(),
                ink: Ink::default(),
                size: TextSize::default(),
                angle: Angle::default(),
            },
        )
    }

    /// Opens the dialog for a new image at a point.
    pub fn new_image(at: PaintPoint) -> Option<Self> {
        // One byte stands in until a picture is chosen.
        let picture = Picture::new(vec![0_u8]).ok()?;
        let side = PaintPoint::new(NEW_IMAGE_SIDE, NEW_IMAGE_SIDE);
        let mut dialog = Self::with(
            None,
            Shape::Image {
                area: Area::new(at, at + side),
                picture,
                opacity: Alpha::default(),
                keep_aspect: true,
                orientation: Orientation::default(),
            },
        );
        dialog.missing_picture = true;
        Some(dialog)
    }

    /// Takes the picture file at `path`: it is shown at its own size. A file that cannot be used
    /// changes nothing and its problem is shown.
    pub fn choose_picture(&mut self, path: &Path) {
        let Shape::Image {
            area,
            picture,
            orientation,
            ..
        } = &mut self.shape
        else {
            return;
        };
        match picture::load(path) {
            Ok((chosen, natural)) => {
                *picture = chosen;
                *area = sized(*area, turned(natural, *orientation));
                self.natural = Some(natural);
                self.missing_picture = false;
                self.error = None;
            }
            Err(e) => self.error = Some(e.to_string()),
        }
    }

    /// Applies the edit as one undo step; an unchanged shape records none.
    ///
    /// # Errors
    ///
    /// Returns the [`PaintingError`] of a shape that is not valid; nothing changes then.
    pub fn apply(&self, doc: &mut Document) -> Result<PaintingOutcome, PaintingError> {
        if self.missing_picture {
            return Err(PaintingError::EmptyPicture);
        }
        let shape = self.shape.clone();
        match self.id {
            Some(id) => doc
                .apply(|s| set_painting(s, id, shape))
                .map(|_| PaintingOutcome::Applied),
            None => doc
                .apply(|s| add_painting(s, shape))
                .map(PaintingOutcome::Added),
        }
    }
}

/// `area` with the given size, from the same top-left corner.
fn sized(area: Area, (width, height): (i32, i32)) -> Area {
    Area::new(area.min(), area.min() + PaintPoint::new(width, height))
}

/// The height that goes with `width` in the ratio of the sides `(w, h)`.
fn height_for(width: i32, (w, h): (i32, i32)) -> i32 {
    let height = f64::from(width) * f64::from(h) / f64::from(w.max(1));
    // Conversions from floating point saturate.
    (height.round() as i32).clamp(1, MAX_IMAGE_SIDE)
}

/// The file, size, opacity and ratio of an image.
fn image_rows(ui: &mut Ui, dialog: &mut PaintingDialog, files: &mut dyn FileDialogs) {
    ui.label("Image file");
    ui.horizontal(|ui| {
        if ui.add(modal::button("Browse…")).clicked()
            && let Some(path) = files.pick_image()
        {
            dialog.choose_picture(&path);
        }
        ui.label(if dialog.missing_picture {
            "No image loaded"
        } else {
            "Image embedded in schematic"
        });
    });
    ui.end_row();
    let natural = dialog.natural;
    let Shape::Image {
        area,
        opacity,
        keep_aspect,
        orientation,
        ..
    } = &mut dialog.shape
    else {
        return;
    };
    // Without a readable picture, the ratio is that of the area.
    let ratio = natural.map_or((area.width(), area.height()), |n| turned(n, *orientation));
    let (mut width, mut height) = (area.width(), area.height());
    number_row(ui, "Width", &mut width, 1..=MAX_IMAGE_SIDE);
    let name = ui.label("Height");
    ui.add_enabled(
        !*keep_aspect,
        DragValue::new(&mut height).range(1..=MAX_IMAGE_SIDE),
    )
    .labelled_by(name.id);
    ui.end_row();
    let width_changed = width != area.width();
    let mut percent = opacity.get();
    let name = ui.label("Opacity");
    ui.add(Slider::new(&mut percent, Alpha::MIN..=Alpha::MAX).suffix("%"))
        .labelled_by(name.id);
    ui.end_row();
    *opacity = Alpha::new(percent.into()).unwrap_or(*opacity);
    ui.label("");
    let kept = ui.checkbox(keep_aspect, "Keep aspect ratio").changed();
    ui.end_row();
    if *keep_aspect && (width_changed || kept) {
        height = height_for(width, ratio);
    }
    ui.label("");
    let reset = ui.add_enabled(
        natural.is_some(),
        modal::button("Reset to original dimensions"),
    );
    if reset.clicked() {
        (width, height) = ratio;
    }
    ui.end_row();
    *area = sized(*area, (width, height));
}

/// Takes the color chosen with the color button: a color that differs from the one shown makes the
/// ink a fixed color.
fn choose_color(ink: &mut Ink, shown: [u8; 3], chosen: [u8; 3]) {
    if chosen != shown {
        let [r, g, b] = chosen;
        ink.color = InkColor::Rgb(r, g, b);
    }
}

/// A row with a color button, an alpha slider and, for a color that can follow the theme, the
/// **Default color** check box.
fn color_row(ui: &mut Ui, label: &str, ink: &mut Ink, theme: [u8; 3], follows_theme: bool) {
    let name = ui.label(label);
    ui.horizontal(|ui| {
        let shown = match ink.color {
            InkColor::Theme => theme,
            InkColor::Rgb(r, g, b) => [r, g, b],
        };
        let mut chosen = shown;
        color_edit_button_srgb(ui, &mut chosen).labelled_by(name.id);
        choose_color(ink, shown, chosen);
        let mut percent = ink.alpha.get();
        ui.add(
            Slider::new(&mut percent, Alpha::MIN..=Alpha::MAX)
                .suffix("%")
                .text("Alpha"),
        );
        ink.alpha = Alpha::new(percent.into()).unwrap_or(ink.alpha);
        if follows_theme {
            let mut default = ink.color == InkColor::Theme;
            if ui.checkbox(&mut default, "Default color").changed() {
                let [r, g, b] = theme;
                ink.color = if default {
                    InkColor::Theme
                } else {
                    InkColor::Rgb(r, g, b)
                };
            }
        }
    });
    ui.end_row();
}

/// A row with a number in a range.
fn number_row<T: egui::emath::Numeric>(
    ui: &mut Ui,
    label: &str,
    value: &mut T,
    range: RangeInclusive<T>,
) {
    let name = ui.label(label);
    ui.add(DragValue::new(value).range(range))
        .labelled_by(name.id);
    ui.end_row();
}

/// A row with a choice from a list.
fn choice_row<T: Copy + PartialEq>(
    ui: &mut Ui,
    label: &str,
    value: &mut T,
    all: &[T],
    name_of: fn(T) -> &'static str,
) {
    let name = ui.label(label);
    egui::ComboBox::from_id_salt(label)
        .selected_text(name_of(*value))
        .show_ui(ui, |ui| {
            for &option in all {
                ui.selectable_value(value, option, name_of(option));
            }
        })
        .response
        .labelled_by(name.id);
    ui.end_row();
}

/// The line width, color and style of a shape.
fn line_rows(ui: &mut Ui, stroke: &mut Stroke, theme: [u8; 3]) {
    let mut width = stroke.width.get();
    number_row(ui, "Line Width", &mut width, 0..=LineWidth::MAX);
    stroke.width = LineWidth::new(width.into()).unwrap_or(stroke.width);
    color_row(ui, "Line Color", &mut stroke.ink, theme, true);
    choice_row(
        ui,
        "Line Style",
        &mut stroke.style,
        &LineStyle::ALL,
        style_name,
    );
}

/// The text and its color, size and rotation.
fn text_rows(
    ui: &mut Ui,
    text: &mut String,
    ink: &mut Ink,
    size: &mut TextSize,
    angle: &mut Angle,
    theme: [u8; 3],
    focused: &mut bool,
) {
    let name = ui.label("Text");
    let field = ui
        .add(
            egui::TextEdit::multiline(text)
                .desired_rows(4)
                .desired_width(f32::INFINITY),
        )
        .labelled_by(name.id);
    // Asked until it holds: a dialog takes no focus while it is first being measured.
    if !*focused {
        if field.has_focus() && field.enabled() {
            *focused = true;
        } else {
            field.request_focus();
        }
    }
    ui.end_row();
    color_row(ui, "Text Color", ink, theme, true);
    let mut points = size.get();
    number_row(ui, "Text Size", &mut points, TextSize::MIN..=TextSize::MAX);
    *size = TextSize::new(points.into()).unwrap_or(*size);
    let mut degrees = angle.get();
    number_row(ui, "Rotation Angle", &mut degrees, 0..=Angle::MAX);
    *angle = Angle::new(degrees.into()).unwrap_or(*angle);
}

fn rows(ui: &mut Ui, shape: &mut Shape, theme: [u8; 3], focused: &mut bool) {
    match shape {
        Shape::Line { stroke, .. } | Shape::Arc { stroke, .. } => line_rows(ui, stroke, theme),
        Shape::Arrow {
            stroke,
            head_length,
            head_width,
            head_style,
            ..
        } => {
            for (label, size) in [("Head Length", head_length), ("Head Width", head_width)] {
                let mut value = size.get();
                number_row(ui, label, &mut value, 0..=HeadSize::MAX);
                *size = HeadSize::new(value.into()).unwrap_or(*size);
            }
            line_rows(ui, stroke, theme);
            choice_row(
                ui,
                "Arrow head",
                head_style,
                &[HeadStyle::TwoLines, HeadStyle::Filled],
                head_name,
            );
        }
        Shape::Rectangle { stroke, fill, .. } | Shape::Ellipse { stroke, fill, .. } => {
            line_rows(ui, stroke, theme);
            ui.label("");
            ui.checkbox(&mut fill.enabled, "enable filling");
            ui.end_row();
            // The rest of the grid describes the filling.
            if !fill.enabled {
                ui.disable();
            }
            color_row(ui, "Fill Color", &mut fill.ink, theme, false);
            choice_row(
                ui,
                "Fill Style",
                &mut fill.pattern,
                &FillPattern::ALL,
                pattern_name,
            );
        }
        Shape::Text {
            text,
            ink,
            size,
            angle,
            ..
        } => text_rows(ui, text, ink, size, angle, theme, focused),
        Shape::Image { .. } => {}
    }
}

/// Shows the shape as the canvas draws it, over squares that make transparency visible. Without
/// a shape, only the squares are shown.
fn preview(ui: &mut Ui, shape: Option<&Shape>, cache: &mut PaintingCache, palette: &Palette) {
    let size = vec2(ui.available_width().min(PREVIEW.x), PREVIEW.y);
    let (rect, _) = ui.allocate_exact_size(size, Sense::hover());
    let painter = ui.painter_at(rect);
    painter.rect_filled(rect, CornerRadius::ZERO, palette.background);
    let other = palette.background.lerp_to_gamma(palette.grid, 0.6);
    let squares = (rect.size() / SQUARE).ceil();
    // The preview holds a few dozen squares.
    for row in 0..squares.y as u16 {
        for column in (0..squares.x as u16).filter(|c| (c + row) % 2 == 0) {
            let min = rect.min + vec2(f32::from(column), f32::from(row)) * SQUARE;
            let square = Rect::from_min_size(min, Vec2::splat(SQUARE)).intersect(rect);
            painter.rect_filled(square, CornerRadius::ZERO, other);
        }
    }
    let Some(shape) = shape else {
        return;
    };
    let metrics = FontMetrics::new(ui.ctx());
    let b = bounds(shape, &metrics);
    let extent = vec2(b.max.0 - b.min.0, b.max.1 - b.min.1).max(vec2(1.0, 1.0));
    let room = rect.size() - Vec2::splat(2.0 * PREVIEW_MARGIN);
    let scale = (room / extent).min_elem().clamp(0.01, PREVIEW_SCALE);
    let middle = vec2(b.min.0 + b.max.0, b.min.1 + b.max.1) / 2.0;
    let view = View {
        zoom: scale * UNITS_PER_GRID as f32,
        offset: rect.size() / 2.0 - middle * scale,
    };
    super::draw(
        &painter,
        cache,
        view,
        rect,
        [(PaintingId(0), shape)],
        palette.text,
    );
}

/// What the dialog works on during a frame.
struct Frame<'a> {
    dialog: &'a mut PaintingDialog,
    outcome: PaintingOutcome,
    files: &'a mut dyn FileDialogs,
}

/// Shows the dialog.
pub fn show(
    ctx: &egui::Context,
    dialog: &mut PaintingDialog,
    doc: &mut Document,
    palette: &Palette,
    files: &mut dyn FileDialogs,
) -> PaintingOutcome {
    let title = title(&dialog.shape);
    // An open list or color picker takes `Esc` for itself.
    let popup_open = Popup::is_any_open(ctx);
    let theme = [palette.text.r(), palette.text.g(), palette.text.b()];
    let body = |ui: &mut Ui, frame: &mut Frame<'_>| {
        let dialog = &mut *frame.dialog;
        let shown = (!dialog.missing_picture).then_some(&dialog.shape);
        preview(ui, shown, &mut dialog.preview, palette);
        if matches!(dialog.shape, Shape::Text { .. }) {
            ui.label(r"Use LaTeX style for special characters, e.g. \tau");
            ui.label("Use _{..} and ^{..} for sub- and super-positions.");
        }
        egui::Grid::new("painting_grid")
            .num_columns(2)
            .spacing([12.0, 6.0])
            .show(ui, |ui| {
                if matches!(dialog.shape, Shape::Image { .. }) {
                    image_rows(ui, dialog, frame.files);
                } else {
                    rows(ui, &mut dialog.shape, theme, &mut dialog.focused);
                }
            });
        if let Some(error) = &dialog.error {
            ui.colored_label(ERROR, error);
        }
    };
    let actions = |ui: &mut Ui, frame: &mut Frame<'_>| {
        if modal::primary_button(ui, true, "OK").clicked() {
            frame.outcome = PaintingOutcome::Applied;
        }
        if ui.add(modal::button("Cancel")).clicked() {
            frame.outcome = PaintingOutcome::Cancelled;
        }
    };
    let mut frame = Frame {
        dialog,
        outcome: PaintingOutcome::Open,
        files,
    };
    modal::show(
        ctx,
        Id::unique("painting_dialog"),
        title,
        DialogSize::Short { width: WIDTH },
        &mut frame,
        body,
        actions,
    );
    let Frame {
        dialog,
        mut outcome,
        ..
    } = frame;
    if !popup_open && ctx.input(|i| i.key_pressed(Key::Escape)) {
        outcome = PaintingOutcome::Cancelled;
    }
    if outcome == PaintingOutcome::Applied {
        outcome = dialog.apply(doc).unwrap_or_else(|error| {
            dialog.error = Some(match error {
                PaintingError::EmptyText => EMPTY_TEXT.to_owned(),
                PaintingError::EmptyPicture => NO_PICTURE.to_owned(),
                other => other.to_string(),
            });
            PaintingOutcome::Open
        });
    }
    outcome
}

#[cfg(test)]
mod tests {
    use super::*;
    use rigelspice_core::painting::{Area, Fill, PaintPoint};
    use rigelspice_core::schematic::edit::add_painting;

    fn rectangle() -> Shape {
        Shape::Rectangle {
            area: Area::new(PaintPoint::new(0, 0), PaintPoint::new(100, 50)),
            stroke: Stroke::default(),
            fill: Fill::default(),
        }
    }

    #[test]
    fn choosing_a_color_leaves_the_default() {
        let mut ink = Ink::default();
        choose_color(&mut ink, [1, 2, 3], [1, 2, 3]);
        assert_eq!(ink.color, InkColor::Theme, "nothing chosen");
        choose_color(&mut ink, [1, 2, 3], [9, 8, 7]);
        assert_eq!(ink.color, InkColor::Rgb(9, 8, 7));
    }

    #[test]
    fn apply_is_one_undo_step_and_none_without_a_change() {
        let mut doc = Document::new();
        let id = doc
            .apply(|s| add_painting(s, rectangle()))
            .expect("a valid shape");
        let mut doc = Document::from_loaded(doc.schematic, None);
        let mut dialog = PaintingDialog::open(&doc.schematic, id).expect("a dialog");
        assert_eq!(dialog.apply(&mut doc), Ok(PaintingOutcome::Applied));
        assert!(!doc.can_undo());
        if let Shape::Rectangle { fill, .. } = &mut dialog.shape {
            fill.enabled = true;
        }
        assert_eq!(dialog.apply(&mut doc), Ok(PaintingOutcome::Applied));
        assert!(doc.undo());
        assert_eq!(doc.schematic.paintings[0].shape, rectangle());
        assert!(!doc.can_undo());
    }

    #[test]
    fn a_new_text_is_added_once_it_has_text() {
        let mut doc = Document::new();
        let mut dialog = PaintingDialog::new_text(PaintPoint::new(10, 20));
        assert_eq!(dialog.apply(&mut doc), Err(PaintingError::EmptyText));
        assert!(!doc.can_undo());
        if let Shape::Text { text, .. } = &mut dialog.shape {
            *text = "note".to_owned();
        }
        let Ok(PaintingOutcome::Added(id)) = dialog.apply(&mut doc) else {
            panic!("added");
        };
        assert_eq!(doc.schematic.paintings[0].id, id);
        assert!(doc.undo());
        assert!(doc.schematic.paintings.is_empty());
    }

    #[test]
    fn the_names_are_distinct() {
        let patterns: std::collections::HashSet<_> =
            FillPattern::ALL.into_iter().map(pattern_name).collect();
        assert_eq!(patterns.len(), FillPattern::ALL.len());
        let styles: std::collections::HashSet<_> =
            LineStyle::ALL.into_iter().map(style_name).collect();
        assert_eq!(styles.len(), LineStyle::ALL.len());
        assert!(PaintingDialog::open(&Schematic::default(), PaintingId(1)).is_none());
    }
}
