//! Drawing paintings on the canvas (feature 007).
//!
//! Lines and closed shapes are rasterized into one texture each, so that they keep their drawing
//! order and a transparent line stays uniform; a texture is kept while what it shows does not
//! change. Text is drawn with the fonts of the application, and a picture as one textured
//! rectangle, tinted with its opacity.

pub mod dialog;
mod patterns;
mod picture;
mod raster;
mod text;

use std::collections::{HashMap, HashSet};
use std::fmt;
use std::num::NonZero;
use std::sync::Arc;
use std::{panic, thread};

use eframe::egui::epaint::Vertex;
use eframe::egui::{
    Color32, ColorImage, Context, Mesh, Painter, Pos2, Rect, Shape as Mark, Stroke as Line,
    TextureHandle, TextureOptions, Vec2, pos2, vec2,
};
use rigelspice_core::geometry::{Orientation, Rotation};
use rigelspice_core::painting::geometry::{arrow_wings, flatten_arc};
use rigelspice_core::painting::hit::{TextMetrics, bounds};
use rigelspice_core::painting::{
    Alpha, Area, FULL_TURN, Ink, InkColor, PaintingId, Picture, Shape, UNITS_PER_GRID,
};

use self::picture::Decoded;
use self::raster::{PixelRect, Placement};
pub(crate) use self::text::FontMetrics;
use super::canvas::View;
use super::canvas::symbols::orient;

/// Width in points of the mark around a selected painting.
const HIGHLIGHT_WIDTH: f32 = 1.5;
/// The least number of shapes to rasterize that are shared among threads.
const PARALLEL_FROM: usize = 16;
/// The most threads that rasterize.
const MOST_THREADS: usize = 8;

/// Everything a texture depends on. The position is in it only through the visible part, which is
/// relative to the drawing origin, so that panning a fully visible painting keeps its texture.
#[derive(Clone, PartialEq)]
struct Key {
    shape: Shape,
    scale: u32,
    pixels_per_point: u32,
    theme: [u8; 3],
    visible: PixelRect,
}

struct Entry {
    key: Key,
    /// The pixels and their top-left corner, relative to the drawing origin.
    texture: Option<(TextureHandle, [i32; 2])>,
}

/// A picture and what has been made of it.
struct PictureEntry {
    data: Arc<[u8]>,
    /// `None` when the bytes cannot be decoded, so that it is tried only once.
    decoded: Option<Decoded>,
    /// The texture and the size it was made for.
    texture: Option<([u32; 2], TextureHandle)>,
}

/// The textures of the paintings on screen.
#[derive(Default)]
pub struct PaintingCache {
    entries: HashMap<PaintingId, Entry>,
    pictures: HashMap<PaintingId, PictureEntry>,
    rasterized: u64,
}

impl PaintingCache {
    /// How many times a shape has been rasterized.
    pub fn rasterized(&self) -> u64 {
        self.rasterized
    }

    /// How many textures are kept.
    pub fn len(&self) -> usize {
        self.entries.len()
    }

    /// Whether no texture is kept.
    pub fn is_empty(&self) -> bool {
        self.entries.is_empty()
    }
}

impl fmt::Debug for PaintingCache {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "PaintingCache({} textures)", self.entries.len())
    }
}

/// The screen position of a point in drawing units.
pub fn to_screen(view: View, canvas: Rect, (x, y): (f32, f32)) -> Pos2 {
    view.to_screen(canvas, vec2(x, y) / UNITS_PER_GRID as f32)
}

/// The color of an ink on screen, with `theme` as its default color.
fn ink_color(ink: Ink, theme: Color32) -> Color32 {
    let (r, g, b) = match ink.color {
        InkColor::Theme => (theme.r(), theme.g(), theme.b()),
        InkColor::Rgb(r, g, b) => (r, g, b),
    };
    Color32::from_rgba_unmultiplied(r, g, b, raster::byte(ink.alpha))
}

/// A box with its diagonals, shown for a picture that cannot be decoded.
fn crossed_box(painter: &Painter, rect: Rect, color: Color32) {
    let line = Line::new(1.0, color);
    let corners = [
        rect.left_top(),
        rect.right_top(),
        rect.right_bottom(),
        rect.left_bottom(),
    ];
    painter.add(Mark::closed_line(corners.to_vec(), line));
    painter.line_segment([corners[0], corners[2]], line);
    painter.line_segment([corners[1], corners[3]], line);
}

