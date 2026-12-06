//! ngspice netlists: generation from a schematic, line reading, element parsing, and import of
//! hand-written netlists with automatic placement.

pub mod elements;
mod external;
pub mod import;
pub mod layout;
pub mod magnetic;
pub mod names;
mod parts;
pub mod reader;
pub mod writer;

pub use external::ExternalSection;
pub use import::{ImportError, ImportReport, import};
pub use parts::{PartSection, PartUse};
pub use writer::{GenerateError, MeterReading, Netlist, generate, generate_lenient};
