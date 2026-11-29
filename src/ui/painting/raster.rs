//! Painted shapes as pixels (research R4 and R5 of feature 007).
//!
//! A shape is drawn as two layers: its fill, then its line. The line layer is drawn opaque on a
//! surface of its own and composited once, so that a transparent line has the same opacity
//! everywhere, also where its parts cross or meet. The result is premultiplied RGBA, which needs
//! no graphics adapter, so tests can check it pixel by pixel.

use resvg::tiny_skia::{
    Color, FillRule, FilterQuality, LineCap, LineJoin, Paint, Path, PathBuilder, Pattern, Pixmap,
    Rect, SpreadMode, Stroke as Pen, StrokeDash, Transform,
};
use rigelspice_core::painting::geometry::{arrow_wings, flatten_arc};
use rigelspice_core::painting::hit::frame_points;
use rigelspice_core::painting::{
    Alpha, Area, Fill, FillPattern, HeadStyle, Ink, InkColor, Shape, Stroke,
};

use super::patterns::{self, TILE};

/// Where and how large shapes are drawn.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Placement {
    /// Pixels per drawing unit.
    pub scale: f32,
    /// Pixel position of the drawing unit (0, 0).
    pub origin: (f32, f32),
    /// Pixels per point, the least width of a line.
    pub pixels_per_point: f32,
}

impl Placement {
    fn pixel(self, p: (f32, f32)) -> (f32, f32) {
        (
            self.origin.0 + p.0 * self.scale,
            self.origin.1 + p.1 * self.scale,
        )
    }

    /// The width of a line in whole pixels.
    fn line_width(self, stroke: Stroke) -> f32 {
        (f32::from(stroke.width.get()) * self.scale)
            .max(self.pixels_per_point)
            .round()
            .max(1.0)
    }
}

/// A rectangle of whole pixels.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct PixelRect {
    /// Left edge.
    pub x: i32,
    /// Top edge.
    pub y: i32,
    /// Width, above 0.
    pub width: u32,
    /// Height, above 0.
    pub height: u32,
}

impl PixelRect {
    /// The pixels from `left` and `top` up to, but without, `right` and `bottom`; `None` when
    /// there are none.
    pub fn between(left: i32, top: i32, right: i32, bottom: i32) -> Option<Self> {
        let width = u32::try_from(right.saturating_sub(left)).ok()?;
        let height = u32::try_from(bottom.saturating_sub(top)).ok()?;
        (width > 0 && height > 0).then_some(Self {
            x: left,
            y: top,
            width,
            height,
        })
    }

    fn right(self) -> i32 {
        self.x.saturating_add_unsigned(self.width)
    }

    fn bottom(self) -> i32 {
        self.y.saturating_add_unsigned(self.height)
    }

    /// The pixels in both rectangles.
    pub fn intersect(self, other: Self) -> Option<Self> {
        Self::between(
            self.x.max(other.x),
            self.y.max(other.y),
            self.right().min(other.right()),
            self.bottom().min(other.bottom()),
        )
    }
}

/// A drawn shape: premultiplied pixels and where their top-left corner goes.
#[derive(Debug)]
pub struct Raster {
    /// Left edge in pixels.
    pub x: i32,
    /// Top edge in pixels.
    pub y: i32,
    /// The pixels.
    pub pixmap: Pixmap,
}

/// The line of a shape drawn here; `None` for the kinds that are not.
fn line_of(shape: &Shape) -> Option<Stroke> {
    match shape {
        Shape::Line { stroke, .. }
        | Shape::Arrow { stroke, .. }
        | Shape::Rectangle { stroke, .. }
        | Shape::Ellipse { stroke, .. }
        | Shape::Arc { stroke, .. } => Some(*stroke),
        Shape::Text { .. } | Shape::Image { .. } => None,
    }
}