/// The two sides of a picture as they lie after the turns of `orientation`: a quarter turn swaps
/// them. Applied twice, it gives them back.
fn turned<T>((width, height): (T, T), orientation: Orientation) -> (T, T) {
    match orientation.rotation {
        Rotation::R0 | Rotation::R180 => (width, height),
        Rotation::R90 | Rotation::R270 => (height, width),
    }
}

/// One image painting.
struct Image<'a> {
    id: PaintingId,
    area: Area,
    picture: &'a Picture,
    opacity: Alpha,
    orientation: Orientation,
}

/// Draws an image painting: the picture as a rectangle with its corners turned and mirrored as
/// the painting is, or a crossed box when it cannot be decoded.
fn draw_picture(
    painter: &Painter,
    cache: &mut PaintingCache,
    view: View,
    canvas: Rect,
    image: &Image<'_>,
    theme: Color32,
) {
    let screen = Rect::from_two_pos(
        to_screen(view, canvas, image.area.min().to_f32()),
        to_screen(view, canvas, image.area.max().to_f32()),
    );
    let data = image.picture.data();
    if cache
        .pictures
        .get(&image.id)
        .is_none_or(|e| e.data != *data)
    {
        let entry = PictureEntry {
            data: Arc::clone(data),
            decoded: picture::decode(data).ok(),
            texture: None,
        };
        cache.pictures.insert(image.id, entry);
    }
    // A picture outside the canvas is not drawn.
    if !screen.intersects(canvas) {
        return;
    }
    let Some(entry) = cache.pictures.get_mut(&image.id) else {
        return;
    };
    let Some(decoded) = &entry.decoded else {
        crossed_box(painter, screen, theme);
        return;
    };
    let pixels = screen.size() * painter.ctx().pixels_per_point();
    let upright = turned((pixels.x, pixels.y), image.orientation);
    let limit = painter.ctx().input(|i| i.max_texture_side);
    let size = decoded.texture_size(upright, u32::try_from(limit).unwrap_or(u32::MAX));
    if entry.texture.as_ref().is_none_or(|(made, _)| *made != size) {
        entry.texture = decoded.pixels(size).map(|pixels| {
            let name = format!("picture {}", image.id.0);
            let handle = painter
                .ctx()
                .load_texture(name, pixels, TextureOptions::LINEAR);
            (size, handle)
        });
    }
    let Some((_, texture)) = &entry.texture else {
        crossed_box(painter, screen, theme);
        return;
    };
    // A premultiplied tint scales colors and alpha alike.
    let tint = Color32::from_white_alpha(raster::byte(image.opacity));
    let mut mesh = Mesh::with_texture(texture.id());
    for uv in [(0.0, 0.0), (1.0, 0.0), (1.0, 1.0), (0.0, 1.0)] {
        let from_middle = vec2(uv.0, uv.1) - Vec2::splat(0.5);
        let at = orient(image.orientation, from_middle) + Vec2::splat(0.5);
        mesh.vertices.push(Vertex {
            pos: screen.min + at * screen.size(),
            uv: pos2(uv.0, uv.1),
            color: tint,
        });
    }
    mesh.indices.extend([0, 1, 2, 0, 2, 3]);
    painter.add(Mark::mesh(mesh));
}

/// The screen rectangle around a shape.
fn screen_box(view: View, canvas: Rect, shape: &Shape, metrics: &dyn TextMetrics) -> Rect {
    let b = bounds(shape, metrics);
    Rect::from_two_pos(
        to_screen(view, canvas, b.min),
        to_screen(view, canvas, b.max),
    )
}

/// The pixels of a shape and their top-left corner, relative to the drawing origin.
type Pixels = Option<(ColorImage, [i32; 2])>;

fn pixels_of(key: &Key, placement: Placement) -> Pixels {
    raster::rasterize(&key.shape, key.theme, placement, key.visible).map(|r| {
        let size = [r.pixmap.width() as usize, r.pixmap.height() as usize];
        let image = ColorImage::from_rgba_premultiplied(size, r.pixmap.data());
        (image, [r.x, r.y])
    })
}

