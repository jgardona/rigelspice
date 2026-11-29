//! The font sizes chosen in the desktop's settings. Only KDE is read (spec 005, FR-019,
//! research R9).

use std::path::{Path, PathBuf};

/// Interface points in one typographic point of KDE: 96 to the inch against 72. The window system
/// scales interface points to the display.
const PER_POINT: f32 = 96.0 / 72.0;

/// KDE's own sizes, in its points, for settings that no file holds.
const DEFAULT_GENERAL: f32 = 10.0;
const DEFAULT_FIXED: f32 = 10.0;
const DEFAULT_SMALLEST: f32 = 8.0;

/// The name of KDE's settings file in each configuration directory.
const FILE: &str = "kdeglobals";

/// Font sizes of the desktop, in interface points.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct FontSizes {
    /// The general font.
    pub general: f32,
    /// The fixed-width font.
    pub fixed: f32,
    /// The smallest readable font.
    pub smallest: f32,
}

/// Reads the font sizes of this desktop; `None` when it is not KDE.
pub fn kde_font_sizes() -> Option<FontSizes> {
    kde_font_sizes_with(
        |name| std::env::var(name).ok(),
        |path| std::fs::read_to_string(path).ok(),
    )
}

/// Like [`kde_font_sizes`], with the environment variables and the files given by the caller:
/// `env` returns the value of a variable and `read` the text of a file, `None` when there is none.
///
/// The user's settings come first, then those of the system's configuration directories, key by
/// key. A key that none of them holds takes KDE's default.
pub fn kde_font_sizes_with(
    env: impl Fn(&str) -> Option<String>,
    read: impl Fn(&Path) -> Option<String>,
) -> Option<FontSizes> {
    let desktops = env("XDG_CURRENT_DESKTOP")?;
    if !desktops
        .split(':')
        .any(|name| name.eq_ignore_ascii_case("KDE"))
    {
        return None;
    }
    let files: Vec<String> = config_directories(env)
        .iter()
        .filter_map(|directory| read(&directory.join(FILE)))
        .collect();
    let size = |key: &str, default: f32| {
        files
            .iter()
            .find_map(|text| size_of(text, key))
            .unwrap_or(default * PER_POINT)
    };
    Some(FontSizes {
        general: size("font", DEFAULT_GENERAL),
        fixed: size("fixed", DEFAULT_FIXED),
        smallest: size("smallestReadableFont", DEFAULT_SMALLEST),
    })
}

/// The configuration directories of the XDG base directory specification, the user's first.
/// Relative paths are ignored, as it demands.
fn config_directories(env: impl Fn(&str) -> Option<String>) -> Vec<PathBuf> {
    let set = |name: &str| env(name).filter(|value| !value.is_empty());
    let user = set("XDG_CONFIG_HOME")
        .map(PathBuf::from)
        .or_else(|| set("HOME").map(|home| Path::new(&home).join(".config")));
    let system = set("XDG_CONFIG_DIRS").unwrap_or_else(|| "/etc/xdg".to_owned());
    user.into_iter()
        .chain(system.split(':').map(PathBuf::from))
        .filter(|directory| directory.is_absolute())
        .collect()
}

/// A name without the markers, such as `[$i]`, that KDE adds to groups and keys.
fn unmarked(name: &str) -> &str {
    name.split_once("[$").map_or(name, |(name, _)| name).trim()
}

/// The size in interface points that the `[General]` group of a settings file gives for `key`.
fn size_of(text: &str, key: &str) -> Option<f32> {
    let mut general = false;
    for line in text.lines().map(str::trim) {
        if line.starts_with('[') {
            general = unmarked(line) == "[General]";
        } else if general
            && let Some((name, value)) = line.split_once('=')
            && unmarked(name.trim()) == key
        {
            return font_size(value);
        }
    }
    None
}

/// The size of a font written as `family,point size,pixel size,…`: the point size where it is
/// given, otherwise the pixel size.
fn font_size(font: &str) -> Option<f32> {
    let mut fields = font.split(',').skip(1);
    let mut number = || {
        fields
            .next()
            .and_then(|field| field.trim().parse::<f32>().ok())
            .filter(|size| size.is_finite() && *size > 0.0)
    };
    let points = number();
    let pixels = number();
    points.map(|size| size * PER_POINT).or(pixels)
}
