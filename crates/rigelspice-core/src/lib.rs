//! GUI-free core of RigelSpice.
//!
//! This crate holds every behavior of the RigelSpice circuit editor that can be tested without a
//! graphical user interface: the schematic model, connectivity extraction, ngspice netlist
//! generation and import, the document file format, pre-simulation checks, the simulator port
//! with its ngspice child-process adapter, the ngspice raw file reader, signal units and math,
//! plot measurements, spectra, data export and the component model library.
//!
//! The crate deliberately has no dependency on any GUI toolkit, so the compiler enforces that the
//! domain does not depend on the user interface.

pub mod check;
pub mod connectivity;
pub mod document;
pub mod export;
pub mod external;
pub mod gallery;
pub mod geometry;
pub mod history;
pub mod library;
pub mod measure;
pub mod netlist;
pub mod painting;
pub mod schematic;
pub mod signal;
pub mod sim;
pub mod spectrum;
pub mod symbol;
pub mod units;