/// Rasterizes several shapes, on several threads when there are many, as after a zoom step. The
/// results are in the order of the keys.
fn rasterize_all(stale: &[(PaintingId, Key)], placement: Placement) -> Vec<Pixels> {
    let one = move |(_, key): &(PaintingId, Key)| pixels_of(key, placement);
    let threads = thread::available_parallelism()
        .map_or(1, NonZero::get)
        .min(MOST_THREADS);
    if threads == 1 || stale.len() < PARALLEL_FROM {
        return stale.iter().map(one).collect();
    }
    thread::scope(|scope| {
        let workers: Vec<_> = stale
            .chunks(stale.len().div_ceil(threads))
            .map(|part| scope.spawn(move || part.iter().map(one).collect::<Vec<_>>()))
            .collect();
        workers
            .into_iter()
            .flat_map(|worker| {
                // A panic of a worker is the panic of this thread.
                worker.join().unwrap_or_else(|e| panic::resume_unwind(e))
            })
            .collect()
    })
}

/// Rasterizes the shapes whose textures are missing or out of date, and keeps the textures.
fn refresh(
    ctx: &Context,
    cache: &mut PaintingCache,
    stale: Vec<(PaintingId, Key)>,
    placement: Placement,
) {
    let drawn = rasterize_all(&stale, placement);
    for ((id, key), pixels) in stale.into_iter().zip(drawn) {
        cache.rasterized += 1;
        let previous = cache.entries.remove(&id).and_then(|e| e.texture);
        let texture = pixels.map(|(image, corner)| {
            let handle = match previous {
                Some((mut handle, _)) => {
                    handle.set(image, TextureOptions::NEAREST);
                    handle
                }
                None => {
                    ctx.load_texture(format!("painting {}", id.0), image, TextureOptions::NEAREST)
                }
            };
            (handle, corner)
        });
        cache.entries.insert(id, Entry { key, texture });
    }
}

/// Draws paintings in the order given. Textures of paintings that are no longer given are
/// dropped.
pub fn draw<'a>(
    painter: &Painter,
    cache: &mut PaintingCache,
    view: View,
    canvas: Rect,
    shapes: impl IntoIterator<Item = (PaintingId, &'a Shape)>,
    theme: Color32,
) {
    let pixels_per_point = painter.ctx().pixels_per_point();
    let theme_rgb = [theme.r(), theme.g(), theme.b()];
    // The drawing origin on a whole pixel, so that panning moves textures without redrawing.
    let origin: Vec2 = (view.to_screen(canvas, Vec2::ZERO).to_vec2() * pixels_per_point).round();
    let placement = Placement {
        scale: view.zoom / UNITS_PER_GRID as f32 * pixels_per_point,
        origin: (0.0, 0.0),
        pixels_per_point,
    };
    // Conversions from floating point saturate.
    let window = PixelRect::between(
        (canvas.left() * pixels_per_point - origin.x).floor() as i32,
        (canvas.top() * pixels_per_point - origin.y).floor() as i32,
        (canvas.right() * pixels_per_point - origin.x).ceil() as i32,
        (canvas.bottom() * pixels_per_point - origin.y).ceil() as i32,
    );
    // What each shape with a texture shows now; `None` when it is off the canvas.
    let shapes: Vec<(PaintingId, &Shape, Option<Key>)> = shapes
        .into_iter()
        .map(|(id, shape)| {
            let visible = raster::extent(shape, placement)
                .zip(window)
                .and_then(|(extent, window)| extent.intersect(window));
            let key = visible.map(|visible| Key {
                shape: shape.clone(),
                scale: placement.scale.to_bits(),
                pixels_per_point: pixels_per_point.to_bits(),
                theme: theme_rgb,
                visible,
            });
            (id, shape, key)
        })
        .collect();
    let stale = shapes
        .iter()
        .filter_map(|(id, _, key)| {
            let key = key.as_ref()?;
            let known = cache.entries.get(id).is_some_and(|e| e.key == *key);
            (!known).then(|| (*id, key.clone()))
        })
        .collect();
    refresh(painter.ctx(), cache, stale, placement);

    let clipped = painter.with_clip_rect(canvas);
    let mut shown = HashSet::new();
    for (id, shape, key) in shapes {
        shown.insert(id);
        match shape {
            Shape::Text {
                at,
                text,
                ink,
                size,
                angle,
            } => {
                let points_per_unit = view.zoom / UNITS_PER_GRID as f32;
                let at = to_screen(view, canvas, at.to_f32());
                let color = ink_color(*ink, theme);
                text::draw(&clipped, at, points_per_unit, text, *size, *angle, color);
            }
            Shape::Image {
                area,
                picture,
                opacity,
                orientation,
                ..
            } => {
                let image = Image {
                    id,
                    area: *area,
                    picture,
                    opacity: *opacity,
                    orientation: *orientation,
                };
                draw_picture(&clipped, cache, view, canvas, &image, theme);
            }
            _ if key.is_some() => {
                let texture = cache.entries.get(&id).and_then(|e| e.texture.as_ref());
                if let Some((texture, [x, y])) = texture {
                    let min = (origin + vec2(*x as f32, *y as f32)) / pixels_per_point;
                    let size = texture.size_vec2() / pixels_per_point;
                    painter.image(
                        texture.id(),
                        Rect::from_min_size(min.to_pos2(), size),
                        Rect::from_min_max(pos2(0.0, 0.0), pos2(1.0, 1.0)),
                        Color32::WHITE,
                    );
                }
            }
            _ => {}
        }
    }
    cache.entries.retain(|id, _| shown.contains(id));
    cache.pictures.retain(|id, _| shown.contains(id));
}

