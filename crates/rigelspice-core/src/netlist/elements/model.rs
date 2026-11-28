//! Parsing of `.model` lines.

use std::collections::HashMap;

use super::tokenize;

/// A parsed `.model` line.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Model {
    /// Model name, as written.
    pub name: String,
    /// Model type, upper case (`SW`, `CSW`, `D`, …).
    pub kind: String,
    /// Parameters with lower-case keys, values as written.
    pub params: Vec<(String, String)>,
}

/// Parses a `.model name type(params)` line. Returns `None` when it is not a well-formed model.
pub fn parse_model(text: &str) -> Option<Model> {
    let tokens = tokenize(text);
    if !tokens.first()?.eq_ignore_ascii_case(".model") {
        return None;
    }
    let name = tokens.get(1)?.clone();
    let kind = tokens.get(2)?.to_ascii_uppercase();
    let rest: Vec<&String> = tokens[3..]
        .iter()
        .filter(|t| *t != "(" && *t != ")")
        .collect();
    let mut params = Vec::new();
    let mut i = 0;
    while i < rest.len() {
        if rest.get(i + 1).is_some_and(|t| *t == "=") {
            params.push((rest[i].to_ascii_lowercase(), rest.get(i + 2)?.to_string()));
            i += 3;
        } else {
            return None;
        }
    }
    Some(Model { name, kind, params })
}

/// Returns the parameters of `model` when every one of them is in `allowed`.
pub(super) fn model_params(model: &Model, allowed: &[&str]) -> Option<HashMap<String, String>> {
    let mut out = HashMap::new();
    for (k, v) in &model.params {
        if !allowed.contains(&k.as_str()) {
            return None;
        }
        out.insert(k.clone(), v.clone());
    }
    Some(out)
}
