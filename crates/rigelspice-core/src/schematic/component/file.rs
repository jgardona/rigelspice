//! The parameters of the file components (feature 023, data-model.md): components whose
//! behavior comes from a model file or from typed entries.

use std::sync::Arc;

use thiserror::Error;

use super::Terminal;
use crate::external::{ExternalDefinition, PortList};
use crate::gallery::GallerySymbol;
use crate::geometry::GridPoint;
use crate::symbol::{Symbol, UNITS_PER_GRID};

/// The most pins of a generic device.
pub const MAX_GENERIC_PINS: u8 = 64;
/// Half the width of the generated box, in grid units.
pub const BOX_HALF_WIDTH: i32 = 3;
/// The x distance of the box terminals from the origin.
const LEAD: i32 = 4;

/// Why an entry of a file component is not accepted.
#[derive(Clone, Debug, PartialEq, Eq, Error)]
pub enum FileParamError {
    /// A parameter name or value cannot stand on a netlist line.
    #[error("parameter '{0}' needs a name and a value without spaces; use {{…}} for an expression")]
    BadParam(String),
    /// A gallery symbol with another number of terminals.
    #[error("the symbol '{symbol}' has {terminals} terminals and the part {pins} pins")]
    WrongSymbol {
        /// The symbol.
        symbol: String,
        /// Its terminals.
        terminals: usize,
        /// The pins of the part.
        pins: usize,
    },
    /// A pin is on no terminal or on two.
    #[error("pin '{0}' must be assigned to exactly one terminal")]
    BadAssignment(String),
    /// No part has been chosen.
    #[error("choose a part first")]
    NoPart,
    /// The number of pins is out of range.
    #[error("a generic device has 1 to {MAX_GENERIC_PINS} pins")]
    BadPinCount,
    /// The element letter is not a letter.
    #[error("the element letter is one letter from A to Z")]
    BadLetter,
    /// A symbol that breaks its own rules.
    #[error("the symbol cannot be used: {0}")]
    BadSymbol(#[from] crate::symbol::SymbolError),
    /// Text that would break the netlist line.
    #[error("the text must be a single line without ';'")]
    BadText,
    /// A model name that is none.
    #[error("enter the name of a .model, without spaces")]
    BadModel,
}

/// The terminals of a generated box: pins alternate left and right, two units apart (research
/// R8).
fn box_layout(names: &[String]) -> Vec<Terminal> {
    let rows = names.len().div_ceil(2) as i32;
    names
        .iter()
        .enumerate()
        .map(|(i, name)| {
            let x = if i % 2 == 0 { -LEAD } else { LEAD };
            let y = 2 * (i / 2) as i32 - (rows - 1);
            Terminal {
                name: name.clone().into(),
                offset: GridPoint::new(x, y),
            }
        })
        .collect()
}

fn single_line(text: &str) -> bool {
    !text.contains(['\n', '\r', ';'])
}

/// Whether `value` may follow `name=` on a netlist line.
fn valid_param(name: &str, value: &str) -> bool {
    let braced = value.starts_with('{') && value.ends_with('}');
    name.starts_with(|c: char| c.is_ascii_alphabetic() || c == '_')
        && name.chars().all(|c| c.is_ascii_alphanumeric() || c == '_')
        && !value.is_empty()
        && single_line(value)
        && (braced || !value.contains(char::is_whitespace))
}

/// How a library device is drawn.
#[derive(Clone, Debug, Default, PartialEq)]
pub enum SymbolChoice {
    /// The generated box.
    #[default]
    Box,
    /// A symbol of the gallery.
    Gallery(&'static GallerySymbol),
    /// The device's own copy of a symbol from a symbol file.
    File(Arc<Symbol>),
}

// The coordinates of the gallery symbols are constants, none of which is NaN.
impl Eq for SymbolChoice {}

impl SymbolChoice {
    /// The number of pins the symbol has; the box fits any part.
    fn terminals(&self) -> Option<usize> {
        match self {
            SymbolChoice::Box => None,
            SymbolChoice::Gallery(s) => Some(s.terminals.len()),
            SymbolChoice::File(s) => Some(s.pins.len()),
        }
    }
}

/// The part pin of each symbol pin when a symbol is first applied to a part with `pins`: by name
/// when the symbol's pin names, ignoring case, are distinct and are exactly the part's, and by
/// position otherwise.
pub fn default_assignment(symbol: &Symbol, pins: &[String]) -> Vec<usize> {
    let by_name: Option<Vec<usize>> = symbol
        .pins
        .iter()
        .map(|p| pins.iter().position(|n| n.eq_ignore_ascii_case(&p.name)))
        .collect();
    match by_name {
        Some(found) if found.len() == pins.len() && (0..pins.len()).all(|i| found.contains(&i)) => {
            found
        }
        _ => (0..symbol.pins.len().min(pins.len())).collect(),
    }
}

/// A SPICE library device: a part of a model file, drawn as a box or a symbol.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct LibraryDevice {
    definition: Option<Arc<ExternalDefinition>>,
    params: Vec<(String, String)>,
    symbol: SymbolChoice,
    /// For each symbol terminal, the index of its pin.
    assignment: Vec<usize>,
    /// The terminals in pin order.
    layout: Vec<Terminal>,
}

impl LibraryDevice {
    /// The chosen part.
    pub fn definition(&self) -> Option<&Arc<ExternalDefinition>> {
        self.definition.as_ref()
    }

