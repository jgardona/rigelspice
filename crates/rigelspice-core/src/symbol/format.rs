//! The `.rsym` file (contracts/symbol-file.md): one symbol as JSON.

use std::io::{self, Read as _};
use std::path::{Path, PathBuf};

use serde::{Deserialize, Serialize};
use serde_json::Value as Json;
use thiserror::Error;

use super::{Item, Pin, Symbol, SymbolError};

/// The `format` of a symbol file.
const FORMAT: &str = "rigelspice-symbol";
/// The highest version this build reads.
pub const VERSION: u64 = 1;
/// The largest symbol file, in bytes.
pub const MAX_BYTES: usize = 1024 * 1024;
/// The extension of symbol files.
pub const EXTENSION: &str = "rsym";

/// Why a symbol file cannot be read.
#[derive(Clone, Debug, PartialEq, Eq, Error)]
pub enum SymbolFormatError {
    /// The file is over the limit.
    #[error("the file is larger than 1 MiB")]
    TooLarge,
    /// The content is not a symbol.
    #[error("this is not a RigelSpice symbol: {0}")]
    NotSymbol(String),
    /// The file was written by a newer RigelSpice.
    #[error("symbol version {0} is newer than this RigelSpice supports ({VERSION})")]
    Newer(u64),
    /// A value is outside its limits.
    #[error(transparent)]
    Invalid(#[from] SymbolError),
}

/// Why a symbol file cannot be read or written. Every message names the file.
#[derive(Clone, Debug, PartialEq, Eq, Error)]
pub enum SymbolFileError {
    /// The file cannot be read or written.
    #[error("{}: {message}", .path.display())]
    Io {
        /// The file.
        path: PathBuf,
        /// The system's reason.
        message: String,
    },
    /// The content cannot be used.
    #[error("{}: {source}", .path.display())]
    Format {
        /// The file.
        path: PathBuf,
        /// What is wrong.
        source: SymbolFormatError,
    },
}

/// The fields in the order they are written.
#[derive(Serialize)]
struct Written<'a> {
    format: &'a str,
    version: u64,
    name: &'a str,
    description: &'a str,
    pins: &'a [Pin],
    items: &'a [Item],
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Read {
    #[serde(rename = "format")]
    _format: String,
    #[serde(rename = "version")]
    _version: u64,
    name: String,
    description: String,
    pins: Vec<Pin>,
    items: Vec<Item>,
}

fn written(symbol: &Symbol) -> Written<'_> {
    Written {
        format: FORMAT,
        version: VERSION,
        name: &symbol.name,
        description: &symbol.description,
        pins: &symbol.pins,
        items: &symbol.items,
    }
}

/// The text of a symbol file. The same symbol always gives the same text.
pub fn to_text(symbol: &Symbol) -> String {
    // Strings, numbers and lists cannot fail to serialize.
    let mut text = serde_json::to_string_pretty(&written(symbol)).unwrap_or_default();
    text.push('\n');
    text
}

/// The symbol as a JSON value, for embedding in a circuit file.
pub fn to_value(symbol: &Symbol) -> Json {
    serde_json::to_value(written(symbol)).unwrap_or_default()
}

/// The symbol of a JSON value, validated.
///
/// # Errors
///
/// Returns [`SymbolFormatError`].
pub fn from_value(value: Json) -> Result<Symbol, SymbolFormatError> {
    if value.get("format").and_then(Json::as_str) != Some(FORMAT) {
        return Err(SymbolFormatError::NotSymbol(
            "it does not say it is one".to_owned(),
        ));
    }
    match value.get("version").and_then(Json::as_u64) {
        Some(version) if version > VERSION => return Err(SymbolFormatError::Newer(version)),
        _ => {}
    }
    let read: Read =
        serde_json::from_value(value).map_err(|e| SymbolFormatError::NotSymbol(e.to_string()))?;
    let symbol = Symbol {
        name: read.name,
        description: read.description,
        items: read.items,
        pins: read.pins,
    };
    symbol.validate()?;
    Ok(symbol)
}

/// The symbol of the text of a symbol file.
///
/// # Errors
///
/// Returns [`SymbolFormatError`].
pub fn from_text(text: &str) -> Result<Symbol, SymbolFormatError> {
    if text.len() > MAX_BYTES {
        return Err(SymbolFormatError::TooLarge);
    }
    let value = serde_json::from_str(text.trim_start_matches('\u{feff}'))
        .map_err(|e| SymbolFormatError::NotSymbol(e.to_string()))?;
    from_value(value)
}

/// Reads the symbol file at `path`, at most [`MAX_BYTES`] of it.
///
/// # Errors
///
/// Returns [`SymbolFileError`].
pub fn load(path: &Path) -> Result<Symbol, SymbolFileError> {
    let io_error = |e: io::Error| SymbolFileError::Io {
        path: path.to_path_buf(),
        message: e.to_string(),
    };
    let format_error = |source| SymbolFileError::Format {
        path: path.to_path_buf(),
        source,
    };
    let file = std::fs::File::open(path).map_err(io_error)?;
    if !file.metadata().map_err(io_error)?.is_file() {
        return Err(io_error(io::Error::other("not a regular file")));
    }
    let mut bytes = Vec::new();
    // One byte more than the limit shows that the file is too large.
    file.take(MAX_BYTES as u64 + 1)
        .read_to_end(&mut bytes)
        .map_err(io_error)?;
    if bytes.len() > MAX_BYTES {
        return Err(format_error(SymbolFormatError::TooLarge));
    }
    let text = String::from_utf8(bytes)
        .map_err(|_| format_error(SymbolFormatError::NotSymbol("it is not text".to_owned())))?;
    from_text(&text).map_err(format_error)
}

/// Writes `symbol` to `path` atomically.
///
/// # Errors
///
/// Returns [`SymbolFileError`] when the symbol is not valid or the file cannot be written; an
/// existing file is then unchanged.
pub fn save(symbol: &Symbol, path: &Path) -> Result<(), SymbolFileError> {
    symbol.validate().map_err(|e| SymbolFileError::Format {
        path: path.to_path_buf(),
        source: e.into(),
    })?;
    let io_error = |e: io::Error| SymbolFileError::Io {
        path: path.to_path_buf(),
        message: e.to_string(),
    };
    let mut name = path.file_name().unwrap_or_default().to_os_string();
    name.push(".tmp");
    let tmp = path.with_file_name(name);
    std::fs::write(&tmp, to_text(symbol)).map_err(io_error)?;
    if let Err(e) = std::fs::rename(&tmp, path) {
        let _ = std::fs::remove_file(&tmp);
        return Err(io_error(e));
    }
    Ok(())
}
