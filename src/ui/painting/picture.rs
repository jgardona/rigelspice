//! Pictures of image paintings: reading, decoding and turning them into pixels (research R8 of
//! feature 007).
//!
//! A picture file, also one that arrives inside a circuit file, is untrusted input: its size and
//! the size of what it decodes to are limited, and an SVG picture cannot load anything from
//! outside itself.

use std::fmt;
use std::io::{Cursor, Read};
use std::path::Path;
use std::sync::{Arc, OnceLock};

use eframe::egui::ColorImage;
use image::{ImageFormat, ImageReader, Limits, RgbaImage};
use resvg::tiny_skia::{Pixmap, Transform};
use resvg::usvg::{self, ImageHrefResolver, Options, Tree, fontdb};
use rigelspice_core::painting::{MAX_IMAGE_SIDE, MAX_PICTURE_BYTES, Picture};

/// The longest side of a texture made from a picture, in pixels.
pub const MAX_TEXTURE_SIDE: u32 = 4096;
/// The longest side a raster picture may have.
const MAX_SOURCE_SIDE: u32 = 16_384;
/// The most memory that decoding a picture may take.
const MAX_DECODE_BYTES: u64 = 256 * 1024 * 1024;

/// The font of the text in SVG pictures, so that they look the same everywhere. Its license is
/// beside the file.
const SVG_FONT: &[u8] = include_bytes!("../../../assets/fonts/noto-sans/NotoSans-Regular.ttf");
const SVG_FONT_FAMILY: &str = "Noto Sans";

/// Why a picture cannot be used.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum PictureError {
    /// The file is larger than can be embedded.
    TooLarge,
    /// The file could not be read, for this reason.
    Read(String),
    /// The bytes are no picture that can be shown.
    Unsupported,
}

impl fmt::Display for PictureError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            PictureError::TooLarge => f.write_str("The picture is larger than 10 MB."),
            PictureError::Read(reason) => write!(f, "Cannot read the file: {reason}"),
            PictureError::Unsupported => f.write_str("This is not a picture RigelSpice can read."),
        }
    }
}

impl std::error::Error for PictureError {}

/// A decoded picture.
pub enum Decoded {
    /// Pixels, from a BMP, GIF (its first frame), JPEG or PNG file.
    Raster(RgbaImage),
    /// Shapes, from an SVG file.
    Vector(Box<Tree>),
}

fn raster_limits() -> Limits {
    let mut limits = Limits::default();
    limits.max_image_width = Some(MAX_SOURCE_SIDE);
    limits.max_image_height = Some(MAX_SOURCE_SIDE);
    limits.max_alloc = Some(MAX_DECODE_BYTES);
    limits
}

fn reader(data: &[u8]) -> Option<ImageReader<Cursor<&[u8]>>> {
    let mut reader = ImageReader::new(Cursor::new(data))
        .with_guessed_format()
        .ok()?;
    matches!(
        reader.format()?,
        ImageFormat::Bmp | ImageFormat::Gif | ImageFormat::Jpeg | ImageFormat::Png
    )
    .then(|| {
        reader.limits(raster_limits());
        reader
    })
}

/// How SVG pictures are read.
fn svg_options() -> Options<'static> {
    static FONTS: OnceLock<Arc<fontdb::Database>> = OnceLock::new();
    let fonts = FONTS.get_or_init(|| {
        let mut fonts = fontdb::Database::new();
        fonts.load_font_data(SVG_FONT.to_vec());
        fonts.set_serif_family(SVG_FONT_FAMILY);
        fonts.set_sans_serif_family(SVG_FONT_FAMILY);
        fonts.set_cursive_family(SVG_FONT_FAMILY);
        fonts.set_fantasy_family(SVG_FONT_FAMILY);
        fonts.set_monospace_family(SVG_FONT_FAMILY);
        Arc::new(fonts)
    });
    let embedded = ImageHrefResolver::default_data_resolver();
    Options {
        resources_dir: None,
        font_family: SVG_FONT_FAMILY.to_owned(),
        fontdb: Arc::clone(fonts),
        image_href_resolver: ImageHrefResolver {
            // Pictures embedded in the SVG are limited like any other.
            resolve_data: Box::new(move |mime, data, options| {
                let too_large = reader(&data)
                    .and_then(|r| r.into_dimensions().ok())
                    .is_some_and(|(w, h)| w.max(h) > MAX_TEXTURE_SIDE);
                if too_large {
                    None
                } else {
                    embedded(mime, data, options)
                }
            }),
            // The default reads any file that the picture names.
            resolve_string: Box::new(|_, _| None),
        },
        ..Options::default()
    }
}

/// Whether the bytes can be an SVG document: text that begins with a tag.
fn looks_like_svg(data: &[u8]) -> bool {
    let data = data.strip_prefix(b"\xEF\xBB\xBF").unwrap_or(data);
    data.trim_ascii_start().starts_with(b"<")
}