    /// The entered parameters.
    pub fn params(&self) -> &[(String, String)] {
        &self.params
    }

    /// The gallery symbol, when the device is drawn with one.
    pub fn symbol(&self) -> Option<&'static GallerySymbol> {
        match self.symbol {
            SymbolChoice::Gallery(symbol) => Some(symbol),
            _ => None,
        }
    }

    /// The symbol from a file, when the device is drawn with one.
    pub fn file_symbol(&self) -> Option<&Arc<Symbol>> {
        match &self.symbol {
            SymbolChoice::File(symbol) => Some(symbol),
            _ => None,
        }
    }

    /// How the device is drawn.
    pub fn choice(&self) -> &SymbolChoice {
        &self.symbol
    }

    /// For each terminal of the symbol, the index of its pin; empty for the box.
    pub fn assignment(&self) -> &[usize] {
        &self.assignment
    }

    pub(super) fn terminals(&self) -> &[Terminal] {
        &self.layout
    }

    fn arrange(&mut self) {
        let pins = self.definition.as_ref().map_or(&[][..], |d| d.pins());
        self.layout = box_layout(pins);
        let offsets: Vec<(i32, i32)> = match &self.symbol {
            SymbolChoice::Box => return,
            SymbolChoice::Gallery(symbol) => symbol.terminals.to_vec(),
            SymbolChoice::File(symbol) => symbol
                .pins
                .iter()
                .map(|p| (p.at.x / UNITS_PER_GRID, p.at.y / UNITS_PER_GRID))
                .collect(),
        };
        for (&pin, (x, y)) in self.assignment.iter().zip(offsets) {
            if let Some(terminal) = self.layout.get_mut(pin) {
                terminal.offset = GridPoint::new(x, y);
            }
        }
    }

    /// Takes a part. A symbol stays while the number of pins does; otherwise the box returns.
    pub fn set_definition(&mut self, definition: Arc<ExternalDefinition>) {
        if self
            .symbol
            .terminals()
            .is_some_and(|n| n != definition.pins().len())
        {
            self.symbol = SymbolChoice::Box;
            self.assignment.clear();
        }
        self.definition = Some(definition);
        self.arrange();
    }

    /// Sets the parameters.
    ///
    /// # Errors
    ///
    /// Returns [`FileParamError::BadParam`]; the parameters are then unchanged.
    pub fn set_params(&mut self, params: Vec<(String, String)>) -> Result<(), FileParamError> {
        if let Some((name, _)) = params.iter().find(|(n, v)| !valid_param(n, v)) {
            return Err(FileParamError::BadParam(name.clone()));
        }
        self.params = params;
        Ok(())
    }

    /// Draws the part as the box.
    pub fn use_box(&mut self) {
        self.symbol = SymbolChoice::Box;
        self.assignment.clear();
        self.arrange();
    }

    /// Draws the part with a gallery symbol. `assignment` gives the pin of each terminal.
    ///
    /// # Errors
    ///
    /// Returns [`FileParamError`] without a part, for another number of terminals, or when a
    /// pin is not assigned exactly once; the device is then unchanged.
    pub fn set_symbol(
        &mut self,
        symbol: &'static GallerySymbol,
        assignment: Vec<usize>,
    ) -> Result<(), FileParamError> {
        self.apply(symbol.id, SymbolChoice::Gallery(symbol), assignment)
    }

    /// Draws the part with a copy of a symbol from a file. `assignment` gives the part pin of
    /// each symbol pin.
    ///
    /// # Errors
    ///
    /// Returns [`FileParamError`] as [`set_symbol`](Self::set_symbol) does, and for a symbol
    /// that is not valid.
    pub fn set_file_symbol(
        &mut self,
        symbol: Arc<Symbol>,
        assignment: Vec<usize>,
    ) -> Result<(), FileParamError> {
        symbol.validate()?;
        let name = symbol.name.clone();
        self.apply(&name, SymbolChoice::File(symbol), assignment)
    }

