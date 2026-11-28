//! Reading and atomically writing document files. All text handling is delegated to
//! [`super::format`].

use std::path::{Path, PathBuf};

use thiserror::Error;

use super::Document;
use super::format::{FormatError, LoadWarning, from_text, to_text};
use crate::netlist::ImportReport;

/// Errors of document file access. Every variant names the file (FR-033).
#[derive(Clone, Debug, PartialEq, Eq, Error)]
pub enum DocumentIoError {
    /// The file could not be read or written.
    #[error("{}: {message}", .path.display())]
    Io {
        /// The file.
        path: PathBuf,
        /// The operating system's message.
        message: String,
    },
    /// The file is not UTF-8 text.
    #[error("{}: the file is not UTF-8 text", .path.display())]
    NotUtf8 {
        /// The file.
        path: PathBuf,
    },
    /// The file content could not be interpreted.
    #[error("{}: {source}", .path.display())]
    Format {
        /// The file.
        path: PathBuf,
        /// The format error.
        source: FormatError,
    },
}

/// A loaded document with the problems found while loading.
#[derive(Clone, Debug)]
pub struct LoadOutcome {
    /// The document.
    pub document: Document,
    /// Non-fatal problems.
    pub warnings: Vec<LoadWarning>,
    /// Present when the file was a foreign netlist.
    pub import_report: Option<ImportReport>,
}

fn temp_path(path: &Path) -> PathBuf {
    let mut name = path
        .file_name()
        .map(|n| n.to_os_string())
        .unwrap_or_default();
    name.push(".tmp");
    path.with_file_name(name)
}

/// Saves `doc` to `path` atomically: the text is written to `<file>.tmp` in the same directory
/// and renamed over the target. On success the document is marked saved; on failure the
/// original file is untouched and the document stays dirty.
///
/// # Errors
///
/// Returns [`DocumentIoError::Io`] when writing or renaming fails.
pub fn save(doc: &mut Document, path: &Path) -> Result<(), DocumentIoError> {
    let io_err = |e: std::io::Error| DocumentIoError::Io {
        path: path.to_path_buf(),
        message: e.to_string(),
    };
    let text = to_text(&doc.schematic);
    let tmp = temp_path(path);
    std::fs::write(&tmp, text).map_err(io_err)?;
    if let Err(e) = std::fs::rename(&tmp, path) {
        let _ = std::fs::remove_file(&tmp);
        return Err(io_err(e));
    }
    doc.mark_saved(path);
    Ok(())
}

/// Loads a document file. Foreign netlists are imported.
///
/// # Errors
///
/// Returns [`DocumentIoError`] when the file cannot be read, is not UTF-8, or has an
/// unsupported format.
pub fn load(path: &Path) -> Result<LoadOutcome, DocumentIoError> {
    let bytes = std::fs::read(path).map_err(|e| DocumentIoError::Io {
        path: path.to_path_buf(),
        message: e.to_string(),
    })?;
    let text = String::from_utf8(bytes).map_err(|_| DocumentIoError::NotUtf8 {
        path: path.to_path_buf(),
    })?;
    let parsed = from_text(&text).map_err(|source| DocumentIoError::Format {
        path: path.to_path_buf(),
        source,
    })?;
    Ok(LoadOutcome {
        document: Document::from_loaded(parsed.schematic, Some(path.to_path_buf())),
        warnings: parsed.warnings,
        import_report: parsed.import_report,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn temp_path_is_next_to_target() {
        assert_eq!(
            temp_path(Path::new("/a/b/c.cir")),
            PathBuf::from("/a/b/c.cir.tmp")
        );
    }
}
