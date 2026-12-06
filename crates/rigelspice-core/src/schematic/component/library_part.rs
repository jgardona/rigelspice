//! A part of the component model library, as a component and a circuit file keep it (feature
//! 010, data-model.md, "LibraryPart").

use thiserror::Error;

use super::ModelName;

/// The node name of the circuit's reference node.
const GROUND: &str = "0";

/// The symbol a library part belongs to.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum PartSymbol {
    /// General-purpose diode.
    Diode,
    /// Zener diode.
    Zener,
    /// Schottky diode.
    Schottky,
    /// Light-emitting diode.
    Led,
    /// NPN bipolar transistor.
    Npn,
    /// PNP bipolar transistor.
    Pnp,
    /// N-channel MOS transistor.
    Nmos,
    /// P-channel MOS transistor.
    Pmos,
    /// N-channel JFET.
    Njf,
    /// P-channel JFET.
    Pjf,
    /// Op-amp with supply terminals.
    OpAmp,
}

impl PartSymbol {
    /// Every symbol.
    pub const ALL: [PartSymbol; 11] = [
        PartSymbol::Diode,
        PartSymbol::Zener,
        PartSymbol::Schottky,
        PartSymbol::Led,
        PartSymbol::Npn,
        PartSymbol::Pnp,
        PartSymbol::Nmos,
        PartSymbol::Pmos,
        PartSymbol::Njf,
        PartSymbol::Pjf,
        PartSymbol::OpAmp,
    ];

    /// The text form used in library data and circuit files.
    pub fn as_str(self) -> &'static str {
        match self {
            PartSymbol::Diode => "diode",
            PartSymbol::Zener => "zener",
            PartSymbol::Schottky => "schottky",
            PartSymbol::Led => "led",
            PartSymbol::Npn => "npn",
            PartSymbol::Pnp => "pnp",
            PartSymbol::Nmos => "nmos",
            PartSymbol::Pmos => "pmos",
            PartSymbol::Njf => "njf",
            PartSymbol::Pjf => "pjf",
            PartSymbol::OpAmp => "opamp",
        }
    }

    /// Reads the text form.
    pub fn parse(text: &str) -> Option<Self> {
        Self::ALL.into_iter().find(|s| s.as_str() == text)
    }

    /// The names of the terminals a part of this symbol connects.
    pub fn terminals(self) -> &'static [&'static str] {
        match self {
            PartSymbol::Diode | PartSymbol::Zener | PartSymbol::Schottky | PartSymbol::Led => {
                &["a", "k"]
            }
            PartSymbol::Npn | PartSymbol::Pnp => &["c", "b", "e"],
            PartSymbol::Nmos | PartSymbol::Pmos | PartSymbol::Njf | PartSymbol::Pjf => {
                &["d", "g", "s"]
            }
            PartSymbol::OpAmp => &["inp", "inn", "out", "vp", "vn"],
        }
    }
}

/// How a part is instantiated in a netlist.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum PartForm {
    /// A device element with a `.model` definition.
    Device,
    /// An `X` element with a `.subckt` definition.
    Subcircuit,
}

impl PartForm {
    /// The text form used in library data and circuit files.
    pub fn as_str(self) -> &'static str {
        match self {
            PartForm::Device => "device",
            PartForm::Subcircuit => "subcircuit",
        }
    }

    /// Reads the text form.
    pub fn parse(text: &str) -> Option<Self> {
        [PartForm::Device, PartForm::Subcircuit]
            .into_iter()
            .find(|f| f.as_str() == text)
    }

    /// The directive that starts a definition of this form.
    fn head(self) -> &'static str {
        match self {
            PartForm::Device => ".model",
            PartForm::Subcircuit => ".subckt",
        }
    }
}

/// One node of a part's element line.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum PartNode {
    /// The reference node.
    Ground,
    /// The node connected to the component terminal of this name.
    Terminal(&'static str),
}

impl PartNode {
    /// The text form: `0` or the terminal name.
    pub fn as_str(self) -> &'static str {
        match self {
            PartNode::Ground => GROUND,
            PartNode::Terminal(name) => name,
        }
    }
}

