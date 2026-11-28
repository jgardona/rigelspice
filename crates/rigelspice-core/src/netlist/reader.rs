//! Logical line reader for ngspice netlists (contracts/netlist-import.md, "Line reader").

/// Prefix of RigelSpice annotation comment lines.
pub const ANNOTATION_PREFIX: &str = "*@rigel ";

/// One logical line of a netlist (continuations already joined).
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Line {
    /// A `*@rigel {json}` annotation; `json` is the text after the prefix.
    Annotation {
        /// JSON text.
        json: String,
        /// 1-based physical line number.
        line_no: usize,
    },
    /// A `*` comment line, verbatim.
    Comment {
        /// The physical line.
        raw: String,
    },
    /// An element line.
    Element {
        /// Joined text with inline comments removed.
        text: String,
        /// Original physical lines joined with `\n`.
        raw: String,
        /// 1-based physical line number of the first line.
        line_no: usize,
    },
    /// A dot directive other than `.control`/`.end`.
    Directive {
        /// Joined text (comments kept).
        text: String,
        /// Original physical lines joined with `\n`.
        raw: String,
        /// 1-based physical line number of the first line.
        line_no: usize,
    },
    /// A `.control … .endc` or `.subckt … .ends` section, kept verbatim.
    Block {
        /// Original physical lines joined with `\n`.
        raw: String,
        /// 1-based physical line number of the opening line.
        line_no: usize,
    },
}

/// A netlist split into logical lines.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct ReadNetlist {
    /// Title (the first line, always).
    pub title: String,
    /// Logical lines after the title, up to `.end`.
    pub lines: Vec<Line>,
    /// Number of non-blank physical lines after `.end` (ignored).
    pub after_end: usize,
    /// Whether an `.end` line was found.
    pub has_end: bool,
}

/// Removes `;` comments and ` $ ` comments from an element line.
pub fn strip_inline_comment(text: &str) -> &str {
    let mut end = text.len();
    if let Some(i) = text.find(';') {
        end = end.min(i);
    }
    let bytes = text.as_bytes();
    for (i, &b) in bytes.iter().enumerate() {
        if b == b'$'
            && (i == 0 || bytes[i - 1].is_ascii_whitespace())
            && (i + 1 == bytes.len() || bytes[i + 1].is_ascii_whitespace())
        {
            end = end.min(i);
            break;
        }
    }
    text[..end].trim_end()
}

fn first_word_lower(text: &str) -> String {
    text.split_whitespace()
        .next()
        .unwrap_or("")
        .to_ascii_lowercase()
}

