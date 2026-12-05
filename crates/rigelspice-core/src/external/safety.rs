//! Content that must never reach the simulator from a model file (research R5).

use super::source::words;

/// XSPICE model types that run programs, load code or read further files.
const REFUSED_TYPES: [&str; 7] = [
    "d_process",
    "d_cosim",
    "d_source",
    "d_state",
    "filesource",
    "table2d",
    "table3d",
];

/// The directives a sub-circuit may hold. Anything else is left out.
const BLOCK_DIRECTIVES: [&str; 9] = [
    ".subckt", ".ends", ".model", ".param", ".func", ".if", ".elseif", ".else", ".endif",
];

/// Why a line may not be copied, if it may not.
pub(super) fn refusal(line: &str) -> Option<String> {
    let mut w = words(line).into_iter();
    if !w.next()?.eq_ignore_ascii_case(".model") {
        return None;
    }
    let rest: Vec<&str> = w.collect();
    let rest = rest.join(" ");
    let kind = rest
        .split(|c: char| c.is_whitespace() || c == '(')
        .filter(|t| !t.is_empty())
        .nth(1)?
        .to_ascii_lowercase();
    REFUSED_TYPES
        .contains(&kind.as_str())
        .then(|| format!("it uses a '{kind}' model, which runs programs or reads further files"))
}

/// Whether a line inside a sub-circuit may be copied.
pub(super) fn allowed_in_block(line: &str) -> bool {
    let first = words(line).first().map(|w| w.to_ascii_lowercase());
    first.is_none_or(|w| !w.starts_with('.') || BLOCK_DIRECTIVES.contains(&w.as_str()))
}
