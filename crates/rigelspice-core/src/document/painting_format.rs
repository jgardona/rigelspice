//! Paintings in the circuit file: one `*@rigel {"p":…}` annotation per painting, and the bytes of
//! pictures as base64 in `{"pd":…}` annotations (specs/007-paintings-panel/contracts/
//! file-format.md). A member that has its default value is not written.

use std::collections::HashMap;

use base64::Engine as _;
use base64::engine::general_purpose::STANDARD;
use serde_json::{Map, Value as Json, json};
use thiserror::Error;

use crate::geometry::{Orientation, Rotation};
use crate::painting::{
    Alpha, Angle, ArcSpan, ArcStart, Area, Fill, FillPattern, HeadSize, HeadStyle, Ink, InkColor,
    LineStyle, LineWidth, MAX_PICTURE_BYTES, PaintPoint, Painting, PaintingError, Picture, Shape,
    Stroke, TextSize,
};

/// The most base64 characters on one line.
const CHUNK: usize = 4096;
/// The longest base64 text of a picture that is not too large.
const LONGEST_DATA: usize = MAX_PICTURE_BYTES.div_ceil(3) * 4;

const STYLES: [(LineStyle, &str); 5] = [
    (LineStyle::Solid, "solid"),
    (LineStyle::Dash, "dash"),
    (LineStyle::Dot, "dot"),
    (LineStyle::DashDot, "dash_dot"),
    (LineStyle::DashDotDot, "dash_dot_dot"),
];

const PATTERNS: [(FillPattern, &str); 15] = [
    (FillPattern::None, "none"),
    (FillPattern::Solid, "solid"),
    (FillPattern::Dense1, "dense1"),
    (FillPattern::Dense2, "dense2"),
    (FillPattern::Dense3, "dense3"),
    (FillPattern::Dense4, "dense4"),
    (FillPattern::Dense5, "dense5"),
    (FillPattern::Dense6, "dense6"),
    (FillPattern::Dense7, "dense7"),
    (FillPattern::Horizontal, "horizontal"),
    (FillPattern::Vertical, "vertical"),
    (FillPattern::Cross, "cross"),
    (FillPattern::Backward, "backward"),
    (FillPattern::Forward, "forward"),
    (FillPattern::DiagonalCross, "diagonal_cross"),
];