/// Marks a shape as selected: an opaque line along its outline, a box for a text and an image.
/// Transparency of the shape does not affect it.
pub fn highlight(
    painter: &Painter,
    view: View,
    canvas: Rect,
    shape: &Shape,
    color: Color32,
    metrics: &dyn TextMetrics,
) {
    let line = Line::new(HIGHLIGHT_WIDTH, color);
    let path = |points: &[(f32, f32)]| -> Vec<Pos2> {
        points.iter().map(|&p| to_screen(view, canvas, p)).collect()
    };
    let open = |points: &[(f32, f32)]| {
        painter.add(Mark::line(path(points), line));
    };
    match shape {
        Shape::Line { a, b, .. } => open(&[a.to_f32(), b.to_f32()]),
        Shape::Arrow {
            a,
            b,
            head_length,
            head_width,
            ..
        } => {
            let [left, right] = arrow_wings(*a, *b, *head_length, *head_width);
            open(&[a.to_f32(), b.to_f32()]);
            open(&[left, b.to_f32(), right]);
        }
        Shape::Ellipse { area, .. } => open(&flatten_arc(*area, 0, FULL_TURN)),
        Shape::Arc {
            area, start, span, ..
        } => open(&flatten_arc(
            *area,
            i32::from(start.get()),
            i32::from(span.get()),
        )),
        Shape::Rectangle { .. } | Shape::Text { .. } | Shape::Image { .. } => {
            let rect = screen_box(view, canvas, shape, metrics);
            let corners = vec![
                rect.left_top(),
                rect.right_top(),
                rect.right_bottom(),
                rect.left_bottom(),
            ];
            painter.add(Mark::closed_line(corners, line));
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use eframe::egui;
    use rigelspice_core::painting::{Area, Fill, PaintPoint, Stroke};

    fn rectangle() -> Shape {
        Shape::Rectangle {
            area: Area::new(PaintPoint::new(0, 0), PaintPoint::new(100, 50)),
            stroke: Stroke::default(),
            fill: Fill::default(),
        }
    }

    #[test]
    fn textures_are_kept_until_what_they_show_changes() {
        let mut cache = PaintingCache::default();
        let shape = rectangle();
        let canvas = Rect::from_min_size(pos2(0.0, 0.0), vec2(600.0, 400.0));
        egui::__run_test_ui(|ui| {
            let painter = ui.ctx().layer_painter(egui::LayerId::background());
            let mut show = |view: View, theme, shapes: &[(PaintingId, &Shape)]| {
                draw(
                    &painter,
                    &mut cache,
                    view,
                    canvas,
                    shapes.iter().copied(),
                    theme,
                );
                (cache.rasterized(), cache.len())
            };
            let one = [(PaintingId(1), &shape)];
            let mut view = View::default();
            assert_eq!(show(view, Color32::WHITE, &one), (1, 1));
            assert_eq!(show(view, Color32::WHITE, &one), (1, 1), "unchanged");
            view.offset += vec2(7.3, 2.6);
            assert_eq!(show(view, Color32::WHITE, &one), (1, 1), "panned");
            view.zoom *= 1.5;
            assert_eq!(show(view, Color32::WHITE, &one), (2, 1), "zoomed");
            assert_eq!(show(view, Color32::BLACK, &one), (3, 1), "theme");
            view.offset = vec2(-100.0, 0.0);
            assert_eq!(show(view, Color32::BLACK, &one), (4, 1), "partly outside");
            view.offset = vec2(-10_000.0, 0.0);
            assert_eq!(show(view, Color32::BLACK, &one), (4, 1), "outside");
            assert_eq!(show(view, Color32::BLACK, &[]), (4, 0), "removed");
        });
    }
}