/// Why the fields do not describe a usable part.
#[derive(Clone, Debug, PartialEq, Eq, Error)]
pub enum PartError {
    /// The library or part name is empty.
    #[error("a library part needs a library name and a part name")]
    Unnamed,
    /// The definition name is not a model name.
    #[error("'{0}' is not a valid model name")]
    BadModel(String),
    /// A node is neither ground nor a terminal of the symbol.
    #[error("'{node}' is not a terminal of a {symbol} part")]
    UnknownNode {
        /// The offending node.
        node: String,
        /// The symbol of the part.
        symbol: &'static str,
    },
    /// A terminal of the symbol is not on the element line.
    #[error("terminal '{terminal}' of a {symbol} part is missing")]
    MissingNode {
        /// The missing terminal.
        terminal: &'static str,
        /// The symbol of the part.
        symbol: &'static str,
    },
    /// A device element line names ground itself.
    #[error("only a sub-circuit part may connect a node to ground")]
    GroundInDevice,
    /// An op-amp described as a device.
    #[error("an op-amp part must be a sub-circuit")]
    DeviceOpAmp,
    /// Text that would span or break netlist lines.
    #[error("a part must not hold line breaks inside a line")]
    LineBreak,
    /// The definition is not exactly one block of the expected form and name.
    #[error("the definition of '{model}' {problem}")]
    BadDefinition {
        /// The definition name.
        model: String,
        /// What is wrong.
        problem: &'static str,
    },
    /// The part is offered to a component of another symbol.
    #[error("a {part} part does not fit a {component}")]
    WrongSymbol {
        /// The symbol of the part.
        part: &'static str,
        /// The component it was offered to.
        component: &'static str,
    },
}

/// The unchecked fields of a part, as read from library data or a circuit file.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct PartFields {
    /// Name of the library group.
    pub library: String,
    /// Part name.
    pub name: String,
    /// The symbol the part belongs to.
    pub symbol: PartSymbol,
    /// How it is instantiated.
    pub form: PartForm,
    /// Name of the definition.
    pub model: String,
    /// Element line nodes: `0` or terminal names.
    pub nodes: Vec<String>,
    /// Text after the definition name on the element line.
    pub instance: String,
    /// The SPICE lines of the definition.
    pub definition: Vec<String>,
}

/// A validated library part.
///
/// Invariants: the names are not empty; `nodes` holds every terminal of the symbol and nothing
/// but those and, for a sub-circuit, ground; `definition` is exactly one top-level block of the
/// form, named `model`, without file references.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct LibraryPart {
    library: String,
    name: String,
    symbol: PartSymbol,
    form: PartForm,
    model: ModelName,
    nodes: Vec<PartNode>,
    instance: String,
    definition: Vec<String>,
}

/// The first two words of a definition line, the first in lower case. Comment, continuation and
/// empty lines give `None`.
fn words(line: &str) -> Option<(String, Option<&str>)> {
    let line = line.trim_start();
    if line.starts_with(['*', '+']) {
        return None;
    }
    let mut words = line.split_whitespace();
    let first = words.next()?.to_ascii_lowercase();
    // A name may be followed by its parameter list without a space.
    let second = words.next().map(|w| w.split('(').next().unwrap_or(w));
    Some((first, second))
}

/// The indexes of the top-level head line and, for a sub-circuit, of the line that closes it.
fn block_lines(
    definition: &[String],
    form: PartForm,
    model: &ModelName,
) -> Result<(usize, Option<usize>), PartError> {
    let bad = |problem| PartError::BadDefinition {
        model: model.to_string(),
        problem,
    };
    let mut depth = 0usize;
    let mut head = None;
    let mut end = None;
    for (i, line) in definition.iter().enumerate() {
        let Some((first, second)) = words(line) else {
            continue;
        };
        if matches!(first.as_str(), ".include" | ".inc" | ".lib") {
            return Err(bad("refers to a file"));
        }
        let opens = first == ".subckt";
        if depth == 0 {
            if first != ".subckt" && first != ".model" {
                return Err(bad("has a line outside its block"));
            }
            if head.is_some() {
                return Err(bad("has more than one top-level block"));
            }
            if first != form.head() {
                return Err(bad("does not fit the form of the part"));
            }
            if !second.is_some_and(|name| model.eq_ignore_case(name)) {
                return Err(bad("has another name"));
            }
            head = Some(i);
        }
        if opens {
            depth += 1;
        } else if first == ".ends" {
            depth = depth
                .checked_sub(1)
                .ok_or_else(|| bad("closes a block that is not open"))?;
            if depth == 0 {
                end = Some(i);
            }
        }
    }
    if depth != 0 {
        return Err(bad("is not closed"));
    }
    head.map(|head| (head, end)).ok_or_else(|| bad("is empty"))
}

/// Replaces the second word of `line`, up to a parameter list, with `name`.
fn rename_word(line: &str, name: &str) -> String {
    let start_of = |text: &str| text.len() - text.trim_start().len();
    let first = start_of(line);
    let after_first = line[first..]
        .find(char::is_whitespace)
        .map_or(line.len(), |i| first + i);
    let second = after_first + start_of(&line[after_first..]);
    let after_second = line[second..]
        .find(|c: char| c.is_whitespace() || c == '(')
        .map_or(line.len(), |i| second + i);
    format!("{}{name}{}", &line[..second], &line[after_second..])
}