/// The pixels that drawing a shape can touch; `None` for the kinds that are not drawn here.
pub fn extent(shape: &Shape, placement: Placement) -> Option<PixelRect> {
    let stroke = line_of(shape)?;
    // A square cap reaches less than a line width beyond an end.
    let margin = placement.line_width(stroke) + 2.0;
    let mut low = (f32::INFINITY, f32::INFINITY);
    let mut high = (f32::NEG_INFINITY, f32::NEG_INFINITY);
    for corner in frame_points(shape) {
        let (x, y) = placement.pixel(corner);
        low = (low.0.min(x), low.1.min(y));
        high = (high.0.max(x), high.1.max(y));
    }
    // Conversions from floating point saturate.
    PixelRect::between(
        (low.0 - margin).floor() as i32,
        (low.1 - margin).floor() as i32,
        (high.0 + margin).ceil() as i32,
        (high.1 + margin).ceil() as i32,
    )
}

/// Maps drawing units to the pixels of one raster, putting lines on whole pixels so that they are
/// sharp.
struct Mapping {
    placement: Placement,
    /// Whether the line width is an odd number of pixels, so that its middle is a pixel center.
    odd: bool,
    left: f32,
    top: f32,
}

impl Mapping {
    fn snap(&self, v: f32) -> f32 {
        if self.odd { v.floor() + 0.5 } else { v.round() }
    }

    fn point(&self, p: (f32, f32)) -> (f32, f32) {
        let (x, y) = self.placement.pixel(p);
        (self.snap(x) - self.left, self.snap(y) - self.top)
    }

    /// A point of a curve, which is not put on a pixel.
    fn exact(&self, p: (f32, f32)) -> (f32, f32) {
        let (x, y) = self.placement.pixel(p);
        (x - self.left, y - self.top)
    }

    /// An arc as a polyline; its points are on a curve, so they are not put on pixels.
    fn arc(&self, area: Area, start: i32, span: i32) -> Option<Path> {
        let points: Vec<_> = flatten_arc(area, start, span)
            .into_iter()
            .map(|p| self.exact(p))
            .collect();
        self.polyline(&points, false)
    }

    fn polyline(&self, points: &[(f32, f32)], closed: bool) -> Option<Path> {
        let mut builder = PathBuilder::new();
        let (first, rest) = points.split_first()?;
        builder.move_to(first.0, first.1);
        for p in rest {
            builder.line_to(p.0, p.1);
        }
        if closed {
            builder.close();
        }
        builder.finish()
    }

    fn rectangle(&self, area: Area) -> Option<Path> {
        let (min, max) = (
            self.point(area.min().to_f32()),
            self.point(area.max().to_f32()),
        );
        self.polyline(&[min, (max.0, min.1), max, (min.0, max.1)], true)
    }

    fn ellipse(&self, area: Area) -> Option<Path> {
        let (min, max) = (
            self.point(area.min().to_f32()),
            self.point(area.max().to_f32()),
        );
        match Rect::from_ltrb(min.0, min.1, max.0, max.1) {
            Some(oval) if oval.width() > 0.0 && oval.height() > 0.0 => {
                let mut builder = PathBuilder::new();
                builder.push_oval(oval);
                builder.finish()
            }
            // An ellipse without width or height is a line.
            _ => self.polyline(&[min, max], false),
        }
    }
}

/// The red, green, blue and alpha bytes of an ink.
fn color(ink: Ink, theme: [u8; 3], alpha: Alpha) -> Color {
    let [r, g, b] = match ink.color {
        InkColor::Theme => theme,
        InkColor::Rgb(r, g, b) => [r, g, b],
    };
    Color::from_rgba8(r, g, b, byte(alpha))
}

/// 0 to 100 percent as 0 to 255, rounded.
pub(super) fn byte(alpha: Alpha) -> u8 {
    // At most 255 for 100 percent.
    ((u16::from(alpha.get()) * 255 + 50) / 100) as u8
}