/// Splits netlist text into logical lines.
pub fn read(text: &str) -> ReadNetlist {
    let mut physical = text.lines();
    let title = physical.next().unwrap_or("").trim_end().to_owned();
    let mut out = ReadNetlist {
        title,
        ..ReadNetlist::default()
    };
    // Open verbatim block: raw text, start line, closing keyword, nesting depth.
    let mut block: Option<(String, usize, &str, usize)> = None;
    let mut ended = false;
    for (i, line) in physical.enumerate() {
        let line_no = i + 2;
        let line = line.trim_end_matches('\r');
        if ended {
            if !line.trim().is_empty() {
                out.after_end += 1;
            }
            continue;
        }
        if let Some((raw, _, close, depth)) = block.as_mut() {
            raw.push('\n');
            raw.push_str(line);
            let word = first_word_lower(line);
            if *close == ".ends" && word == ".subckt" {
                *depth += 1;
            } else if word == *close {
                *depth -= 1;
                if *depth == 0
                    && let Some((raw, start, _, _)) = block.take()
                {
                    out.lines.push(Line::Block {
                        raw,
                        line_no: start,
                    });
                }
            }
            continue;
        }
        let trimmed = line.trim();
        if trimmed.is_empty() {
            continue;
        }
        if let Some(rest) = trimmed.strip_prefix('+') {
            match out.lines.last_mut() {
                Some(Line::Element { text, raw, .. }) => {
                    let rest = strip_inline_comment(rest).trim();
                    if !rest.is_empty() {
                        text.push(' ');
                        text.push_str(rest);
                    }
                    raw.push('\n');
                    raw.push_str(line);
                }
                Some(Line::Directive { text, raw, .. }) => {
                    text.push(' ');
                    text.push_str(rest.trim());
                    raw.push('\n');
                    raw.push_str(line);
                }
                _ => out.lines.push(Line::Comment {
                    raw: line.to_owned(),
                }),
            }
            continue;
        }
        if let Some(json) = line.strip_prefix(ANNOTATION_PREFIX) {
            out.lines.push(Line::Annotation {
                json: json.to_owned(),
                line_no,
            });
            continue;
        }
        if trimmed.starts_with('*') {
            out.lines.push(Line::Comment {
                raw: line.to_owned(),
            });
            continue;
        }
        let word = first_word_lower(trimmed);
        if word == ".control" {
            block = Some((line.to_owned(), line_no, ".endc", 1));
            continue;
        }
        if word == ".subckt" {
            block = Some((line.to_owned(), line_no, ".ends", 1));
            continue;
        }
        if word == ".end" {
            out.has_end = true;
            ended = true;
            continue;
        }
        if trimmed.starts_with('.') {
            out.lines.push(Line::Directive {
                text: trimmed.to_owned(),
                raw: line.to_owned(),
                line_no,
            });
        } else {
            out.lines.push(Line::Element {
                text: strip_inline_comment(trimmed).to_owned(),
                raw: line.to_owned(),
                line_no,
            });
        }
    }
    if let Some((raw, start, _, _)) = block {
        out.lines.push(Line::Block {
            raw,
            line_no: start,
        });
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn title_is_always_line_one() {
        let r = read("R1 a b 1k\nR2 a b 2k\n");
        assert_eq!(r.title, "R1 a b 1k");
        assert_eq!(r.lines.len(), 1);
    }

    #[test]
    fn comments_annotations_and_blank_lines() {
        let r = read("t\n\n* plain\n*@rigel {\"j\":[1,2]}\nR1 a b 1k\n");
        assert_eq!(
            r.lines,
            vec![
                Line::Comment {
                    raw: "* plain".into()
                },
                Line::Annotation {
                    json: "{\"j\":[1,2]}".into(),
                    line_no: 4
                },
                Line::Element {
                    text: "R1 a b 1k".into(),
                    raw: "R1 a b 1k".into(),
                    line_no: 5
                },
            ]
        );
    }

    #[test]
    fn continuation_lines_join() {
        let r = read("t\nV1 a 0\n+ SIN(0 1\n+ 1k)\n.tran 1u\n+ 1m\n");
        assert_eq!(
            r.lines[0],
            Line::Element {
                text: "V1 a 0 SIN(0 1 1k)".into(),
                raw: "V1 a 0\n+ SIN(0 1\n+ 1k)".into(),
                line_no: 2
            }
        );
        assert!(matches!(&r.lines[1], Line::Directive { text, .. } if text == ".tran 1u 1m"));
    }

    #[test]
    fn inline_comments_stripped_from_elements_only() {
        let r = read("t\nR1 a b 1k ; load\nC1 a 0 1u $ cap\n.param x=1 ; keep\n");
        assert!(matches!(&r.lines[0], Line::Element { text, .. } if text == "R1 a b 1k"));
        assert!(matches!(&r.lines[1], Line::Element { text, .. } if text == "C1 a 0 1u"));
        assert!(matches!(&r.lines[2], Line::Directive { text, .. } if text == ".param x=1 ; keep"));
        assert_eq!(strip_inline_comment("V1 a 0 $5"), "V1 a 0 $5");
    }

    #[test]
    fn control_block_and_end() {
        let r = read("t\n.CONTROL\nrun\nplot v(a)\n.ENDC\nR1 a 0 1\n.End\nR9 x y 1\n\n");
        assert_eq!(
            r.lines[0],
            Line::Block {
                raw: ".CONTROL\nrun\nplot v(a)\n.ENDC".into(),
                line_no: 2
            }
        );
        assert_eq!(r.lines.len(), 2);
        assert!(r.has_end);
        assert_eq!(r.after_end, 1);
    }

    #[test]
    fn subcircuits_are_kept_as_blocks() {
        let r = read(
            "t\n.subckt outer a b\n.subckt inner x y\nR1 x y 1\n.ends\nR2 a b 1\n.ends outer\nR3 a 0 1\n",
        );
        assert_eq!(r.lines.len(), 2);
        assert!(matches!(&r.lines[0], Line::Block { raw, .. } if raw.ends_with(".ends outer")));
        assert!(matches!(&r.lines[1], Line::Element { text, .. } if text == "R3 a 0 1"));
    }

    #[test]
    fn crlf_line_endings() {
        let r = read("t\r\nR1 a b 1k\r\n.op\r\n");
        assert_eq!(r.title, "t");
        assert!(matches!(&r.lines[0], Line::Element { text, .. } if text == "R1 a b 1k"));
        assert!(matches!(&r.lines[1], Line::Directive { text, .. } if text == ".op"));
    }
}
