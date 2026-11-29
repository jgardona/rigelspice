//! The text of paintings: its notation laid out with the fonts of the application, turned about
//! its anchor (research R7 of feature 007).

use std::sync::Arc;

use eframe::egui::emath::TSTransform;
use eframe::egui::epaint::TextShape;
use eframe::egui::{self, Color32, FontId, Galley, Painter, Pos2, Vec2, vec2};
use rigelspice_core::painting::hit::TextMetrics;
use rigelspice_core::painting::richtext::{self, RunKind};
use rigelspice_core::painting::{Angle, TextSize};

/// The largest font that glyphs are rendered with, in points; larger text is scaled up from it,
/// so that the glyph atlas stays small.
const LARGEST_FONT: f32 = 96.0;
/// The size of subscripts and superscripts, relative to the text.
const SMALL: f32 = 0.8;
/// How far a subscript lies below the line, relative to its own size.
const SUBSCRIPT_DROP: f32 = 0.6;
/// How far a superscript lies above the line, relative to its own size.
const SUPERSCRIPT_RISE: f32 = 0.3;

/// The height in drawing units of a line of text: a size of n points is n × 4/3 units, as Qt
/// shows it at 96 dots per inch.
fn height(size: TextSize) -> f32 {
    f32::from(size.get()) * 4.0 / 3.0
}

/// A text laid out from its top-left corner.
pub struct Layout {
    /// The runs and their top-left corners.
    pieces: Vec<(Vec2, Arc<Galley>)>,
    /// The size of the whole text.
    pub size: Vec2,
}

/// Lays out `text`, in the notation of Qucs-S, with a font of `font` points, as `misc.cpp` of
/// Qucs-S places the runs.
pub fn layout(ctx: &egui::Context, text: &str, font: f32) -> Layout {
    let galley = |text: String, size: f32| {
        ctx.fonts_mut(|fonts| {
            fonts.layout_no_wrap(text, FontId::proportional(size), Color32::PLACEHOLDER)
        })
    };
    // An empty line is as high as any other.
    let line_height = galley(" ".to_owned(), font).size().y;
    let small = font * SMALL;
    let mut pieces = Vec::new();
    let mut size = Vec2::ZERO;
    let mut top = 0.0;
    let mut highest = 0.0_f32;
    for line in richtext::parse(&richtext::expand(text)) {
        let mut left = 0.0;
        let mut bottom = top + line_height;
        for run in line {
            let (run_font, drop) = match run.kind {
                RunKind::Normal => (font, 0.0),
                RunKind::Subscript => (small, SUBSCRIPT_DROP * small),
                RunKind::Superscript => (small, -SUPERSCRIPT_RISE * small),
            };
            let laid = galley(run.text, run_font);
            let at = vec2(left, top + drop);
            left += laid.size().x;
            bottom = bottom.max(at.y + laid.size().y);
            highest = highest.min(at.y);
            pieces.push((at, laid));
        }
        size.x = size.x.max(left);
        top = bottom;
    }
    // A superscript on the first line rises above the anchor; everything moves down by that much.
    for (at, _) in &mut pieces {
        at.y -= highest;
    }
    size.y = top - highest;
    Layout { pieces, size }
}

/// Draws a text whose anchor is at the screen position `at`, turned counterclockwise by `angle`,
/// with `points_per_unit` points for each drawing unit.
#[allow(clippy::too_many_arguments)] // reason: the parts of one text painting and its place.
pub fn draw(
    painter: &Painter,
    at: Pos2,
    points_per_unit: f32,
    text: &str,
    size: TextSize,
    angle: Angle,
    color: Color32,
) {
    let wanted = height(size) * points_per_unit;
    if wanted <= 0.0 {
        return;
    }
    let font = wanted.min(LARGEST_FONT);
    let scale = wanted / font;
    // Counterclockwise on screen, where y grows downwards, is a negative angle for egui.
    let turn = -f32::from(angle.get()).to_radians();
    let rotation = egui::emath::Rot2::from_angle(turn);
    for (offset, galley) in layout(painter.ctx(), text, font).pieces {
        let mut shape = TextShape::new(Pos2::ZERO, galley, color);
        shape.angle = turn;
        // Scaled about its own corner, then moved to its place.
        shape.transform(TSTransform::new(
            (at + rotation * (offset * scale)).to_vec2(),
            scale,
        ));
        painter.add(shape);
    }
}

/// Measures texts with the fonts of the application.
pub struct FontMetrics<'a> {
    ctx: &'a egui::Context,
}

impl<'a> FontMetrics<'a> {
    /// Measures with the fonts of `ctx`, which must have drawn a frame.
    pub fn new(ctx: &'a egui::Context) -> Self {
        Self { ctx }
    }
}

impl TextMetrics for FontMetrics<'_> {
    fn text_size(&self, text: &str, size: TextSize) -> (f32, f32) {
        // Laid out with a font of the height in units, one point is one unit.
        let size = layout(self.ctx, text, height(size)).size;
        (size.x, size.y)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::ui::theme;
    use rigelspice_core::painting::richtext::SPECIAL_CHARACTERS;

    #[test]
    fn longer_larger_and_more_lines_measure_more() {
        egui::__run_test_ui(|ui| {
            let metrics = FontMetrics::new(ui.ctx());
            let size = |text: &str, points| {
                metrics.text_size(text, TextSize::new(points).unwrap_or_default())
            };
            let (w, h) = size("abc", 12);
            assert!(w > 0.0 && h >= 12.0, "{w} {h}");
            assert!(size("abcabc", 12).0 > w);
            let (large_w, large_h) = size("abc", 24);
            assert!(large_w > w && large_h > h);
            assert!(size("abc\nabc", 12).1 >= 2.0 * h * 0.9);
            assert!(size("abc\n", 12).1 > h, "an empty line counts");
        });
    }

    #[test]
    fn the_notation_changes_the_layout() {
        egui::__run_test_ui(|ui| {
            let size = |text| layout(ui.ctx(), text, 20.0).size;
            // The name is one character.
            assert!(size(r"\tau").x < size("tau").x);
            // Smaller, and reaching lower or higher than the line.
            assert!(size("a_{bbbb}").x < size("abbbb").x);
            assert!(size("a_b").y > size("ab").y);
            assert!(size("a^b").y > size("ab").y);
            assert!(
                layout(ui.ctx(), "a^b", 20.0)
                    .pieces
                    .iter()
                    .all(|(at, _)| at.y >= 0.0)
            );
        });
    }

    #[test]
    fn the_application_fonts_show_every_special_character() {
        let ctx = egui::Context::default();
        ctx.set_fonts(theme::font_definitions());
        // The fonts are loaded by the first frame.
        let mut output = ctx.run_ui(egui::RawInput::default(), |_| {});
        // No renderer takes the textures.
        output.textures_delta.clear();
        let font = FontId::proportional(14.0);
        let missing: Vec<&str> = SPECIAL_CHARACTERS
            .iter()
            .filter(|&&(_, c)| !ctx.fonts_mut(|fonts| fonts.has_glyph(&font, c)))
            .map(|&(name, _)| name)
            .collect();
        assert!(missing.is_empty(), "no glyph for {missing:?}");
    }
}