    fn apply(
        &mut self,
        name: &str,
        choice: SymbolChoice,
        assignment: Vec<usize>,
    ) -> Result<(), FileParamError> {
        let definition = self.definition.as_ref().ok_or(FileParamError::NoPart)?;
        let pins = definition.pins();
        let terminals = choice.terminals().unwrap_or(pins.len());
        if terminals != pins.len() || assignment.len() != pins.len() {
            return Err(FileParamError::WrongSymbol {
                symbol: name.to_owned(),
                terminals,
                pins: pins.len(),
            });
        }
        if let Some((_, pin)) = pins
            .iter()
            .enumerate()
            .find(|(i, _)| assignment.iter().filter(|&&a| a == *i).count() != 1)
        {
            return Err(FileParamError::BadAssignment(pin.clone()));
        }
        self.symbol = choice;
        self.assignment = assignment;
        self.arrange();
        Ok(())
    }
}

/// A netlist file as one block.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct NetlistBlock {
    definition: Option<Arc<ExternalDefinition>>,
    layout: Vec<Terminal>,
}

impl NetlistBlock {
    /// The wrapped file.
    pub fn definition(&self) -> Option<&Arc<ExternalDefinition>> {
        self.definition.as_ref()
    }

    /// Takes a wrapped file; its pins are the terminals.
    pub fn set_definition(&mut self, definition: Arc<ExternalDefinition>) {
        self.layout = box_layout(definition.pins());
        self.definition = Some(definition);
    }

    pub(super) fn terminals(&self) -> &[Terminal] {
        &self.layout
    }
}

/// A SPICE generic device: any element letter, nodes, model and parameters.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct GenericDevice {
    letter: char,
    model: String,
    params: String,
    layout: Vec<Terminal>,
}

fn numbered(pins: u8) -> Vec<String> {
    (1..=pins).map(|n| n.to_string()).collect()
}

impl Default for GenericDevice {
    /// Three pins and the letter `Z`, as in Qucs-S.
    fn default() -> Self {
        Self {
            letter: 'Z',
            model: String::new(),
            params: String::new(),
            layout: box_layout(&numbered(3)),
        }
    }
}

impl GenericDevice {
    /// Validates the entries.
    ///
    /// # Errors
    ///
    /// Returns [`FileParamError`].
    pub fn new(pins: u8, letter: char, model: &str, params: &str) -> Result<Self, FileParamError> {
        if pins == 0 || pins > MAX_GENERIC_PINS {
            return Err(FileParamError::BadPinCount);
        }
        if !letter.is_ascii_alphabetic() {
            return Err(FileParamError::BadLetter);
        }
        if !single_line(model) || !single_line(params) {
            return Err(FileParamError::BadText);
        }
        Ok(Self {
            letter: letter.to_ascii_uppercase(),
            model: model.trim().to_owned(),
            params: params.trim().to_owned(),
            layout: box_layout(&numbered(pins)),
        })
    }

    /// The number of pins.
    pub fn pins(&self) -> u8 {
        u8::try_from(self.layout.len()).unwrap_or(MAX_GENERIC_PINS)
    }

    /// The element letter.
    pub fn letter(&self) -> char {
        self.letter
    }

    /// The model reference, possibly empty.
    pub fn model(&self) -> &str {
        &self.model
    }

    /// The parameter text, possibly empty.
    pub fn params(&self) -> &str {
        &self.params
    }

    pub(super) fn terminals(&self) -> &[Terminal] {
        &self.layout
    }
}

/// An XSPICE generic device: a code model given by its port list and model name.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct XspiceDevice {
    ports: PortList,
    model: String,
    layout: Vec<Terminal>,
}

impl Default for XspiceDevice {
    /// Two voltage ports, as in Qucs-S.
    fn default() -> Self {
        Self::new("v,v", "generic_model").expect("the default port list is valid")
    }
}

impl XspiceDevice {
    /// Validates the entries.
    ///
    /// # Errors
    ///
    /// Returns [`FileParamError`] for a bad model name, or the message of the port list.
    pub fn new(ports: &str, model: &str) -> Result<Self, XspiceError> {
        let ports = PortList::parse(ports)?;
        let model = model.trim();
        if model.is_empty() || !single_line(model) || model.contains(char::is_whitespace) {
            return Err(FileParamError::BadModel.into());
        }
        Ok(Self {
            layout: box_layout(&ports.terminal_names()),
            ports,
            model: model.to_owned(),
        })
    }

    /// The port list.
    pub fn ports(&self) -> &PortList {
        &self.ports
    }

    /// The model name.
    pub fn model(&self) -> &str {
        &self.model
    }

    pub(super) fn terminals(&self) -> &[Terminal] {
        &self.layout
    }
}

/// Why the entries of an XSPICE device are not accepted.
#[derive(Clone, Debug, PartialEq, Eq, Error)]
pub enum XspiceError {
    /// The port list.
    #[error(transparent)]
    Ports(#[from] crate::external::PortListError),
    /// The model name.
    #[error(transparent)]
    Param(#[from] FileParamError),
}