impl LibraryPart {
    /// Validates the fields of a part.
    ///
    /// # Errors
    ///
    /// Returns the first rule of [`PartError`] that the fields break.
    pub fn new(fields: PartFields) -> Result<Self, PartError> {
        let PartFields {
            library,
            name,
            symbol,
            form,
            model,
            nodes,
            instance,
            definition,
        } = fields;
        if library.trim().is_empty() || name.trim().is_empty() {
            return Err(PartError::Unnamed);
        }
        let model = ModelName::new(&model).map_err(|_| PartError::BadModel(model.clone()))?;
        if symbol == PartSymbol::OpAmp && form != PartForm::Subcircuit {
            return Err(PartError::DeviceOpAmp);
        }
        let broken = |text: &String| text.contains(['\n', '\r']);
        if broken(&library) || broken(&name) || broken(&instance) || definition.iter().any(broken) {
            return Err(PartError::LineBreak);
        }
        let nodes = nodes
            .into_iter()
            .map(|node| {
                if node == GROUND {
                    return match form {
                        PartForm::Subcircuit => Ok(PartNode::Ground),
                        PartForm::Device => Err(PartError::GroundInDevice),
                    };
                }
                symbol
                    .terminals()
                    .iter()
                    .find(|t| **t == node)
                    .map(|t| PartNode::Terminal(t))
                    .ok_or(PartError::UnknownNode {
                        node,
                        symbol: symbol.as_str(),
                    })
            })
            .collect::<Result<Vec<_>, _>>()?;
        if let Some(terminal) = symbol
            .terminals()
            .iter()
            .find(|t| !nodes.contains(&PartNode::Terminal(t)))
        {
            return Err(PartError::MissingNode {
                terminal,
                symbol: symbol.as_str(),
            });
        }
        block_lines(&definition, form, &model)?;
        Ok(Self {
            library,
            name,
            symbol,
            form,
            model,
            nodes,
            instance,
            definition,
        })
    }

    /// Name of the library group.
    pub fn library(&self) -> &str {
        &self.library
    }

    /// Part name.
    pub fn name(&self) -> &str {
        &self.name
    }

    /// The symbol the part belongs to.
    pub fn symbol(&self) -> PartSymbol {
        self.symbol
    }

    /// How it is instantiated.
    pub fn form(&self) -> PartForm {
        self.form
    }

    /// Name of the definition.
    pub fn model(&self) -> &ModelName {
        &self.model
    }

    /// Element line nodes.
    pub fn nodes(&self) -> &[PartNode] {
        &self.nodes
    }

    /// Text after the definition name on the element line; may be empty.
    pub fn instance(&self) -> &str {
        &self.instance
    }

    /// The SPICE lines of the definition.
    pub fn definition(&self) -> &[String] {
        &self.definition
    }

