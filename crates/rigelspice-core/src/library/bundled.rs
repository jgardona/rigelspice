//! The library data built into the program. The files are written by the generator
//! (`examples/model_library`); see `library/NOTICE.md` for their source and license.

use super::{LibraryError, ModelLibrary};

/// One text per Qucs-S library.
const FILES: [&str; 20] = [
    include_str!("../../library/BJT_Darlington.json"),
    include_str!("../../library/BJT_Extended.json"),
    include_str!("../../library/Diodes.json"),
    include_str!("../../library/DiodesSchottky.json"),
    include_str!("../../library/Diodes_Extended.json"),
    include_str!("../../library/GeDiodes.json"),
    include_str!("../../library/LEDs.json"),
    include_str!("../../library/MOSFETs.json"),
    include_str!("../../library/NMOSFETs.json"),
    include_str!("../../library/OpAmp_140.json"),
    include_str!("../../library/OpAmp_544.json"),
    include_str!("../../library/PIN_Diodes.json"),
    include_str!("../../library/PMOSFETs.json"),
    include_str!("../../library/SpiceOpamp.json"),
    include_str!("../../library/Transistors.json"),
    include_str!("../../library/VDMOS.json"),
    include_str!("../../library/VDMOS_IR.json"),
    include_str!("../../library/Varactor.json"),
    include_str!("../../library/Varactor_RF.json"),
    include_str!("../../library/Z-Diodes.json"),
];

impl ModelLibrary {
    /// Reads the library built into the program. Reading takes a while, so an application with a
    /// user interface calls it away from the interface.
    ///
    /// # Errors
    ///
    /// Returns [`LibraryError`] when the built-in data is damaged, which the tests exclude.
    pub fn bundled() -> Result<Self, LibraryError> {
        Self::from_texts(FILES)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_built_in_library_loads() {
        let library = ModelLibrary::bundled().unwrap();
        assert_eq!(library.groups().len(), FILES.len());
        assert!(library.entry("Diodes", "1N4148").is_some());
    }
}
