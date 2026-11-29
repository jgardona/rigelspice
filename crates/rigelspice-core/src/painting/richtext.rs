//! The notation of painted text, as Qucs-S shows it: `\name` for special characters, `_{..}` for
//! subscripts and `^{..}` for superscripts.
//!
//! The table of special characters is translated from `qucs/mnemo.cpp` of Qucs-S, and the way
//! runs are found follows `misc::draw_richtext` in `qucs/misc.cpp`. The notice of `mnemo.cpp`:
//!
//! Copyright (C) 2005 by Michael Margraf.
//!
//! This program is free software; you can redistribute it and/or modify it under the terms of the
//! GNU General Public License as published by the Free Software Foundation; either version 2 of
//! the License, or (at your option) any later version.

/// The special characters by name, in the order of Qucs-S: the first name that matches wins, so
/// `int` and `infty` come before `in`.
pub const SPECIAL_CHARACTERS: [(&str, char); 58] = [
    ("alpha", '\u{03B1}'),
    ("beta", '\u{03B2}'),
    ("gamma", '\u{03B3}'),
    ("delta", '\u{03B4}'),
    ("epsilon", '\u{03B5}'),
    ("zeta", '\u{03B6}'),
    ("eta", '\u{03B7}'),
    ("theta", '\u{03B8}'),
    ("iota", '\u{03B9}'),
    ("kappa", '\u{03BA}'),
    ("lambda", '\u{03BB}'),
    ("mu", '\u{03BC}'),
    ("nu", '\u{03BD}'),
    ("xi", '\u{03BE}'),
    ("pi", '\u{03C0}'),
    ("rho", '\u{03C1}'),
    ("sigma", '\u{03C3}'),
    ("tau", '\u{03C4}'),
    ("upsilon", '\u{03C5}'),
    ("phi", '\u{03C6}'),
    ("chi", '\u{03C7}'),
    ("psi", '\u{03C8}'),
    ("omega", '\u{03C9}'),
    ("varpi", '\u{03D6}'),
    ("varrho", '\u{03F1}'),
    ("Gamma", '\u{0393}'),
    ("Delta", '\u{0394}'),
    ("Theta", '\u{0398}'),
    ("Lambda", '\u{039B}'),
    ("Xi", '\u{039E}'),
    ("Pi", '\u{03A0}'),
    ("Sigma", '\u{03A3}'),
    ("Upsilon", '\u{03A5}'),
    ("Phi", '\u{03A6}'),
    ("Psi", '\u{03A8}'),
    ("Omega", '\u{03A9}'),
    ("textmu", '\u{00B5}'),
    ("cdot", '\u{00B7}'),
    ("times", '\u{00D7}'),
    ("pm", '\u{00B1}'),
    ("mp", '\u{2213}'),
    ("partial", '\u{2202}'),
    ("nabla", '\u{2207}'),
    ("infty", '\u{221E}'),
    ("int", '\u{222B}'),
    ("approx", '\u{2248}'),
    ("neq", '\u{2260}'),
    ("in", '\u{220A}'),
    ("leq", '\u{2264}'),
    ("geq", '\u{2265}'),
    ("sim", '\u{223C}'),
    ("propto", '\u{221D}'),
    ("onehalf", '\u{00BD}'),
    ("onequarter", '\u{00BC}'),
    ("twosuperior", '\u{00B2}'),
    ("threesuperior", '\u{00B3}'),
    ("diameter", '\u{00F8}'),
    ("ohm", '\u{03A9}'),
];

/// Replaces each `\name` by its character. A backslash that starts no name stays.
pub fn expand(text: &str) -> String {
    let mut parts = text.split('\\');
    let mut out = parts.next().unwrap_or_default().to_owned();
    for part in parts {
        let found = SPECIAL_CHARACTERS
            .iter()
            .find_map(|&(name, c)| part.strip_prefix(name).map(|rest| (c, rest)));
        match found {
            Some((c, rest)) => {
                out.push(c);
                out.push_str(rest);
            }
            None => {
                out.push('\\');
                out.push_str(part);
            }
        }
    }
    out
}

