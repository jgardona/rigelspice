//! The parameters of the file components (feature 023, data-model.md): components whose
//! behavior comes from a model file or from typed entries.

use std::sync::Arc;

use thiserror::Error;

use super::Terminal;
use crate::external::{ExternalDefinition, PortList};
use crate::gallery::GallerySymbol;
use crate::geometry::GridPoint;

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
        symbol: &'static str,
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

/// A SPICE library device: a part of a model file, drawn as a box or a gallery symbol.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct LibraryDevice {
    definition: Option<Arc<ExternalDefinition>>,
    params: Vec<(String, String)>,
    symbol: Option<&'static str>,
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

    /// The gallery symbol, or `None` for the box.
    pub fn symbol(&self) -> Option<&'static GallerySymbol> {
        self.symbol.and_then(crate::gallery::find)
    }

    /// For each terminal of the gallery symbol, the index of its pin; empty for the box.
    pub fn assignment(&self) -> &[usize] {
        &self.assignment
    }

    pub(super) fn terminals(&self) -> &[Terminal] {
        &self.layout
    }

    fn arrange(&mut self) {
        let pins = self.definition.as_ref().map_or(&[][..], |d| d.pins());
        self.layout = box_layout(pins);
        if let Some(symbol) = self.symbol() {
            for (&pin, &(x, y)) in self.assignment.iter().zip(symbol.terminals) {
                if let Some(terminal) = self.layout.get_mut(pin) {
                    terminal.offset = GridPoint::new(x, y);
                }
            }
        }
    }

    /// Takes a part. A symbol stays while the number of pins does; otherwise the box returns.
    pub fn set_definition(&mut self, definition: Arc<ExternalDefinition>) {
        if self
            .symbol()
            .is_some_and(|s| s.terminals.len() != definition.pins().len())
        {
            self.symbol = None;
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
        self.symbol = None;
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
        let definition = self.definition.as_ref().ok_or(FileParamError::NoPart)?;
        let pins = definition.pins();
        if symbol.terminals.len() != pins.len() || assignment.len() != pins.len() {
            return Err(FileParamError::WrongSymbol {
                symbol: symbol.id,
                terminals: symbol.terminals.len(),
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
        self.symbol = Some(symbol.id);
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
