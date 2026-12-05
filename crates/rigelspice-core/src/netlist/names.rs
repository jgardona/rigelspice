//! Names defined by netlist directives, used to choose how element lines are written (research
//! R16 of feature 002).

use std::collections::HashSet;

use crate::schematic::Schematic;
use crate::units::Value;

use super::elements::tokenize;
use super::reader::{Line, read, strip_inline_comment};
use super::writer::{default_sense_name, text_tokens};

/// Joins `+` continuation lines and drops blank and comment lines.
fn logical_lines(text: &str) -> Vec<String> {
    let mut lines: Vec<String> = Vec::new();
    for line in text.lines() {
        let line = line.trim();
        if line.is_empty() || line.starts_with('*') {
            continue;
        }
        match (line.strip_prefix('+'), lines.last_mut()) {
            (Some(rest), Some(last)) => {
                last.push(' ');
                last.push_str(rest);
            }
            _ => lines.push(line.to_owned()),
        }
    }
    lines
}

/// Returns what each `.dc` line of a netlist sweeps first, as written, in the order of the lines:
/// the order in which ngspice returns their plots. Commands inside `.control` sections are not
/// `.dc` lines.
pub fn dc_sweep_sources(netlist: &str) -> Vec<String> {
    read(netlist)
        .lines
        .iter()
        .filter_map(|line| {
            let Line::Directive { text, .. } = line else {
                return None;
            };
            let mut words = strip_inline_comment(text).split_whitespace();
            words
                .next()
                .filter(|first| first.eq_ignore_ascii_case(".dc"))?;
            words.next().map(str::to_owned)
        })
        .collect()
}

/// Returns the lower-case names defined by the `.param` lines of `text`.
///
/// A name is the token before each `=`. Function definitions such as `f(x)={…}` are skipped.
pub fn param_names(text: &str) -> HashSet<String> {
    let mut names = HashSet::new();
    for line in logical_lines(text) {
        let tokens = tokenize(&line);
        if !tokens
            .first()
            .is_some_and(|t| t.eq_ignore_ascii_case(".param"))
        {
            continue;
        }
        for pair in tokens.windows(2) {
            if pair[1] == "=" && Value::new(pair[0].as_str()).is_name() {
                names.insert(pair[0].to_ascii_lowercase());
            }
        }
    }
    names
}

/// Returns the lower-case names defined by the `.model` lines of `text`.
pub fn model_names(text: &str) -> HashSet<String> {
    logical_lines(text)
        .iter()
        .filter_map(|line| {
            let tokens = tokenize(line);
            tokens
                .first()
                .is_some_and(|t| t.eq_ignore_ascii_case(".model"))
                .then(|| tokens.get(1).map(|n| n.to_ascii_lowercase()))
                .flatten()
        })
        .collect()
}

/// Returns the lower-case names defined by the `.subckt` lines of `text`.
pub fn subcircuit_names(text: &str) -> HashSet<String> {
    logical_lines(text)
        .iter()
        .filter_map(|line| {
            let tokens = tokenize(line);
            tokens
                .first()
                .is_some_and(|t| t.eq_ignore_ascii_case(".subckt"))
                .then(|| tokens.get(1).map(|n| n.to_ascii_lowercase()))
                .flatten()
        })
        .collect()
}

/// The names that the text blocks of a schematic define.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct DefinedNames {
    /// `.param` names, lower case.
    pub params: HashSet<String>,
    /// `.model` names, lower case.
    pub models: HashSet<String>,
    /// `.subckt` names, lower case.
    pub subcircuits: HashSet<String>,
}

impl DefinedNames {
    /// Collects the names defined by every text block.
    pub fn of(s: &Schematic) -> Self {
        let mut names = Self::default();
        for block in &s.text_blocks {
            names.params.extend(param_names(&block.text));
            names.models.extend(model_names(&block.text));
            names.subcircuits.extend(subcircuit_names(&block.text));
        }
        names
    }

    /// Returns `true` when `value` is a parameter name that cannot be mistaken for a model
    /// reference: defined by `.param` and not by `.model`.
    pub fn is_parameter(&self, value: &Value) -> bool {
        let key = value.as_str().to_ascii_lowercase();
        value.is_name() && self.params.contains(&key) && !self.models.contains(&key)
    }
}

/// Allocates the names of generated definitions, so that a name RigelSpice makes up never
/// repeats a user's name (research R7 of feature 002). Names are compared ignoring case.
#[derive(Clone, Debug)]
pub struct NameAllocator {
    taken: HashSet<String>,
    /// Words that text blocks use without defining an element of that name.
    mentioned: HashSet<String>,
}

impl NameAllocator {
    /// Starts with every text block token and designator of `s` taken.
    pub fn new(s: &Schematic) -> Self {
        // The first word of a line can define an element.
        let mut taken: HashSet<String> = s
            .text_blocks
            .iter()
            .flat_map(|t| t.text.lines())
            .filter_map(|line| line.split_whitespace().next())
            .map(str::to_ascii_lowercase)
            .collect();
        let mentioned = text_tokens(s);
        taken.extend(
            s.components
                .iter()
                .filter_map(|c| c.designator.as_ref())
                .map(|d| d.as_str().to_ascii_lowercase()),
        );
        taken.extend(s.sense_names().map(str::to_ascii_lowercase));
        // An external model name belongs to the user, even when no line here defines it.
        taken.extend(
            s.components
                .iter()
                .filter_map(|c| c.params.external_model())
                .map(|name| name.as_str().to_ascii_lowercase()),
        );
        Self { taken, mentioned }
    }

    /// Takes a name that something else in the netlist uses.
    pub fn reserve(&mut self, name: &str) {
        self.taken.insert(name.to_ascii_lowercase());
    }