/// Decodes the bytes of a picture file.
///
/// # Errors
///
/// Returns [`PictureError::Unsupported`] for bytes that are not a BMP, GIF, JPEG, PNG or SVG
/// picture, are damaged, or would decode to more than the limits allow.
pub fn decode(data: &[u8]) -> Result<Decoded, PictureError> {
    if looks_like_svg(data) {
        return Tree::from_data(data, &svg_options())
            .map(|tree| Decoded::Vector(Box::new(tree)))
            .map_err(|_: usvg::Error| PictureError::Unsupported);
    }
    reader(data)
        .and_then(|r| r.decode().ok())
        .map(|picture| Decoded::Raster(picture.into_rgba8()))
        .ok_or(PictureError::Unsupported)
}

impl Decoded {
    /// The size of the picture in drawing units, one for each of its pixels, made smaller in
    /// proportion when a side would exceed [`MAX_IMAGE_SIDE`].
    pub fn natural_size(&self) -> (i32, i32) {
        let (w, h) = match self {
            Decoded::Raster(pixels) => (pixels.width() as f32, pixels.height() as f32),
            Decoded::Vector(tree) => (tree.size().width(), tree.size().height()),
        };
        let shrink = (MAX_IMAGE_SIDE as f32 / w.max(h)).min(1.0);
        // At most MAX_IMAGE_SIDE after shrinking.
        let side = |v: f32| ((v * shrink).round() as i32).clamp(1, MAX_IMAGE_SIDE);
        (side(w), side(h))
    }

    /// The size of the texture to show the picture on `screen` pixels, at most `limit` a side. A
    /// raster picture keeps its own pixels; an SVG picture is drawn at the next power of two, so
    /// that zooming redraws it rarely.
    pub fn texture_size(&self, screen: (f32, f32), limit: u32) -> [u32; 2] {
        let limit = limit.clamp(1, MAX_TEXTURE_SIDE);
        match self {
            Decoded::Raster(pixels) => {
                let longest = pixels.width().max(pixels.height());
                let shrink = (f64::from(limit) / f64::from(longest)).min(1.0);
                [pixels.width(), pixels.height()]
                    .map(|v| ((f64::from(v) * shrink).round() as u32).clamp(1, limit))
            }
            Decoded::Vector(_) => [screen.0, screen.1].map(|v| {
                // Conversions from floating point saturate.
                let pixels = (v.ceil() as u32).clamp(1, limit);
                pixels.next_power_of_two().min(limit)
            }),
        }
    }

    /// The picture as pixels of the given size; `None` when none can be made.
    pub fn pixels(&self, [width, height]: [u32; 2]) -> Option<ColorImage> {
        match self {
            Decoded::Raster(pixels) => {
                let scaled;
                let pixels = if (width, height) == pixels.dimensions() {
                    pixels
                } else {
                    scaled = image::imageops::thumbnail(pixels, width, height);
                    &scaled
                };
                let size = [pixels.width() as usize, pixels.height() as usize];
                Some(ColorImage::from_rgba_unmultiplied(size, pixels.as_raw()))
            }
            Decoded::Vector(tree) => {
                let mut pixmap = Pixmap::new(width, height)?;
                let scale = Transform::from_scale(
                    width as f32 / tree.size().width(),
                    height as f32 / tree.size().height(),
                );
                resvg::render(tree, scale, &mut pixmap.as_mut());
                let size = [width as usize, height as usize];
                Some(ColorImage::from_rgba_premultiplied(size, pixmap.data()))
            }
        }
    }
}