fn paint(color: Color) -> Paint<'static> {
    let mut paint = Paint::default();
    paint.set_color(color);
    paint.anti_alias = true;
    paint
}

/// The tile of a patterned fill in the pixels of the screen.
fn tile(pattern: FillPattern, color: Color, pixels_per_point: f32) -> Option<Pixmap> {
    // Conversions from floating point saturate.
    let side = ((TILE as f32 * pixels_per_point).round() as u32).max(TILE as u32);
    let mut pixmap = Pixmap::new(side, side)?;
    let painted = color.premultiply().to_color_u8();
    let cell = |pixel: u32| (pixel as usize * TILE) / side as usize;
    for (i, pixel) in (0..).zip(pixmap.pixels_mut()) {
        if patterns::cell(pattern, cell(i % side), cell(i / side)) {
            *pixel = painted;
        }
    }
    Some(pixmap)
}

/// Fills a closed path in one pass, so that no part of a pattern is painted twice. A pattern
/// starts at `anchor`, a corner of the shape, so that it moves with it.
fn fill_area(
    pixmap: &mut Pixmap,
    path: &Path,
    fill: Fill,
    theme: [u8; 3],
    anchor: (f32, f32),
    pixels_per_point: f32,
) {
    if !fill.covers() || fill.ink.alpha.get() == 0 {
        return;
    }
    let color = color(fill.ink, theme, fill.ink.alpha);
    let tile = match fill.pattern {
        FillPattern::Solid => None,
        pattern => match tile(pattern, color, pixels_per_point) {
            Some(tile) => Some(tile),
            None => return,
        },
    };
    let mut paint = paint(color);
    if let Some(tile) = &tile {
        paint.shader = Pattern::new(
            tile.as_ref(),
            SpreadMode::Repeat,
            FilterQuality::Nearest,
            1.0,
            Transform::from_translate(anchor.0.floor(), anchor.1.floor()),
        );
    }
    pixmap.fill_path(path, &paint, FillRule::Winding, Transform::identity(), None);
}

/// Composites a layer over `pixmap` with a further alpha, from 0 to 255. Most of a line layer is
/// empty, and empty pixels are skipped.
fn composite(pixmap: &mut Pixmap, layer: &Pixmap, alpha: u8) {
    // The nearest integer to a product of two bytes divided by 255.
    let scaled = |a: u8, b: u8| ((u32::from(a) * u32::from(b) + 127) / 255) as u8;
    // Both hold whole pixels of four bytes.
    let (below, _) = pixmap.data_mut().as_chunks_mut::<4>();
    let (above, _) = layer.data().as_chunks::<4>();
    for (below, above) in below.iter_mut().zip(above) {
        if above[3] == 0 {
            continue;
        }
        let through = 255 - scaled(above[3], alpha);
        // Premultiplied channels stay within the alpha, so the sums stay within a byte.
        for (b, &a) in below.iter_mut().zip(above) {
            *b = scaled(a, alpha).saturating_add(scaled(*b, through));
        }
    }
}

/// How the parts of a line may lie over each other.
#[derive(Clone, Copy, PartialEq, Eq)]
enum Parts {
    /// One path wider than a pixel: the rasterizer paints each of its pixels once.
    One,
    /// Several paths, or a hairline, which is drawn segment by segment.
    Overlapping,
}

