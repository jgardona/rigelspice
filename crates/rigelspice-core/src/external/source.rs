//! Reading a model file and the files it pulls in, as logical lines.

use std::io;
use std::path::{Path, PathBuf};

use thiserror::Error;

/// The most bytes read for one model file and everything it includes.
const MAX_BYTES: usize = 16 * 1024 * 1024;
/// The deepest chain of included files.
const MAX_DEPTH: usize = 10;

/// Reads whole files. Injected, so that reading is testable without a disk.
pub trait FileReader {
    /// The content of the file at `path`.
    ///
    /// # Errors
    ///
    /// Returns the operating system's error when the file cannot be read.
    fn read(&self, path: &Path) -> io::Result<Vec<u8>>;
}

/// Reads files from disk.
#[derive(Clone, Copy, Debug, Default)]
pub struct DiskReader;

impl FileReader for DiskReader {
    fn read(&self, path: &Path) -> io::Result<Vec<u8>> {
        use std::io::Read as _;
        let file = std::fs::File::open(path)?;
        if !file.metadata()?.is_file() {
            return Err(io::Error::other("not a regular file"));
        }
        let mut bytes = Vec::new();
        // One byte more than the limit shows that the file is too large.
        file.take(MAX_BYTES as u64 + 1).read_to_end(&mut bytes)?;
        Ok(bytes)
    }
}

/// Why a model file cannot be used. Every message names the file.
#[derive(Clone, Debug, PartialEq, Eq, Error)]
pub enum ModelFileError {
    /// The file cannot be read.
    #[error("cannot read {}: {reason}", .file.display())]
    Read {
        /// The file.
        file: PathBuf,
        /// The system's reason.
        reason: String,
    },
    /// The file holds binary or encrypted content.
    #[error("{} is encrypted or not a text file", .0.display())]
    NotText(PathBuf),
    /// The files include each other.
    #[error("{} includes itself", .0.display())]
    Cycle(PathBuf),
    /// Includes are nested too deeply.
    #[error("{}: files are included more than {MAX_DEPTH} deep", .0.display())]
    TooDeep(PathBuf),
    /// The files are too large together.
    #[error("{}: the model files are larger than 16 MiB", .0.display())]
    TooLarge(PathBuf),
    /// The file has sections and none was chosen.
    #[error("{}: choose one of its sections: {}", .file.display(), .sections.join(", "))]
    NeedsSection {
        /// The file.
        file: PathBuf,
        /// Its sections.
        sections: Vec<String>,
    },
    /// The section asked for is not in the file.
    #[error("{} has no section '{section}'", .file.display())]
    NoSection {
        /// The file.
        file: PathBuf,
        /// The section.
        section: String,
    },
    /// A block is not closed.
    #[error("{}: the block that starts with '{start}' is not closed", .file.display())]
    NotClosed {
        /// The file.
        file: PathBuf,
        /// The opening line.
        start: String,
    },
    /// The file holds no sub-circuit.
    #[error("{} holds no .subckt part{hint}", .file.display())]
    NoParts {
        /// The file.
        file: PathBuf,
        /// What to do instead, when the file holds models.
        hint: &'static str,
    },
}

/// The words of a line; braces and quotes keep their spaces.
pub(super) fn words(line: &str) -> Vec<&str> {
    let mut out = Vec::new();
    let mut start = None;
    let mut depth = 0usize;
    let mut quote = None;
    for (i, c) in line.char_indices() {
        match c {
            _ if quote == Some(c) => quote = None,
            _ if quote.is_some() => {}
            '"' | '\'' => quote = Some(c),
            '{' => depth += 1,
            '}' => depth = depth.saturating_sub(1),
            c if c.is_whitespace() && depth == 0 => {
                if let Some(s) = start.take() {
                    out.push(&line[s..i]);
                }
                continue;
            }
            _ => {}
        }
        start.get_or_insert(i);
    }
    if let Some(s) = start {
        out.push(&line[s..]);
    }
    out
}

/// UTF-8 text, or else the bytes read as Latin-1 (research R4).
fn decode(file: &Path, bytes: Vec<u8>) -> Result<String, ModelFileError> {
    if bytes.contains(&0) {
        return Err(ModelFileError::NotText(file.to_path_buf()));
    }
    let text = String::from_utf8(bytes)
        .unwrap_or_else(|e| e.into_bytes().into_iter().map(char::from).collect());
    let encrypted = text.lines().any(|l| {
        let l = l.trim().to_ascii_lowercase();
        l.starts_with("$cdnencstart") || l.starts_with(".prot") || l.contains("encrypted file")
    });
    if encrypted {
        return Err(ModelFileError::NotText(file.to_path_buf()));
    }
    Ok(text.trim_start_matches('\u{feff}').to_owned())
}