/// Why a painting annotation was skipped.
#[derive(Clone, Debug, PartialEq, Eq, Error)]
pub(super) enum EntryError {
    #[error("unknown kind of painting")]
    UnknownKind,
    #[error("'{0}' is missing or has the wrong form")]
    Member(&'static str),
    #[error(transparent)]
    Painting(#[from] PaintingError),
    #[error("the image has no data")]
    NoData,
    #[error("the image data is not valid base64")]
    Base64,
}

// ---------------------------------------------------------------- writing

fn name_of<T: PartialEq + Copy>(table: &[(T, &'static str)], value: T) -> &'static str {
    // Every value is in its table.
    table
        .iter()
        .find(|(v, _)| *v == value)
        .map_or("solid", |(_, name)| name)
}

fn point(p: PaintPoint) -> Json {
    json!([p.x, p.y])
}

fn area(a: Area) -> Json {
    json!([a.min().x, a.min().y, a.max().x, a.max().y])
}

/// The members of an ink that differ from `default`.
fn ink_members(ink: Ink, default: InkColor) -> Map<String, Json> {
    let mut out = Map::new();
    if ink.color != default {
        match ink.color {
            InkColor::Theme => out.insert("theme".into(), json!(true)),
            InkColor::Rgb(r, g, b) => out.insert("rgb".into(), json!([r, g, b])),
        };
    }
    if ink.alpha != Alpha::default() {
        out.insert("alpha".into(), json!(ink.alpha.get()));
    }
    out
}

fn insert_unless_empty(object: &mut Map<String, Json>, key: &str, members: Map<String, Json>) {
    if !members.is_empty() {
        object.insert(key.into(), Json::Object(members));
    }
}

fn pen(object: &mut Map<String, Json>, stroke: Stroke) {
    let mut members = ink_members(stroke.ink, InkColor::Theme);
    if stroke.width != LineWidth::default() {
        members.insert("width".into(), json!(stroke.width.get()));
    }
    if stroke.style != LineStyle::default() {
        members.insert("style".into(), json!(name_of(&STYLES, stroke.style)));
    }
    insert_unless_empty(object, "pen", members);
}

fn fill_members(fill: Fill) -> Map<String, Json> {
    let mut members = ink_members(fill.ink, Fill::LIGHT_GRAY);
    if fill.pattern != FillPattern::default() {
        members.insert("pattern".into(), json!(name_of(&PATTERNS, fill.pattern)));
    }
    members
}

/// An enabled filling is `fill`, even with every setting at its default; the settings of a
/// disabled one are `fill_off`.
fn filling(object: &mut Map<String, Json>, fill: Fill) {
    if fill.enabled {
        object.insert("fill".into(), Json::Object(fill_members(fill)));
    } else {
        insert_unless_empty(object, "fill_off", fill_members(fill));
    }
}

/// The members of a painting other than its picture bytes.
fn members(shape: &Shape, data: usize) -> Map<String, Json> {
    let mut o = Map::new();
    match shape {
        Shape::Line { a, b, stroke } => {
            o.insert("p".into(), json!("line"));
            o.insert("a".into(), point(*a));
            o.insert("b".into(), point(*b));
            pen(&mut o, *stroke);
        }
        Shape::Arrow {
            a,
            b,
            stroke,
            head_length,
            head_width,
            head_style,
        } => {
            o.insert("p".into(), json!("arrow"));
            o.insert("a".into(), point(*a));
            o.insert("b".into(), point(*b));
            if (*head_length, *head_width) != (HeadSize::DEFAULT_LENGTH, HeadSize::DEFAULT_WIDTH) {
                o.insert("head".into(), json!([head_length.get(), head_width.get()]));
            }
            if *head_style == HeadStyle::Filled {
                o.insert("filled".into(), json!(true));
            }
            pen(&mut o, *stroke);
        }
        Shape::Rectangle {
            area: a,
            stroke,
            fill,
        } => {
            o.insert("p".into(), json!("rect"));
            o.insert("area".into(), area(*a));
            pen(&mut o, *stroke);
            filling(&mut o, *fill);
        }
        Shape::Ellipse {
            area: a,
            stroke,
            fill,
        } => {
            o.insert("p".into(), json!("ellipse"));
            o.insert("area".into(), area(*a));
            pen(&mut o, *stroke);
            filling(&mut o, *fill);
        }
        Shape::Arc {
            area: a,
            stroke,
            start,
            span,
        } => {
            o.insert("p".into(), json!("arc"));
            o.insert("area".into(), area(*a));
            o.insert("start".into(), json!(start.get()));
            o.insert("span".into(), json!(span.get()));
            pen(&mut o, *stroke);
        }
        Shape::Text {
            at,
            text,
            ink,
            size,
            angle,
        } => {
            o.insert("p".into(), json!("text"));
            o.insert("at".into(), point(*at));
            o.insert("text".into(), json!(text));
            if *size != TextSize::default() {
                o.insert("size".into(), json!(size.get()));
            }
            if *angle != Angle::default() {
                o.insert("angle".into(), json!(angle.get()));
            }
            insert_unless_empty(&mut o, "ink", ink_members(*ink, InkColor::Theme));
        }
        Shape::Image {
            area: a,
            opacity,
            keep_aspect,
            orientation,
            ..
        } => {
            o.insert("p".into(), json!("image"));
            o.insert("area".into(), area(*a));
            o.insert("data".into(), json!(data));
            if *opacity != Alpha::default() {
                o.insert("opacity".into(), json!(opacity.get()));
            }
            if orientation.rotation != Rotation::R0 {
                o.insert("rot".into(), json!(orientation.rotation.degrees()));
            }
            if orientation.mirrored {
                o.insert("mir".into(), json!(true));
            }
            if !keep_aspect {
                o.insert("free".into(), json!(true));
            }
        }
    }
    o
}

/// The JSON objects of the annotations of the paintings, in drawing order, with the picture bytes
/// of an image right after it.
pub(super) fn encode(paintings: &[Painting]) -> Vec<Json> {
    let mut out = Vec::new();
    let mut pictures = 0;
    for painting in paintings {
        if matches!(painting.shape, Shape::Image { .. }) {
            pictures += 1;
        }
        out.push(Json::Object(members(&painting.shape, pictures)));
        if let Shape::Image { picture, .. } = &painting.shape {
            let encoded = STANDARD.encode(picture.data());
            // Base64 is ASCII, so every byte position is a character boundary.
            let mut rest = encoded.as_str();
            while !rest.is_empty() {
                let (chunk, tail) = rest.split_at(rest.len().min(CHUNK));
                out.push(json!({ "pd": pictures, "b64": chunk }));
                rest = tail;
            }
        }
    }
    out
}

// ---------------------------------------------------------------- reading

/// The value of a member that may be absent.
fn optional<'a, T>(
    o: &'a Json,
    key: &'static str,
    read: impl FnOnce(&'a Json) -> Option<T>,
) -> Result<Option<T>, EntryError> {
    o.get(key)
        .map(|v| read(v).ok_or(EntryError::Member(key)))
        .transpose()
}

fn required<'a, T>(
    o: &'a Json,
    key: &'static str,
    read: impl FnOnce(&'a Json) -> Option<T>,
) -> Result<T, EntryError> {
    optional(o, key, read)?.ok_or(EntryError::Member(key))
}

/// A bounded number that may be absent.
fn bounded<T: Default>(
    o: &Json,
    key: &'static str,
    new: impl FnOnce(i64) -> Result<T, PaintingError>,
) -> Result<T, EntryError> {
    Ok(match optional(o, key, Json::as_i64)? {
        Some(v) => new(v)?,
        None => T::default(),
    })
}

fn flag(o: &Json, key: &'static str) -> Result<bool, EntryError> {
    Ok(optional(o, key, Json::as_bool)?.unwrap_or(false))
}

/// An array of exactly `N` integers.
fn integers<const N: usize>(v: &Json) -> Option<[i64; N]> {
    let values: Vec<i64> = v
        .as_array()?
        .iter()
        .map(Json::as_i64)
        .collect::<Option<_>>()?;
    values.try_into().ok()
}

/// Coordinates beyond `i32` are as far out of range as the largest one, which validation
/// reports.
fn coordinate(v: i64) -> i32 {
    i32::try_from(v).unwrap_or(i32::MAX)
}

fn read_point(o: &Json, key: &'static str) -> Result<PaintPoint, EntryError> {
    let [x, y] = required(o, key, integers::<2>)?;
    Ok(PaintPoint::new(coordinate(x), coordinate(y)))
}

fn read_area(o: &Json) -> Result<Area, EntryError> {
    let [x0, y0, x1, y1] = required(o, "area", integers::<4>)?;
    Ok(Area::new(
        PaintPoint::new(coordinate(x0), coordinate(y0)),
        PaintPoint::new(coordinate(x1), coordinate(y1)),
    ))
}

fn named<T: Copy>(table: &[(T, &'static str)], v: &Json) -> Option<T> {
    let name = v.as_str()?;
    table.iter().find(|(_, n)| *n == name).map(|(v, _)| *v)
}

fn read_ink(o: &Json, default: InkColor) -> Result<Ink, EntryError> {
    let rgb = optional(o, "rgb", |v| {
        let [r, g, b] = integers::<3>(v)?;
        Some(InkColor::Rgb(
            r.try_into().ok()?,
            g.try_into().ok()?,
            b.try_into().ok()?,
        ))
    })?;
    let color = if flag(o, "theme")? {
        InkColor::Theme
    } else {
        rgb.unwrap_or(default)
    };
    Ok(Ink {
        color,
        alpha: bounded(o, "alpha", Alpha::new)?,
    })
}

/// An object member that may be absent.
fn object<'a>(o: &'a Json, key: &'static str) -> Result<Option<&'a Json>, EntryError> {
    optional(o, key, |v| v.is_object().then_some(v))
}

fn read_pen(o: &Json) -> Result<Stroke, EntryError> {
    let Some(pen) = object(o, "pen")? else {
        return Ok(Stroke::default());
    };
    Ok(Stroke {
        ink: read_ink(pen, InkColor::Theme)?,
        width: bounded(pen, "width", LineWidth::new)?,
        style: optional(pen, "style", |v| named(&STYLES, v))?.unwrap_or_default(),
    })
}

fn read_filling(o: &Json) -> Result<Fill, EntryError> {
    let (settings, enabled) = match object(o, "fill")? {
        Some(fill) => (fill, true),
        None => match object(o, "fill_off")? {
            Some(fill) => (fill, false),
            None => return Ok(Fill::default()),
        },
    };
    Ok(Fill {
        enabled,
        ink: read_ink(settings, Fill::LIGHT_GRAY)?,
        pattern: optional(settings, "pattern", |v| named(&PATTERNS, v))?.unwrap_or_default(),
    })
}

fn read_head(o: &Json) -> Result<(HeadSize, HeadSize), EntryError> {
    Ok(match optional(o, "head", integers::<2>)? {
        Some([length, width]) => (HeadSize::new(length)?, HeadSize::new(width)?),
        None => (HeadSize::DEFAULT_LENGTH, HeadSize::DEFAULT_WIDTH),
    })
}

/// The base64 text of one picture, or the fact that it cannot be used.
#[derive(Debug)]
enum Data {
    Chunks(String),
    TooLarge,
    Broken,
}

/// Gathers painting annotations while a file is read, and builds the paintings once every picture
/// chunk is known.
#[derive(Debug, Default)]
pub(super) struct PaintingReader {
    entries: Vec<(usize, Json)>,
    data: HashMap<u64, Data>,
}

impl PaintingReader {
    /// Takes the annotation when it belongs to a painting.
    pub(super) fn accept(&mut self, line_no: usize, v: &Json) -> bool {
        if v.get("p").is_some() {
            self.entries.push((line_no, v.clone()));
            return true;
        }
        let Some(number) = v.get("pd") else {
            return false;
        };
        // A chunk without a number belongs to no image.
        if let Some(number) = number.as_u64() {
            let data = self
                .data
                .entry(number)
                .or_insert_with(|| Data::Chunks(String::new()));
            match (data, v.get("b64").and_then(Json::as_str)) {
                (Data::Chunks(text), Some(chunk)) if text.len() + chunk.len() <= LONGEST_DATA => {
                    text.push_str(chunk);
                }
                (data @ Data::Chunks(_), Some(_)) => *data = Data::TooLarge,
                (data, _) => *data = Data::Broken,
            }
        }
        true
    }

    fn picture(&self, number: u64) -> Result<Picture, EntryError> {
        match self.data.get(&number) {
            None => Err(EntryError::NoData),
            Some(Data::TooLarge) => Err(PaintingError::PictureTooLarge.into()),
            Some(Data::Broken) => Err(EntryError::Base64),
            Some(Data::Chunks(text)) => {
                let bytes = STANDARD.decode(text).map_err(|_| EntryError::Base64)?;
                Ok(Picture::new(bytes)?)
            }
        }
    }

    fn shape(&self, o: &Json) -> Result<Shape, EntryError> {
        let kind = o.get("p").and_then(Json::as_str);
        let shape = match kind {
            Some("line") => Shape::Line {
                a: read_point(o, "a")?,
                b: read_point(o, "b")?,
                stroke: read_pen(o)?,
            },
            Some("arrow") => {
                let (head_length, head_width) = read_head(o)?;
                Shape::Arrow {
                    a: read_point(o, "a")?,
                    b: read_point(o, "b")?,
                    stroke: read_pen(o)?,
                    head_length,
                    head_width,
                    head_style: if flag(o, "filled")? {
                        HeadStyle::Filled
                    } else {
                        HeadStyle::TwoLines
                    },
                }
            }
            Some("rect") => Shape::Rectangle {
                area: read_area(o)?,
                stroke: read_pen(o)?,
                fill: read_filling(o)?,
            },
            Some("ellipse") => Shape::Ellipse {
                area: read_area(o)?,
                stroke: read_pen(o)?,
                fill: read_filling(o)?,
            },
            Some("arc") => Shape::Arc {
                area: read_area(o)?,
                stroke: read_pen(o)?,
                start: ArcStart::new(required(o, "start", Json::as_i64)?)?,
                span: ArcSpan::new(required(o, "span", Json::as_i64)?)?,
            },
            Some("text") => Shape::Text {
                at: read_point(o, "at")?,
                text: required(o, "text", Json::as_str)?.to_owned(),
                ink: match object(o, "ink")? {
                    Some(ink) => read_ink(ink, InkColor::Theme)?,
                    None => Ink::default(),
                },
                size: bounded(o, "size", TextSize::new)?,
                angle: bounded(o, "angle", Angle::new)?,
            },
            Some("image") => {
                let rotation = match optional(o, "rot", Json::as_i64)? {
                    Some(degrees) => {
                        Rotation::from_degrees(degrees).ok_or(EntryError::Member("rot"))?
                    }
                    None => Rotation::R0,
                };
                Shape::Image {
                    area: read_area(o)?,
                    picture: self.picture(required(o, "data", Json::as_u64)?)?,
                    opacity: bounded(o, "opacity", Alpha::new)?,
                    keep_aspect: !flag(o, "free")?,
                    orientation: Orientation {
                        rotation,
                        mirrored: flag(o, "mir")?,
                    },
                }
            }
            _ => return Err(EntryError::UnknownKind),
        };
        shape.validate()?;
        Ok(shape)
    }

    /// The paintings in file order: a shape, or the line number and the reason it was skipped.
    pub(super) fn finish(self) -> Vec<Result<Shape, (usize, EntryError)>> {
        self.entries
            .iter()
            .map(|(line_no, o)| self.shape(o).map_err(|e| (*line_no, e)))
            .collect()
    }
}