/// Reads a picture file to embed it, and returns it with its natural size in drawing units.
///
/// # Errors
///
/// Returns [`PictureError::TooLarge`] for a file above 10 MiB, [`PictureError::Read`] when it
/// cannot be read, and [`PictureError::Unsupported`] when it is no picture.
pub fn load(path: &Path) -> Result<(Picture, (i32, i32)), PictureError> {
    let read = |e: std::io::Error| PictureError::Read(e.to_string());
    let file = std::fs::File::open(path).map_err(read)?;
    let limit = MAX_PICTURE_BYTES as u64;
    if file.metadata().map_err(read)?.len() > limit {
        return Err(PictureError::TooLarge);
    }
    // Limited again while reading, in case the file grows or has no known length.
    let mut data = Vec::new();
    file.take(limit + 1).read_to_end(&mut data).map_err(read)?;
    if data.len() > MAX_PICTURE_BYTES {
        return Err(PictureError::TooLarge);
    }
    let natural = decode(&data)?.natural_size();
    let picture = Picture::new(data).map_err(|_| PictureError::Unsupported)?;
    Ok((picture, natural))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn png(width: u32, height: u32, color: [u8; 4]) -> Vec<u8> {
        let mut out = Cursor::new(Vec::new());
        RgbaImage::from_pixel(width, height, image::Rgba(color))
            .write_to(&mut out, ImageFormat::Png)
            .expect("encode");
        out.into_inner()
    }

    fn svg(body: &str) -> Vec<u8> {
        format!(
            "<?xml version=\"1.0\"?>\n<svg xmlns=\"http://www.w3.org/2000/svg\" width=\"40\" \
             height=\"20\">{body}</svg>"
        )
        .into_bytes()
    }

    /// Whether any pixel of the picture, drawn at its natural size, is visible.
    fn shows_something(data: &[u8]) -> bool {
        let decoded = decode(data).expect("a picture");
        let (w, h) = decoded.natural_size();
        let image = decoded
            .pixels([w.unsigned_abs(), h.unsigned_abs()])
            .expect("pixels");
        image.pixels.iter().any(|p| p.a() > 0)
    }

    #[test]
    fn raster_and_vector_pictures_decode() {
        let formats = [
            ImageFormat::Bmp,
            ImageFormat::Gif,
            ImageFormat::Jpeg,
            ImageFormat::Png,
        ];
        for format in formats {
            let mut out = Cursor::new(Vec::new());
            let picture = image::DynamicImage::ImageRgb8(image::RgbImage::new(30, 12));
            picture.write_to(&mut out, format).expect("encode");
            let decoded = decode(&out.into_inner()).expect("a picture");
            assert_eq!(decoded.natural_size(), (30, 12), "{format:?}");
        }
        let decoded = decode(&svg("<rect width=\"40\" height=\"20\"/>")).expect("svg");
        assert!(matches!(decoded, Decoded::Vector(_)));
        assert_eq!(decoded.natural_size(), (40, 20));
        let mut with_mark = b"\xEF\xBB\xBF  ".to_vec();
        with_mark.extend_from_slice(b"<svg xmlns=\"http://www.w3.org/2000/svg\"/>");
        assert!(looks_like_svg(&with_mark));
    }

    #[test]
    fn what_is_no_picture_is_refused() {
        let whole = png(10, 10, [1, 2, 3, 255]);
        let truncated = &whole[..whole.len() / 2];
        for data in [&b"hello"[..], b"", b"<html></html>", truncated] {
            assert_eq!(
                decode(data).err(),
                Some(PictureError::Unsupported),
                "{data:?}"
            );
        }
    }

    #[test]
    fn a_picture_with_a_side_beyond_the_limit_is_refused() {
        let wide = png(MAX_SOURCE_SIDE + 1, 1, [0, 0, 0, 255]);
        assert_eq!(decode(&wide).err(), Some(PictureError::Unsupported));
    }

    #[test]
    fn large_pictures_are_made_smaller() {
        let wide = decode(&png(12_000, 6, [0, 0, 0, 255])).expect("a picture");
        assert_eq!(wide.natural_size(), (10_000, 5));
        assert_eq!(wide.texture_size((50.0, 50.0), 8192), [4096, 2]);
        assert_eq!(wide.texture_size((50.0, 50.0), 2000), [2000, 1]);
        let image = wide.pixels([4096, 2]).expect("pixels");
        assert_eq!(image.size, [4096, 2]);
        let vector = decode(&svg("")).expect("svg");
        assert_eq!(vector.texture_size((100.0, 33.0), 8192), [128, 64]);
        assert_eq!(vector.texture_size((1e9, 0.0), 8192), [4096, 1]);
    }

    #[test]
    fn an_svg_picture_draws_its_shapes_and_text() {
        assert!(shows_something(&svg("<rect width=\"40\" height=\"20\"/>")));
        assert!(shows_something(&svg(
            "<text x=\"2\" y=\"15\" font-family=\"Arial\">Rigel</text>"
        )));
        assert!(!shows_something(&svg("")));
    }

    #[test]
    fn an_svg_picture_loads_no_other_file() {
        let name = format!("rigelspice-picture-{}.png", std::process::id());
        let path = std::env::temp_dir().join(name);
        std::fs::write(&path, png(40, 20, [255, 0, 0, 255])).expect("write");
        let referring = svg(&format!(
            "<image href=\"{}\" width=\"40\" height=\"20\"/>",
            path.display()
        ));
        let drawn = shows_something(&referring);
        std::fs::remove_file(&path).expect("remove");
        assert!(!drawn);
    }

    #[test]
    fn files_are_checked_before_they_are_embedded() {
        let folder = std::env::temp_dir();
        let path = folder.join(format!("rigelspice-load-{}.bin", std::process::id()));
        let missing = load(&folder.join("rigelspice-no-such-picture"));
        assert!(matches!(missing, Err(PictureError::Read(_))), "{missing:?}");
        std::fs::write(&path, vec![0; MAX_PICTURE_BYTES + 1]).expect("write");
        assert_eq!(load(&path).err(), Some(PictureError::TooLarge));
        std::fs::write(&path, b"text").expect("write");
        assert_eq!(load(&path).err(), Some(PictureError::Unsupported));
        std::fs::write(&path, png(8, 4, [0, 0, 0, 255])).expect("write");
        let (picture, natural) = load(&path).expect("a picture");
        assert_eq!(natural, (8, 4));
        assert_eq!(
            picture.data().len() as u64,
            std::fs::metadata(&path).expect("stat").len()
        );
        std::fs::remove_file(&path).expect("remove");
    }
}