/// The logical lines of `text`: continuations joined, comments and blank lines removed.
fn logical(text: &str) -> Vec<String> {
    let mut out: Vec<String> = Vec::new();
    for line in text.lines() {
        let mut line = line.trim();
        if line.starts_with(['*', '$', ';']) {
            continue;
        }
        if let Some(i) = line.find(';') {
            line = &line[..i];
        }
        if let Some(i) = line.find(" $ ").or_else(|| line.find("\t$ ")) {
            line = &line[..i];
        }
        let line = line.trim_end();
        if line.is_empty() {
            continue;
        }
        match (line.strip_prefix('+'), out.last_mut()) {
            (Some(rest), Some(last)) => {
                last.push(' ');
                last.push_str(rest.trim_start());
            }
            _ => out.push(line.to_owned()),
        }
    }
    out
}

/// `text` without its title: the first line of a netlist, which SPICE never reads as an element.
/// A first line that is blank, a comment, a directive or a continuation is kept, so that a model
/// file which starts with its content loses nothing.
fn without_title(text: &str) -> &str {
    let (first, rest) = text.split_once('\n').unwrap_or((text, ""));
    match first.trim_start().chars().next() {
        None | Some('*' | '$' | ';' | '.' | '+') => text,
        Some(_) => rest,
    }
}

fn unquoted(word: &str) -> &str {
    word.trim_matches(['"', '\''])
}

struct Expansion<'a> {
    reader: &'a dyn FileReader,
    bytes: usize,
    stack: Vec<(PathBuf, Option<String>)>,
    out: Vec<String>,
}

impl Expansion<'_> {
    fn file(&mut self, path: &Path, section: Option<&str>) -> Result<(), ModelFileError> {
        let key = (path.to_path_buf(), section.map(str::to_ascii_lowercase));
        if self.stack.contains(&key) {
            return Err(ModelFileError::Cycle(path.to_path_buf()));
        }
        if self.stack.len() > MAX_DEPTH {
            return Err(ModelFileError::TooDeep(path.to_path_buf()));
        }
        let bytes = self.reader.read(path).map_err(|e| ModelFileError::Read {
            file: path.to_path_buf(),
            reason: e.to_string(),
        })?;
        self.bytes += bytes.len();
        if self.bytes > MAX_BYTES {
            return Err(ModelFileError::TooLarge(path.to_path_buf()));
        }
        let text = decode(path, bytes)?;
        // Only the file the user chose has a title; an included file is all content.
        let lines = logical(if self.stack.is_empty() {
            without_title(&text)
        } else {
            &text
        });
        self.stack.push(key);
        let folder = path.parent().unwrap_or(Path::new(""));
        let mut open: Option<String> = None;
        let mut sections = Vec::new();
        let mut found = section.is_none();
        for line in lines {
            let w = words(&line);
            let head = w.first().map(|s| s.to_ascii_lowercase());
            match (head.as_deref(), w.len()) {
                (Some(".lib"), 2) => {
                    let name = w[1].to_owned();
                    found |= section.is_some_and(|s| s.eq_ignore_ascii_case(&name));
                    sections.push(name.clone());
                    open = Some(name);
                    continue;
                }
                (Some(".endl"), _) => {
                    open = None;
                    continue;
                }
                _ => {}
            }
            let wanted = match (&open, section) {
                (None, _) => true,
                (Some(o), Some(s)) => o.eq_ignore_ascii_case(s),
                (Some(_), None) => false,
            };
            if !wanted {
                continue;
            }
            match (head.as_deref(), w.len()) {
                (Some(".include" | ".inc"), 2..) => {
                    // A quoted path may hold spaces; an unquoted one is the rest of the line.
                    let rest = line.trim_start()[w[0].len()..].trim();
                    self.file(&folder.join(unquoted(rest)), None)?;
                }
                (Some(".lib"), 3..) => {
                    self.file(&folder.join(unquoted(w[1])), Some(w[2]))?;
                }
                _ => self.out.push(line.clone()),
            }
        }
        self.stack.pop();
        if !found {
            return Err(ModelFileError::NoSection {
                file: path.to_path_buf(),
                section: section.unwrap_or_default().to_owned(),
            });
        }
        // Only the file the user chose asks for a section.
        if self.stack.is_empty() && section.is_none() && !sections.is_empty() {
            return Err(ModelFileError::NeedsSection {
                file: path.to_path_buf(),
                sections,
            });
        }
        Ok(())
    }
}

/// The logical lines of the file at `path` with its includes expanded.
pub(super) fn expand(
    reader: &dyn FileReader,
    path: &Path,
    section: Option<&str>,
) -> Result<Vec<String>, ModelFileError> {
    let mut expansion = Expansion {
        reader,
        bytes: 0,
        stack: Vec::new(),
        out: Vec::new(),
    };
    expansion.file(path, section)?;
    Ok(expansion.out)
}

/// How a circuit in `folder` holds the path of a model file: relative when the file is below
/// that folder.
pub fn relative_source(file: &Path, folder: Option<&Path>) -> String {
    folder
        .filter(|f| !f.as_os_str().is_empty())
        .and_then(|f| file.strip_prefix(f).ok())
        .unwrap_or(file)
        .display()
        .to_string()
}

/// The file that the path `source` of a circuit in `folder` names.
pub fn resolve_source(source: &str, folder: Option<&Path>) -> PathBuf {
    let path = Path::new(source);
    match folder {
        Some(folder) if path.is_relative() => folder.join(path),
        _ => path.to_path_buf(),
    }
}
