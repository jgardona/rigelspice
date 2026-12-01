//! The compatibility modes of ngspice: the netlist dialects it can be told to read (spec 013).
//!
//! The codes are those of the ngspice 47 manual, section 12.11. Which of them are offered, and
//! why `eg`, `mc`, `ll` and a lone `a` are not, is recorded in
//! `specs/013-ngspice-compat-modes/research.md`.

/// A compatibility mode of ngspice.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum CompatMode {
    /// RigelSpice sets nothing; the ngspice configuration decides (default).
    #[default]
    NotSet,
    /// PSpice syntax in included files (`ps`).
    PsLibraries,
    /// PSpice syntax in the whole netlist (`psa`).
    PsNetlist,
    /// LTspice syntax in included files (`lt`).
    LtLibraries,
    /// LTspice syntax in the whole netlist (`lta`).
    LtNetlist,
    /// LTspice and PSpice syntax in included files (`ltps`).
    LtPsLibraries,
    /// LTspice and PSpice syntax in the whole netlist (`ltpsa`).
    LtPsNetlist,
    /// HSPICE libraries (`hs`).
    Hspice,
    /// HSPICE for the whole netlist (`hsa`).
    HspiceNetlist,
    /// Spectre (`spe`).
    Spectre,
    /// KiCad (`ki`).
    KiCad,
    /// SPICE3 (`s3`).
    Spice3,
}

impl CompatMode {
    /// Every mode, in list order.
    pub const ALL: [CompatMode; 12] = [
        CompatMode::NotSet,
        CompatMode::PsLibraries,
        CompatMode::PsNetlist,
        CompatMode::LtLibraries,
        CompatMode::LtNetlist,
        CompatMode::LtPsLibraries,
        CompatMode::LtPsNetlist,
        CompatMode::Hspice,
        CompatMode::HspiceNetlist,
        CompatMode::Spectre,
        CompatMode::KiCad,
        CompatMode::Spice3,
    ];

    /// The value of the ngspice variable `ngbehavior`; `None` when nothing is set.
    pub fn code(self) -> Option<&'static str> {
        match self {
            CompatMode::NotSet => None,
            CompatMode::PsLibraries => Some("ps"),
            CompatMode::PsNetlist => Some("psa"),
            CompatMode::LtLibraries => Some("lt"),
            CompatMode::LtNetlist => Some("lta"),
            CompatMode::LtPsLibraries => Some("ltps"),
            CompatMode::LtPsNetlist => Some("ltpsa"),
            CompatMode::Hspice => Some("hs"),
            CompatMode::HspiceNetlist => Some("hsa"),
            CompatMode::Spectre => Some("spe"),
            CompatMode::KiCad => Some("ki"),
            CompatMode::Spice3 => Some("s3"),
        }
    }

    /// The name shown in the list.
    pub fn label(self) -> &'static str {
        match self {
            CompatMode::NotSet => "Not set",
            CompatMode::PsLibraries => "PSpice libraries (ps)",
            CompatMode::PsNetlist => "PSpice netlist (psa)",
            CompatMode::LtLibraries => "LTspice libraries (lt)",
            CompatMode::LtNetlist => "LTspice netlist (lta)",
            CompatMode::LtPsLibraries => "LTspice and PSpice libraries (ltps)",
            CompatMode::LtPsNetlist => "LTspice and PSpice netlist (ltpsa)",
            CompatMode::Hspice => "HSPICE (hs)",
            CompatMode::HspiceNetlist => "HSPICE netlist (hsa)",
            CompatMode::Spectre => "Spectre (spe)",
            CompatMode::KiCad => "KiCad (ki)",
            CompatMode::Spice3 => "SPICE3 (s3)",
        }
    }

    /// What the mode does, in one or two sentences.
    pub fn description(self) -> &'static str {
        match self {
            CompatMode::NotSet => "ngspice's own configuration decides. This is the default.",
            CompatMode::PsLibraries => "Translates included files from PSpice syntax.",
            CompatMode::PsNetlist => "Translates the whole netlist from PSpice syntax.",
            CompatMode::LtLibraries => {
                "Translates included files from LTspice syntax. Reads 4K7 as 4.7k everywhere."
            }
            CompatMode::LtNetlist => "Translates the whole netlist from LTspice syntax.",
            CompatMode::LtPsLibraries => "Translates included files from both syntaxes.",
            CompatMode::LtPsNetlist => "Translates the whole netlist from both syntaxes.",
            CompatMode::Hspice => "Reads libraries as HSPICE process design kits need.",
            CompatMode::HspiceNetlist => "HSPICE mode for the whole netlist.",
            CompatMode::Spectre => "Limited: only the nf finger count of MOS transistors.",
            CompatMode::KiCad => "Accepts signal names that contain /.",
            CompatMode::Spice3 => "Turns off some newer ngspice features.",
        }
    }

    /// The mode with this code, written exactly; `None` for an unknown or empty text.
    pub fn from_code(code: &str) -> Option<Self> {
        Self::ALL.into_iter().find(|mode| mode.code() == Some(code))
    }
}

#[cfg(test)]
mod tests {
    use super::CompatMode;
    use std::collections::HashSet;

    #[test]
    fn the_modes_are_listed_in_order_with_their_codes_and_names() {
        let listed = CompatMode::ALL.map(|mode| (mode.code(), mode.label()));
        assert_eq!(
            listed,
            [
                (None, "Not set"),
                (Some("ps"), "PSpice libraries (ps)"),
                (Some("psa"), "PSpice netlist (psa)"),
                (Some("lt"), "LTspice libraries (lt)"),
                (Some("lta"), "LTspice netlist (lta)"),
                (Some("ltps"), "LTspice and PSpice libraries (ltps)"),
                (Some("ltpsa"), "LTspice and PSpice netlist (ltpsa)"),
                (Some("hs"), "HSPICE (hs)"),
                (Some("hsa"), "HSPICE netlist (hsa)"),
                (Some("spe"), "Spectre (spe)"),
                (Some("ki"), "KiCad (ki)"),
                (Some("s3"), "SPICE3 (s3)"),
            ]
        );
        assert_eq!(CompatMode::default(), CompatMode::NotSet);
    }

    #[test]
    fn codes_and_names_are_unique_and_a_code_gives_its_mode() {
        let codes: HashSet<_> = CompatMode::ALL.iter().map(|m| m.code()).collect();
        let labels: HashSet<_> = CompatMode::ALL.iter().map(|m| m.label()).collect();
        assert_eq!(codes.len(), CompatMode::ALL.len());
        assert_eq!(labels.len(), CompatMode::ALL.len());
        for mode in CompatMode::ALL {
            if let Some(code) = mode.code() {
                assert_eq!(CompatMode::from_code(code), Some(mode));
            }
        }
        for unknown in ["", "eg", "LTA", "lta "] {
            assert_eq!(CompatMode::from_code(unknown), None, "{unknown:?}");
        }
    }
}