    /// Returns `base`, or `base` with the first free suffix `_2`, `_3`, …, and takes it.
    pub fn allocate(&mut self, base: &str) -> String {
        self.first_free(base, true)
    }

    /// As [`Self::allocate`], for the element of a part that scripts read by its name, as that
    /// of a meter: a text block that only mentions the name does not take it.
    pub fn allocate_element(&mut self, base: &str) -> String {
        self.first_free(base, false)
    }

    fn first_free(&mut self, base: &str, avoid_mentions: bool) -> String {
        let mut name = base.to_owned();
        let mut suffix = 1u32;
        while (avoid_mentions && self.mentioned.contains(&name.to_ascii_lowercase()))
            || !self.taken.insert(name.to_ascii_lowercase())
        {
            suffix += 1;
            name = format!("{base}_{suffix}");
        }
        name
    }
}

/// Forgets kept sense source names that are the ones the writer would choose anyway, so that
/// they follow the component when it is renamed.
pub fn normalize_sense_names(s: &mut Schematic) {
    // Candidates in the order in which the writer allocates names.
    let mut candidates: Vec<(Option<u32>, String, usize)> = s
        .components
        .iter()
        .enumerate()
        .filter_map(|(i, c)| {
            let designator = c.designator.as_ref()?;
            let base = default_sense_name(designator.as_str()).to_ascii_lowercase();
            let kept = c.params.sense_name()?.as_str().to_ascii_lowercase();
            kept.starts_with(&base).then(|| {
                (
                    designator.number(),
                    designator.as_str().to_ascii_lowercase(),
                    i,
                )
            })
        })
        .collect();
    candidates.sort_by_key(|(number, name, _)| {
        (
            name.chars().next(),
            number.unwrap_or(u32::MAX),
            name.clone(),
        )
    });
    let kept: Vec<_> = candidates
        .iter()
        .map(|&(_, _, i)| {
            let name = s.components[i].params.sense_name().cloned();
            s.components[i].params.set_sense(None);
            (i, name)
        })
        .collect();
    let mut names = NameAllocator::new(s);
    for (i, name) in kept {
        let Some(designator) = s.components[i].designator.clone() else {
            continue;
        };
        let default = names.allocate(&default_sense_name(designator.as_str()));
        if let Some(name) = name
            && !name.eq_ignore_case(&default)
        {
            s.components[i].params.set_sense(Some(name));
        }
    }
}

#[cfg(test)]
mod tests {
    #[test]
    fn what_the_dc_lines_sweep() {
        let netlist = ".dc title V9 is not a directive\n\
                       R1 a 0 1k\n\
                       .dc v1 5 0 -0.05\n\
                       * .dc V8 0 1 1\n\
                       .DC\n\
                       + I2 0 1m 0.1m V3 0 1 1 ; two sources: the first is the X axis\n\
                       .control\n\
                       dc v7 0 1 1\n\
                       .endc\n\
                       .dc temp 0 50 25\n\
                       .dcfoo V6 0 1 1\n\
                       .dc\n\
                       .end\n\
                       .dc V5 0 1 1\n";
        assert_eq!(super::dc_sweep_sources(netlist), ["v1", "I2", "temp"]);
        assert!(super::dc_sweep_sources("").is_empty());
    }

    use super::*;

    fn sorted(set: HashSet<String>) -> Vec<String> {
        let mut v: Vec<String> = set.into_iter().collect();
        v.sort();
        v
    }

    #[test]
    fn params_from_every_form() {
        let text = "* .param no=1\n.PARAM A=1 b = {a*2}\n+ C=b\n.param f(x)={x} d=1\n.op";
        assert_eq!(sorted(param_names(text)), ["a", "b", "c", "d"]);
    }

    #[test]
    fn models_are_named() {
        let text = ".model Dm D(is=1f)\n.model rm\n+ R rsh=1\nR1 a b model";
        assert_eq!(sorted(model_names(text)), ["dm", "rm"]);
    }

    #[test]
    fn allocator_avoids_text_tokens_and_designators() {
        use crate::geometry::{GridPoint, Orientation};
        use crate::schematic::edit::{add_text_block, place_component};
        use crate::schematic::{ComponentKind, TextOrigin};

        let mut s = Schematic::default();
        place_component(
            &mut s,
            ComponentKind::Resistor,
            GridPoint::new(0, 0),
            Orientation::default(),
        );
        add_text_block(
            &mut s,
            GridPoint::new(0, 9),
            ".model SW_S1 SW\n.ic v(sw_s1_2)=0",
            TextOrigin::User,
        );
        let mut names = NameAllocator::new(&s);
        assert_eq!(names.allocate("sw_S2"), "sw_S2");
        assert_eq!(names.allocate("sw_S1"), "sw_S1_3");
        assert_eq!(names.allocate("r1"), "r1_2", "a designator");
        // An allocated name is taken.
        assert_eq!(names.allocate("SW_S2"), "SW_S2_2");
    }

    #[test]
    fn subcircuit_names_are_found() {
        let text =
            "* .subckt no\n.SUBCKT Amp in out\nR1 in out 1\n.ends\n.subckt\n+ second a\n.ends";
        assert_eq!(
            subcircuit_names(text),
            ["amp", "second"].map(String::from).into()
        );
    }

    #[test]
    fn parameters_lose_to_models() {
        let names = DefinedNames {
            params: ["a", "b"].map(String::from).into(),
            models: ["b"].map(String::from).into(),
            subcircuits: HashSet::new(),
        };
        assert!(names.is_parameter(&Value::new("A")));
        assert!(!names.is_parameter(&Value::new("b")));
        assert!(!names.is_parameter(&Value::new("c")));
        assert!(!names.is_parameter(&Value::new("{a}")));
    }
}