/// Where a run of characters stands.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum RunKind {
    /// On the line.
    Normal,
    /// Smaller and lower.
    Subscript,
    /// Smaller and higher.
    Superscript,
}

/// Characters shown the same way.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Run {
    /// The characters.
    pub text: String,
    /// Where they stand.
    pub kind: RunKind,
}

/// The runs of one line, from left to right.
pub type Line = Vec<Run>;

fn parse_line(mut rest: &str) -> Line {
    let mut runs = Line::new();
    let mut push = |text: &str, kind| {
        if !text.is_empty() {
            runs.push(Run {
                text: text.to_owned(),
                kind,
            });
        }
    };
    while !rest.is_empty() {
        let marker = rest.find(['_', '^']).unwrap_or(rest.len());
        let (normal, marked) = rest.split_at(marker);
        push(normal, RunKind::Normal);
        let mut characters = marked.chars();
        let Some(sign) = characters.next() else {
            break;
        };
        let kind = if sign == '_' {
            RunKind::Subscript
        } else {
            RunKind::Superscript
        };
        let after = characters.as_str();
        rest = if let Some(braced) = after.strip_prefix('{') {
            // Without the closing brace the run takes the rest of the line.
            let (inside, after) = braced.split_once('}').unwrap_or((braced, ""));
            push(inside, kind);
            after
        } else {
            // One character; a marker at the very end shows nothing.
            let length = after.chars().next().map_or(0, char::len_utf8);
            let (one, after) = after.split_at(length);
            push(one, kind);
            after
        };
    }
    runs
}

/// Splits text into lines of runs. Special characters are not replaced; use [`expand`] first.
pub fn parse(text: &str) -> Vec<Line> {
    text.split('\n')
        .map(|line| parse_line(line.strip_suffix('\r').unwrap_or(line)))
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn runs(text: &str) -> Vec<(String, RunKind)> {
        parse_line(text)
            .into_iter()
            .map(|r| (r.text, r.kind))
            .collect()
    }

    fn run(text: &str, kind: RunKind) -> (String, RunKind) {
        (text.to_owned(), kind)
    }

    #[test]
    fn names_become_characters() {
        assert_eq!(expand(r"\tau = R C"), "τ = R C");
        assert_eq!(expand(r"\int \infty \in"), "∫ ∞ ∊");
        assert_eq!(expand(r"\ohm\Omega\omega"), "ΩΩω");
        // The name may be followed by letters.
        assert_eq!(expand(r"\muF"), "μF");
        assert_eq!(expand(r"\unknown \\pi \"), "\\unknown \\π \\");
        assert_eq!(expand("plain"), "plain");
    }

    #[test]
    fn every_name_is_reached() {
        for (name, c) in SPECIAL_CHARACTERS {
            assert_eq!(expand(&format!("\\{name}")), c.to_string(), "{name}");
        }
    }

    #[test]
    fn subscripts_and_superscripts() {
        use RunKind::*;
        assert_eq!(
            runs("R_{out} x^2+1"),
            [
                run("R", Normal),
                run("out", Subscript),
                run(" x", Normal),
                run("2", Superscript),
                run("+1", Normal),
            ]
        );
        assert_eq!(
            runs("a_τ^{b"),
            [run("a", Normal), run("τ", Subscript), run("b", Superscript)]
        );
        assert_eq!(runs("end_"), [run("end", Normal)]);
        assert_eq!(runs("^{}x"), [run("x", Normal)]);
        assert!(runs("").is_empty());
    }

    #[test]
    fn newlines_split_lines() {
        let lines = parse("one\r\n\ntwo_2");
        assert_eq!(lines.len(), 3);
        assert_eq!(lines[0][0].text, "one");
        assert!(lines[1].is_empty());
        assert_eq!(lines[2].len(), 2);
    }
}