    /// The definition under another name: its head line, and the line closing it when that
    /// repeats the name.
    pub fn definition_as(&self, name: &str) -> Vec<String> {
        let mut lines = self.definition.clone();
        // The definition was validated on construction, so its block is found again.
        if let Ok((head, end)) = block_lines(&self.definition, self.form, &self.model) {
            if let Some(line) = lines.get_mut(head) {
                *line = rename_word(line, name);
            }
            if let Some(line) = end.and_then(|i| lines.get_mut(i))
                && words(line).and_then(|(_, second)| second.map(|n| self.model.eq_ignore_case(n)))
                    == Some(true)
            {
                *line = rename_word(line, name);
            }
        }
        lines
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn lines(text: &str) -> Vec<String> {
        text.lines().map(str::to_owned).collect()
    }

    fn diode() -> PartFields {
        PartFields {
            library: "Diodes".into(),
            name: "1N4148".into(),
            symbol: PartSymbol::Diode,
            form: PartForm::Device,
            model: "Diodes_1N4148".into(),
            nodes: vec!["a".into(), "k".into()],
            instance: String::new(),
            definition: lines(".MODEL Diodes_1N4148 D (Is=222P N=1.65)"),
        }
    }

    fn zener() -> PartFields {
        PartFields {
            library: "Z-Diodes".into(),
            name: "1N746".into(),
            symbol: PartSymbol::Zener,
            form: PartForm::Subcircuit,
            model: "Z_Diodes_1N746".into(),
            nodes: vec!["0".into(), "k".into(), "a".into()],
            instance: String::new(),
            definition: lines(
                "* a comment\n.SUBCKT Z_Diodes_1N746  gnd _net0 _net1\nDD1 _net1 _net0 DMOD\n\
                 .MODEL DMOD D(Is=1E-11\n+ N=1.27)\n.subckt inner x y\nR1 x y 1\n.ends inner\n\
                 .ENDS Z_Diodes_1N746",
            ),
        }
    }

    fn problem(fields: PartFields) -> PartError {
        LibraryPart::new(fields).unwrap_err()
    }

    #[test]
    fn valid_parts() {
        let part = LibraryPart::new(diode()).unwrap();
        assert_eq!(
            part.nodes(),
            [PartNode::Terminal("a"), PartNode::Terminal("k")]
        );
        let part = LibraryPart::new(zener()).unwrap();
        assert_eq!(part.nodes()[0], PartNode::Ground);
        assert_eq!(part.model().as_str(), "Z_Diodes_1N746");
        // Bulk tied to the source names a terminal twice.
        let mos = PartFields {
            symbol: PartSymbol::Nmos,
            nodes: ["d", "g", "s", "s"].map(String::from).to_vec(),
            model: "m".into(),
            definition: lines(".model m VDMOS(nchan)"),
            ..diode()
        };
        assert!(LibraryPart::new(mos).is_ok());
    }

    #[test]
    fn names_and_nodes_are_checked() {
        let mut f = diode();
        f.library = " ".into();
        assert_eq!(problem(f), PartError::Unnamed);
        let mut f = diode();
        f.model = "a b".into();
        assert!(matches!(problem(f), PartError::BadModel(_)));
        let mut f = diode();
        f.nodes = vec!["a".into(), "c".into()];
        assert!(matches!(problem(f), PartError::UnknownNode { .. }));
        let mut f = diode();
        f.nodes = vec!["a".into()];
        assert!(matches!(
            problem(f),
            PartError::MissingNode { terminal: "k", .. }
        ));
        let mut f = diode();
        f.nodes.push("0".into());
        assert_eq!(problem(f), PartError::GroundInDevice);
        let mut f = diode();
        f.symbol = PartSymbol::OpAmp;
        assert_eq!(problem(f), PartError::DeviceOpAmp);
        let mut f = diode();
        f.instance = "x\n.end".into();
        assert_eq!(problem(f), PartError::LineBreak);
    }

    #[test]
    fn the_definition_is_one_block_of_its_name() {
        for text in [
            "",
            "* only a comment",
            ".model other D",
            ".model Diodes_1N4148 D\n.model second D",
            ".model Diodes_1N4148 D\n.end",
            ".model Diodes_1N4148 D\n.include \"x.cir\"",
            ".model Diodes_1N4148 D\nR1 a 0 1",
            ".subckt Diodes_1N4148 a k\n.ends",
        ] {
            let mut f = diode();
            f.definition = lines(text);
            assert!(
                matches!(problem(f), PartError::BadDefinition { .. }),
                "{text:?}"
            );
        }
        for text in [
            ".subckt Z_Diodes_1N746 a k",
            ".subckt Z_Diodes_1N746 a k\n.ends\n.ends",
            ".subckt Z_Diodes_1N746 a k\n.lib file\n.ends",
        ] {
            let mut f = zener();
            f.definition = lines(text);
            assert!(
                matches!(problem(f), PartError::BadDefinition { .. }),
                "{text:?}"
            );
        }
    }

    #[test]
    fn a_definition_can_take_another_name() {
        let part = LibraryPart::new(zener()).unwrap();
        let renamed = part.definition_as("Z_2");
        assert_eq!(renamed[1], ".SUBCKT Z_2  gnd _net0 _net1");
        assert_eq!(renamed.last().unwrap(), ".ENDS Z_2");
        assert_eq!(renamed[7], ".ends inner");
        assert_eq!(renamed.len(), part.definition().len());

        let mut f = diode();
        f.definition = lines(".model Diodes_1N4148(D)");
        f.definition = lines("  .MODEL\tDiodes_1N4148 D(Is=1)");
        let part = LibraryPart::new(f).unwrap();
        assert_eq!(part.definition_as("d2"), ["  .MODEL\td2 D(Is=1)"]);
    }

    #[test]
    fn text_forms_read_back() {
        for symbol in PartSymbol::ALL {
            assert_eq!(PartSymbol::parse(symbol.as_str()), Some(symbol));
        }
        assert_eq!(PartForm::parse("device"), Some(PartForm::Device));
        assert_eq!(PartForm::parse("other"), None);
    }
}
