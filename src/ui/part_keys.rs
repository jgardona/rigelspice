//! One-key placement of the common parts (feature 024, `contracts/keyboard-shortcuts.md`).
//!
//! A key stands for a family of kinds. The first press attaches the first kind of the family to
//! the pointer; pressing the same key again while a kind of the family is attached attaches the
//! next, and after the last the first returns. The table is plain data and `next` a pure
//! function, so that the rules are tested without a window.

use eframe::egui::Key;
use rigelspice_core::schematic::ComponentKind;

use ComponentKind::*;

/// The keys, each with the kinds it cycles through.
pub const FAMILIES: [(Key, &[ComponentKind]); 17] = [
    (Key::R, &[Resistor]),
    (Key::C, &[Capacitor, PolarizedCapacitor]),
    (Key::L, &[Inductor]),
    (Key::G, &[Ground, ChassisGround, DigitalGround]),
    (Key::E, &[Vcvs, Vccs, Cccs, Ccvs]),
    (Key::S, &[VoltageSwitch, CurrentSwitch]),
    (Key::O, &[OpAmp]),
    (Key::P, &[Voltmeter, Ammeter]),
    (
        Key::X,
        &[SpiceLibrary, SpiceNetlist, SpiceGeneric, XspiceGeneric],
    ),
    (Key::B, &[BehavioralVoltageSource, BehavioralCurrentSource]),
    (Key::D, &[Diode, ZenerDiode, SchottkyDiode, Led]),
    (Key::Q, &[Npn, Pnp]),
    (Key::M, &[Nmos, Pmos]),
    (Key::J, &[Njfet, Pjfet]),
    (
        Key::T,
        &[
            Transformer,
            SymmetricTransformer,
            MutualInductors,
            MutualInductors3,
        ],
    ),
    (
        Key::V,
        &[
            DcVoltageSource,
            AcVoltageSource,
            PulseVoltageSource,
            PwlVoltageSource,
        ],
    ),
    (
        Key::I,
        &[
            DcCurrentSource,
            AcCurrentSource,
            PulseCurrentSource,
            PwlCurrentSource,
        ],
    ),
];

/// The kind that pressing `key` attaches, given the kind that is attached now (if any).
pub fn next(key: Key, attached: Option<ComponentKind>) -> Option<ComponentKind> {
    let (_, family) = FAMILIES.iter().find(|(k, _)| *k == key)?;
    let position = attached.and_then(|kind| family.iter().position(|&member| member == kind));
    Some(match position {
        Some(at) => family[(at + 1) % family.len()],
        None => family[0],
    })
}

/// The key of the family that holds `kind`, and how many presses reach it from nothing.
pub fn key_of(kind: ComponentKind) -> Option<(Key, usize)> {
    FAMILIES.iter().find_map(|(key, family)| {
        family
            .iter()
            .position(|&member| member == kind)
            .map(|at| (*key, at + 1))
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_first_press_attaches_the_first_kind() {
        for (key, family) in FAMILIES {
            assert_eq!(next(key, None), Some(family[0]), "{key:?}");
            // A kind of another family does not continue this one.
            assert_eq!(next(key, Some(Resistor)), Some(family[0]), "{key:?}");
        }
    }

    #[test]
    fn pressing_again_cycles_through_the_family_and_wraps() {
        let mut attached = None;
        let mut seen = Vec::new();
        for _ in 0..5 {
            attached = next(Key::D, attached);
            seen.push(attached.unwrap());
        }
        assert_eq!(seen, [Diode, ZenerDiode, SchottkyDiode, Led, Diode]);
    }

    #[test]
    fn a_family_of_one_keeps_its_kind() {
        assert_eq!(next(Key::R, Some(Resistor)), Some(Resistor));
    }

    #[test]
    fn another_key_replaces_the_attached_kind() {
        assert_eq!(next(Key::Q, Some(Resistor)), Some(Npn));
        assert_eq!(next(Key::M, Some(Pnp)), Some(Nmos));
    }

    #[test]
    fn keys_without_a_family_do_nothing() {
        assert_eq!(next(Key::Z, None), None);
        assert_eq!(next(Key::W, Some(Resistor)), None);
    }

    #[test]
    fn b_attaches_the_behavioral_sources() {
        let first = next(Key::B, None);
        assert_eq!(first, Some(BehavioralVoltageSource));
        assert_eq!(next(Key::B, first), Some(BehavioralCurrentSource));
        assert_eq!(
            next(Key::B, Some(BehavioralCurrentSource)),
            Some(BehavioralVoltageSource)
        );
    }

    #[test]
    fn no_key_or_kind_appears_twice() {
        for (i, (key, family)) in FAMILIES.iter().enumerate() {
            assert!(FAMILIES[i + 1..].iter().all(|(k, _)| k != key), "{key:?}");
            for (j, kind) in family.iter().enumerate() {
                assert!(!family[j + 1..].contains(kind), "{kind:?}");
                assert!(
                    FAMILIES[i + 1..].iter().all(|(_, f)| !f.contains(kind)),
                    "{kind:?}"
                );
            }
        }
    }

    #[test]
    fn the_key_of_a_kind_counts_the_presses() {
        assert_eq!(key_of(Npn), Some((Key::Q, 1)));
        assert_eq!(key_of(Pnp), Some((Key::Q, 2)));
        assert_eq!(key_of(Led), Some((Key::D, 4)));
        assert_eq!(key_of(Ammeter), Some((Key::P, 2)));
        assert_eq!(key_of(XspiceGeneric), Some((Key::X, 4)));
        assert_eq!(key_of(Ground), Some((Key::G, 1)));
        assert_eq!(key_of(DigitalGround), Some((Key::G, 3)));
    }

    #[test]
    fn the_keys_are_not_used_by_other_tools() {
        // `W`, `N`, `F` and `Esc` belong to the wire tool, the label tool, the view and Select.
        for key in [Key::W, Key::N, Key::F, Key::Escape] {
            assert!(FAMILIES.iter().all(|(k, _)| *k != key), "{key:?}");
        }
    }
}