/// Draws a line with one opacity everywhere. Parts that may overlap are drawn opaque on a layer of
/// their own, which is then composited once with the opacity of the line.
fn line_layer(
    pixmap: &mut Pixmap,
    stroke: Stroke,
    theme: [u8; 3],
    parts: Parts,
    draw: impl FnOnce(&mut Pixmap, &Paint<'_>),
) -> Option<()> {
    let alpha = stroke.ink.alpha;
    if alpha.get() == 0 {
        return Some(());
    }
    if parts == Parts::One {
        draw(pixmap, &paint(color(stroke.ink, theme, alpha)));
        return Some(());
    }
    let mut layer = Pixmap::new(pixmap.width(), pixmap.height())?;
    draw(
        &mut layer,
        &paint(color(stroke.ink, theme, Alpha::default())),
    );
    composite(pixmap, &layer, byte(alpha));
    Some(())
}

/// Draws the part of a shape that lies in `clip`. Returns `None` when nothing of it does, and for
/// texts and images.
pub fn rasterize(
    shape: &Shape,
    theme: [u8; 3],
    placement: Placement,
    clip: PixelRect,
) -> Option<Raster> {
    let stroke = line_of(shape)?;
    let visible = extent(shape, placement)?.intersect(clip)?;
    let mut pixmap = Pixmap::new(visible.width, visible.height)?;
    let width = placement.line_width(stroke);
    let map = Mapping {
        placement,
        odd: width % 2.0 >= 1.0,
        left: visible.x as f32,
        top: visible.y as f32,
    };
    let dash = patterns::dashes(stroke.style)
        .and_then(|d| StrokeDash::new(d.iter().map(|length| length * width).collect(), 0.0));
    let pen = |join| Pen {
        width,
        line_cap: LineCap::Square,
        line_join: join,
        dash: dash.clone(),
        ..Pen::default()
    };
    let outline = |layer: &mut Pixmap, paint: &Paint<'_>, path: Option<Path>, join| {
        if let Some(path) = path {
            layer.stroke_path(&path, paint, &pen(join), Transform::identity(), None);
        }
    };
    // A single path, unless it is a hairline.
    let single = if width > 1.0 {
        Parts::One
    } else {
        Parts::Overlapping
    };
    match shape {
        Shape::Line { a, b, .. } => {
            let path = map.polyline(&[map.point(a.to_f32()), map.point(b.to_f32())], false);
            line_layer(&mut pixmap, stroke, theme, single, |layer, paint| {
                outline(layer, paint, path, LineJoin::Bevel);
            })?;
        }
        Shape::Arrow {
            a,
            b,
            head_length,
            head_width,
            head_style,
            ..
        } => {
            let [left, right] = arrow_wings(*a, *b, *head_length, *head_width);
            let tip = map.point(b.to_f32());
            let shaft = map.polyline(&[map.point(a.to_f32()), tip], false);
            let filled = *head_style == HeadStyle::Filled;
            let head = map.polyline(&[map.exact(left), tip, map.exact(right)], filled);
            line_layer(
                &mut pixmap,
                stroke,
                theme,
                Parts::Overlapping,
                |layer, paint| {
                    outline(layer, paint, shaft, LineJoin::Bevel);
                    if filled && let Some(head) = &head {
                        layer.fill_path(
                            head,
                            paint,
                            FillRule::Winding,
                            Transform::identity(),
                            None,
                        );
                    }
                    outline(layer, paint, head, LineJoin::Bevel);
                },
            )?;
        }
        Shape::Rectangle { area, fill, .. } => {
            let path = map.rectangle(*area);
            if let Some(path) = &path {
                let anchor = map.point(area.min().to_f32());
                let points = placement.pixels_per_point;
                fill_area(&mut pixmap, path, *fill, theme, anchor, points);
            }
            line_layer(&mut pixmap, stroke, theme, single, |layer, paint| {
                // Square corners, so that a corner is as opaque as the edges.
                outline(layer, paint, path, LineJoin::Miter);
            })?;
        }
        Shape::Ellipse { area, fill, .. } => {
            let path = map.ellipse(*area);
            if let Some(path) = &path {
                let anchor = map.point(area.min().to_f32());
                let points = placement.pixels_per_point;
                fill_area(&mut pixmap, path, *fill, theme, anchor, points);
            }
            line_layer(&mut pixmap, stroke, theme, single, |layer, paint| {
                outline(layer, paint, path, LineJoin::Bevel);
            })?;
        }
        Shape::Arc {
            area, start, span, ..
        } => {
            let path = map.arc(*area, i32::from(start.get()), i32::from(span.get()));
            line_layer(&mut pixmap, stroke, theme, single, |layer, paint| {
                outline(layer, paint, path, LineJoin::Bevel);
            })?;
        }
        Shape::Text { .. } | Shape::Image { .. } => return None,
    }
    Some(Raster {
        x: visible.x,
        y: visible.y,
        pixmap,
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use rigelspice_core::painting::{HeadSize, LineWidth, PaintPoint};

    const THEME: [u8; 3] = [10, 200, 30];

    /// One pixel per unit, with the origin in a corner.
    fn placement() -> Placement {
        Placement {
            scale: 1.0,
            origin: (0.0, 0.0),
            pixels_per_point: 1.0,
        }
    }

    fn everything() -> PixelRect {
        PixelRect::between(-1000, -1000, 1000, 1000).unwrap()
    }

    fn p(x: i32, y: i32) -> PaintPoint {
        PaintPoint::new(x, y)
    }

    fn stroke(alpha: i64, width: i64) -> Stroke {
        Stroke {
            ink: Ink {
                color: InkColor::Rgb(200, 0, 0),
                alpha: Alpha::new(alpha).unwrap(),
            },
            width: LineWidth::new(width).unwrap(),
            ..Stroke::default()
        }
    }

    fn draw(shape: &Shape) -> Raster {
        rasterize(shape, THEME, placement(), everything()).expect("drawn")
    }

    /// The alpha at a pixel position.
    fn alpha_at(r: &Raster, x: i32, y: i32) -> u8 {
        let (x, y) = (x - r.x, y - r.y);
        r.pixmap
            .pixel(u32::try_from(x).unwrap(), u32::try_from(y).unwrap())
            .expect("inside")
            .alpha()
    }

    fn greatest_alpha(r: &Raster) -> u8 {
        r.pixmap.pixels().iter().map(|p| p.alpha()).max().unwrap()
    }

    fn arrow(head_style: HeadStyle, alpha: i64) -> Shape {
        Shape::Arrow {
            a: p(0, 50),
            b: p(100, 50),
            stroke: stroke(alpha, 9),
            head_length: HeadSize::new(40).unwrap(),
            head_width: HeadSize::new(30).unwrap(),
            head_style,
        }
    }

    fn rectangle(stroke: Stroke, fill_alpha: i64) -> Shape {
        Shape::Rectangle {
            area: Area::new(p(10, 10), p(60, 40)),
            stroke,
            fill: Fill {
                enabled: true,
                ink: Ink {
                    color: InkColor::Rgb(0, 0, 200),
                    alpha: Alpha::new(fill_alpha).unwrap(),
                },
                ..Fill::default()
            },
        }
    }

    #[test]
    fn a_transparent_arrow_is_nowhere_darker_than_its_line() {
        // 50 % of 255, rounded.
        for style in [HeadStyle::TwoLines, HeadStyle::Filled] {
            let raster = draw(&arrow(style, 50));
            assert!(
                (127..=128).contains(&greatest_alpha(&raster)),
                "{style:?}: {}",
                greatest_alpha(&raster)
            );
            // Where the shaft meets the head, as opaque as the middle of the shaft.
            assert_eq!(alpha_at(&raster, 98, 50), alpha_at(&raster, 20, 50));
            assert_eq!(alpha_at(&raster, 20, 50), greatest_alpha(&raster));
        }
        // The filled head covers the space between the wings.
        assert_eq!(alpha_at(&draw(&arrow(HeadStyle::TwoLines, 50)), 70, 40), 0);
        assert!(alpha_at(&draw(&arrow(HeadStyle::Filled, 50)), 70, 40) > 0);
    }

    #[test]
    fn corners_are_as_opaque_as_edges() {
        for width in [0, 1, 3, 4] {
            let raster = draw(&rectangle(stroke(50, width), 0));
            let edge = alpha_at(&raster, 35, 10);
            assert!(edge > 0, "{width}");
            assert_eq!(alpha_at(&raster, 10, 10), edge, "{width}");
            assert!((127..=128).contains(&greatest_alpha(&raster)), "{width}");
        }
    }

    #[test]
    fn fill_and_line_have_their_own_alpha() {
        let raster = draw(&rectangle(stroke(75, 10), 25));
        // Inside, only the fill: 25 % of 255.
        let inside = alpha_at(&raster, 35, 25);
        assert!((63..=64).contains(&inside), "{inside}");
        // Outside the area, only the outer half of the line: 75 % of 255.
        let line = alpha_at(&raster, 35, 7);
        assert!((190..=192).contains(&line), "{line}");
        // Where the line lies over the fill: 0.75 + 0.25 × (1 − 0.75).
        let both = alpha_at(&raster, 35, 12);
        assert!((206..=208).contains(&both), "{both}");
    }

    #[test]
    fn fully_transparent_parts_leave_no_pixels() {
        let raster = draw(&rectangle(stroke(0, 10), 0));
        assert_eq!(greatest_alpha(&raster), 0);
        let mut off = rectangle(stroke(0, 0), 100);
        if let Shape::Rectangle { fill, .. } = &mut off {
            fill.enabled = false;
        }
        assert_eq!(greatest_alpha(&draw(&off)), 0);
    }

    #[test]
    fn the_theme_color_is_used_for_default_inks() {
        let line = Shape::Line {
            a: p(0, 5),
            b: p(20, 5),
            stroke: Stroke::default(),
        };
        let raster = draw(&line);
        let pixel = raster
            .pixmap
            .pixel((10 - raster.x) as u32, (5 - raster.y) as u32)
            .unwrap()
            .demultiply();
        assert_eq!(
            [pixel.red(), pixel.green(), pixel.blue(), pixel.alpha()],
            [10, 200, 30, 255]
        );
    }

    #[test]
    fn a_thin_line_is_at_least_one_point_wide() {
        let line = Shape::Line {
            a: p(0, 5),
            b: p(20, 5),
            stroke: Stroke::default(),
        };
        let at = |pixels_per_point| {
            let placement = Placement {
                pixels_per_point,
                ..placement()
            };
            let raster = rasterize(&line, THEME, placement, everything()).unwrap();
            let column = (10 - raster.x) as u32;
            (0..raster.pixmap.height())
                .filter(|&y| raster.pixmap.pixel(column, y).unwrap().alpha() == 255)
                .count()
        };
        assert_eq!(at(1.0), 1);
        assert_eq!(at(2.0), 2);
    }

    #[test]
    fn only_the_visible_part_is_drawn() {
        let line = Shape::Line {
            a: p(-5000, 0),
            b: p(5000, 0),
            stroke: Stroke::default(),
        };
        let clip = PixelRect::between(0, -50, 100, 50).unwrap();
        let raster = rasterize(&line, THEME, placement(), clip).unwrap();
        assert_eq!(raster.pixmap.width(), 100);
        assert!(raster.pixmap.height() < 10);
        assert_eq!((raster.x, alpha_at(&raster, 50, 0)), (0, 255));
        let elsewhere = PixelRect::between(0, 100, 100, 200).unwrap();
        assert!(rasterize(&line, THEME, placement(), elsewhere).is_none());
    }

    #[test]
    fn an_ellipse_without_height_is_a_line() {
        let ellipse = Shape::Ellipse {
            area: Area::new(p(0, 10), p(40, 10)),
            stroke: Stroke::default(),
            fill: Fill::default(),
        };
        assert_eq!(alpha_at(&draw(&ellipse), 20, 10), 255);
    }

    fn patterned(pattern: FillPattern) -> Shape {
        let mut shape = rectangle(stroke(0, 0), 40);
        if let Shape::Rectangle { fill, .. } = &mut shape {
            fill.pattern = pattern;
        }
        shape
    }

    #[test]
    fn a_pattern_is_never_more_opaque_than_the_fill() {
        // 40 % of 255.
        for pattern in FillPattern::ALL {
            let raster = draw(&patterned(pattern));
            let greatest = greatest_alpha(&raster);
            if pattern == FillPattern::None {
                assert_eq!(greatest, 0);
            } else {
                assert_eq!(greatest, 102, "{pattern:?}");
            }
        }
    }

    #[test]
    fn crossings_are_as_opaque_as_single_lines() {
        // The tile starts at the corner (10, 10); its lines are in the fourth row and column.
        let raster = draw(&patterned(FillPattern::Cross));
        assert_eq!(alpha_at(&raster, 21, 21), 102, "a crossing");
        assert_eq!(alpha_at(&raster, 21, 23), 102, "a vertical line");
        assert_eq!(alpha_at(&raster, 23, 21), 102, "a horizontal line");
        assert_eq!(alpha_at(&raster, 23, 23), 0, "between them");
    }

    #[test]
    fn a_pattern_moves_with_its_shape() {
        let shape = patterned(FillPattern::Backward);
        let shifted = Placement {
            origin: (3.0, 5.0),
            ..placement()
        };
        let here = draw(&shape);
        let there = rasterize(&shape, THEME, shifted, everything()).unwrap();
        // Also when only a part is drawn.
        let clip = PixelRect::between(20, 20, 40, 30).unwrap();
        let part = rasterize(&shape, THEME, placement(), clip).unwrap();
        for (x, y) in [(20, 20), (27, 22), (33, 29), (25, 25)] {
            assert_eq!(alpha_at(&here, x, y), alpha_at(&there, x + 3, y + 5));
            assert_eq!(alpha_at(&here, x, y), alpha_at(&part, x, y));
        }
    }

    #[test]
    fn dashed_lines_have_gaps() {
        for style in rigelspice_core::painting::LineStyle::ALL {
            let line = Shape::Line {
                a: p(0, 5),
                b: p(100, 5),
                stroke: Stroke {
                    style,
                    ..stroke(100, 2)
                },
            };
            let raster = draw(&line);
            let gaps = (1..99).filter(|&x| alpha_at(&raster, x, 5) == 0).count();
            let solid = style == rigelspice_core::painting::LineStyle::Solid;
            assert_eq!(gaps == 0, solid, "{style:?}: {gaps}");
        }
    }

    #[test]
    fn an_arc_covers_its_span_only() {
        let arc = |start, span| Shape::Arc {
            area: Area::new(p(0, 0), p(100, 60)),
            stroke: stroke(50, 3),
            start: rigelspice_core::painting::ArcStart::new(start).unwrap(),
            span: rigelspice_core::painting::ArcSpan::new(span).unwrap(),
        };
        // The same quarter, from the right end up and from the top down.
        for shape in [arc(0, 1440), arc(1440, -1440)] {
            let raster = draw(&shape);
            assert!(alpha_at(&raster, 99, 30) > 0, "the right end");
            assert!(alpha_at(&raster, 50, 0) > 0, "the top");
            assert_eq!(alpha_at(&raster, 1, 30), 0, "the left end");
            assert_eq!(alpha_at(&raster, 50, 59), 0, "the bottom");
            assert!(greatest_alpha(&raster) <= 128, "uniform");
        }
    }

    #[test]
    fn pixel_rectangles_intersect() {
        let a = PixelRect::between(0, 0, 10, 10).unwrap();
        let b = PixelRect::between(5, -5, 20, 5).unwrap();
        assert_eq!(a.intersect(b), PixelRect::between(5, 0, 10, 5));
        assert_eq!(
            a.intersect(PixelRect::between(10, 0, 20, 10).unwrap()),
            None
        );
        assert_eq!(PixelRect::between(3, 0, 3, 4), None);
    }
}
