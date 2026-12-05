//! External model files and typed device descriptions, for the file components (feature 023,
//! contracts/model-files.md).
//!
//! A model file is read once. Only the definitions a chosen part needs are copied into the
//! circuit, and nothing that can run a program, load code or read a further file is copied
//! (research R5).

mod definition;
mod parse;
mod ports;
mod safety;
mod source;

pub use definition::{DefinitionError, ExternalDefinition, ModelFile, PartSummary};
pub use ports::{Port, PortList, PortListError};
pub use source::{DiskReader, FileReader, ModelFileError, relative_source, resolve_source};

/// The line that opens the external definitions of a netlist. The ngspice adapter moves what
/// stands between this line and [`EXTERNAL_END`] into an included file (research R3).
pub const EXTERNAL_BEGIN: &str = "* --- rigelspice external definitions ---";
/// The line that closes the external definitions of a netlist.
pub const EXTERNAL_END: &str = "* --- end of rigelspice external definitions ---";
