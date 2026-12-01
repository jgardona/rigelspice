//! Probes: signals that the user points at on the drawing (spec 015).
//!
//! A probe names one signal of the shown result: the voltage of a net, the voltage between two
//! nets, or the current of an element. Probes are session data. They are kept beside the open
//! circuit and never reach the file, the undo history or the dirty flag.
//!
//! This module holds the rules only: it knows nets, names and a way to ask whether the result
//! holds a signal, and nothing of the user interface or of simulation.

use std::fmt;

use crate::connectivity::{Connectivity, Net};
use crate::geometry::GridPoint;
use crate::schematic::{ComponentId, ComponentKind, Schematic};

/// What a probe measures, with the place it sits on.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum ProbeKind {
    /// The voltage of the net that holds `at`.
    Voltage {
        /// A point of the net.
        at: GridPoint,
    },
    /// The current of an element.
    Current {
        /// The element.
        component: ComponentId,
        /// Where on the element the user clicked.
        at: GridPoint,
    },
    /// The voltage of the net that holds `plus` minus that of the net that holds `minus`.
    Differential {
        /// A point of the first net, the plus side.
        plus: GridPoint,
        /// A point of the second net, the minus side.
        minus: GridPoint,
    },
}

/// One probe.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Probe {
    /// What it measures and where it sits.
    pub kind: ProbeKind,
    /// The signal it names, as the plot knows it: `v(n001)`, `i(v1)` or `v(n001) - v(out)`.
    pub signal: String,
}

impl Probe {
    /// Whether the signal is a difference, which the plot calculates as a math signal.
    pub fn is_differential(&self) -> bool {
        matches!(self.kind, ProbeKind::Differential { .. })
    }
}

/// The first click of a differential probe, waiting for the second.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Pending {
    /// A point of the first net.
    pub at: GridPoint,
    /// The voltage signal of that net.
    pub signal: String,
}

/// What a click did to the set.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum ProbeChange {
    /// A probe was added; it is the last one.
    Added,
    /// This probe was removed.
    Removed(Probe),
}

/// Why a click adds no probe. The `Display` text is what the user reads.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum ProbeError {
    /// No simulation has run.
    NoResult,
    /// The circuit no longer generates the netlist that was simulated.
    CircuitChanged,
    /// The result does not hold this voltage.
    NotInResult {
        /// The signal, such as `v(n001)`.
        signal: String,
    },
    /// The result does not hold the current of this element.
    CurrentNotInResult {
        /// The element, as written on the drawing.
        element: String,
        /// Whether ngspice saves such a current only when asked to.
        needs_save: bool,
    },
    /// The click is on ground.
    Ground,
    /// Both clicks of a differential probe are on one net.
    SameNet,
    /// The click is on no net, pin or element.
    NothingThere,
}

impl fmt::Display for ProbeError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::NoResult => write!(f, "Run a simulation first, then probe."),
            Self::CircuitChanged => write!(
                f,
                "The circuit changed since the simulation. Simulate again to probe it."
            ),
            Self::NotInResult { signal } => {
                write!(f, "{signal} is not in this result. Simulate again.")
            }
            Self::CurrentNotInResult {
                element,
                needs_save: false,
            } => write!(
                f,
                "The current of {element} is not in this result. Simulate again."
            ),
            Self::CurrentNotInResult {
                element,
                needs_save: true,
            } => write!(
                f,
                "The current of {element} is not in this result. ngspice saves the currents of \
                 sources and inductors; for {element}, add \".save @{}[i]\" in a text block and \
                 simulate again.",
                element.to_ascii_lowercase()
            ),
            Self::Ground => write!(f, "Ground is always 0 V. Probe another net."),
            Self::SameNet => write!(
                f,
                "Both clicks are on the same net. Click a different net, or Esc to cancel."
            ),
            Self::NothingThere => write!(f, "There is nothing to probe here."),
        }
    }
}

impl std::error::Error for ProbeError {}

/// The voltage signal of a net, as ngspice names it: in lower case.
pub fn voltage_signal(net: &Net) -> String {
    format!("v({})", net.name.to_ascii_lowercase())
}

/// The names under which a result may hold the current of `element`, which is written as on the
/// drawing: a source or inductor gives `i(v1)` or `v1#branch`; a device saved on request gives
/// `i(@r1[i])` or `@r1[i]`.
pub fn current_names(element: &str) -> [String; 4] {
    let e = element.to_ascii_lowercase();
    [
        format!("i({e})"),
        format!("{e}#branch"),
        format!("i(@{e}[i])"),
        format!("@{e}[i]"),
    ]
}

/// Whether ngspice saves the current of an element of this kind without being asked.
fn saved_by_default(kind: ComponentKind) -> bool {
    matches!(
        kind,
        ComponentKind::DcVoltageSource
            | ComponentKind::AcVoltageSource
            | ComponentKind::PulseVoltageSource
            | ComponentKind::PwlVoltageSource
            | ComponentKind::Inductor
            | ComponentKind::Vcvs
            | ComponentKind::Ccvs
            | ComponentKind::BehavioralVoltageSource
    )
}

/// The probes of one open circuit.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct ProbeSet {
    probes: Vec<Probe>,
    pending: Option<Pending>,
    revision: u64,
}

impl ProbeSet {
    /// The probes, in the order they were made.
    pub fn probes(&self) -> &[Probe] {
        &self.probes
    }

    /// The first click of a differential probe, when one waits.
    pub fn pending(&self) -> Option<&Pending> {
        self.pending.as_ref()
    }

    /// A number that grows with every change of the probes, for caches that depend on them.
    pub fn revision(&self) -> u64 {
        self.revision
    }

    /// Whether there is no probe.
    pub fn is_empty(&self) -> bool {
        self.probes.is_empty()
    }

    /// The signals that probes name, in order, without repeats.
    pub fn signals(&self) -> impl Iterator<Item = &str> {
        self.probes.iter().map(|p| p.signal.as_str())
    }

    /// Whether a probe names `signal`, ignoring case.
    pub fn names(&self, signal: &str) -> bool {
        self.signals().any(|s| s.eq_ignore_ascii_case(signal))
    }

    fn bump(&mut self) {
        self.revision += 1;
    }

    fn remove_at(&mut self, index: usize) -> Probe {
        self.bump();
        self.probes.remove(index)
    }

    /// Removes the probe at `index`, if there is one.
    pub fn remove(&mut self, index: usize) -> Option<Probe> {
        (index < self.probes.len()).then(|| self.remove_at(index))
    }

    fn position(&self, signal: &str) -> Option<usize> {
        self.probes
            .iter()
            .position(|p| p.signal.eq_ignore_ascii_case(signal))
    }

    fn push(&mut self, probe: Probe) -> ProbeChange {
        self.bump();
        self.probes.push(probe);
        ProbeChange::Added
    }

    /// A voltage probe on `net`, whose point `at` was clicked: adds it, or removes it when the
    /// net is already probed. `holds` tells whether the result holds a signal.
    ///
    /// # Errors
    ///
    /// [`ProbeError::Ground`] for ground, and [`ProbeError::NotInResult`] when the result lacks
    /// the voltage. Nothing changes then.
    pub fn toggle_voltage(
        &mut self,
        net: &Net,
        at: GridPoint,
        holds: &dyn Fn(&str) -> bool,
    ) -> Result<ProbeChange, ProbeError> {
        let signal = self.checked_voltage(net, holds)?;
        if let Some(i) = self.position(&signal) {
            return Ok(ProbeChange::Removed(self.remove_at(i)));
        }
        Ok(self.push(Probe {
            kind: ProbeKind::Voltage { at },
            signal,
        }))
    }

    fn checked_voltage(
        &self,
        net: &Net,
        holds: &dyn Fn(&str) -> bool,
    ) -> Result<String, ProbeError> {
        if net.is_ground {
            return Err(ProbeError::Ground);
        }
        let signal = voltage_signal(net);
        if holds(&signal) {
            Ok(signal)
        } else {
            Err(ProbeError::NotInResult { signal })
        }
    }

    /// A current probe on the element `component`, written `element` on the drawing and of kind
    /// `kind`: adds it, or removes it when the element is already probed. `holds` tells whether
    /// the result holds a signal; the current is looked up under every name of
    /// [`current_names`].
    ///
    /// # Errors
    ///
    /// [`ProbeError::Ground`] for a ground symbol, and [`ProbeError::CurrentNotInResult`] when
    /// the result holds none of the names. Nothing changes then.
    pub fn toggle_current(
        &mut self,
        component: ComponentId,
        at: GridPoint,
        element: &str,
        kind: ComponentKind,
        holds: &dyn Fn(&str) -> bool,
    ) -> Result<ProbeChange, ProbeError> {
        if kind == ComponentKind::Ground {
            return Err(ProbeError::Ground);
        }
        if let Some(i) = self.probes.iter().position(
            |p| matches!(p.kind, ProbeKind::Current { component: c, .. } if c == component),
        ) {
            return Ok(ProbeChange::Removed(self.remove_at(i)));
        }
        let Some(signal) = current_names(element).into_iter().find(|n| holds(n)) else {
            return Err(ProbeError::CurrentNotInResult {
                element: element.to_owned(),
                needs_save: !saved_by_default(kind),
            });
        };
        Ok(self.push(Probe {
            kind: ProbeKind::Current { component, at },
            signal,
        }))
    }

    /// The first click of a differential probe, on `net`.
    ///
    /// # Errors
    ///
    /// As [`ProbeSet::toggle_voltage`]. Nothing changes then.
    pub fn start_differential(
        &mut self,
        net: &Net,
        at: GridPoint,
        holds: &dyn Fn(&str) -> bool,
    ) -> Result<(), ProbeError> {
        let signal = self.checked_voltage(net, holds)?;
        self.pending = Some(Pending { at, signal });
        Ok(())
    }

    /// The second click of a differential probe, on `net`: adds the probe, or removes it when the
    /// same pair is already probed.
    ///
    /// # Errors
    ///
    /// [`ProbeError::SameNet`] when `net` is the first net, and the errors of
    /// [`ProbeSet::toggle_voltage`]; the first click stays then. Without a first click,
    /// [`ProbeError::NothingThere`].
    pub fn finish_differential(
        &mut self,
        net: &Net,
        at: GridPoint,
        holds: &dyn Fn(&str) -> bool,
    ) -> Result<ProbeChange, ProbeError> {
        let Some(first) = self.pending.clone() else {
            return Err(ProbeError::NothingThere);
        };
        let second = self.checked_voltage(net, holds)?;
        if second.eq_ignore_ascii_case(&first.signal) {
            return Err(ProbeError::SameNet);
        }
        self.pending = None;
        let signal = format!("{} - {second}", first.signal);
        if let Some(i) = self.position(&signal) {
            return Ok(ProbeChange::Removed(self.remove_at(i)));
        }
        Ok(self.push(Probe {
            kind: ProbeKind::Differential {
                plus: first.at,
                minus: at,
            },
            signal,
        }))
    }

    /// Forgets the first click of a differential probe.
    pub fn cancel_pending(&mut self) {
        self.pending = None;
    }

    /// Takes every probe away, as when another circuit is opened.
    pub fn clear(&mut self) {
        if !self.probes.is_empty() {
            self.bump();
        }
        self.probes.clear();
        self.pending = None;
    }

    /// Looks every probe up again on the circuit as it is now: a voltage takes the name of the
    /// net that holds its point, which changes when a label is added; a probe whose net or
    /// element is gone is removed, and so is a differential probe that lost either net. The
    /// removed probes are returned.
    pub fn refresh(&mut self, conn: &Connectivity, schematic: &Schematic) -> Vec<Probe> {
        self.reconcile(conn, schematic, true)
    }

    /// Removes the probes whose net or element is gone, as [`ProbeSet::refresh`] does, but keeps
    /// the signal of every other one as it is. It is for a circuit that was edited since the
    /// shown run, whose signals are still those of that run. The removed probes are returned.
    pub fn prune(&mut self, conn: &Connectivity, schematic: &Schematic) -> Vec<Probe> {
        self.reconcile(conn, schematic, false)
    }

    fn reconcile(
        &mut self,
        conn: &Connectivity,
        schematic: &Schematic,
        rename: bool,
    ) -> Vec<Probe> {
        let live = |at: GridPoint| {
            conn.net_of_point(at)
                .map(|i| &conn.nets[i])
                .filter(|net| !net.is_ground)
        };
        let mut removed = Vec::new();
        let mut changed = false;
        let old = std::mem::take(&mut self.probes);
        for mut probe in old {
            let signal = match probe.kind {
                ProbeKind::Voltage { at } => live(at).map(voltage_signal),
                ProbeKind::Differential { plus, minus } => live(plus)
                    .zip(live(minus))
                    .map(|(a, b)| format!("{} - {}", voltage_signal(a), voltage_signal(b))),
                ProbeKind::Current { component, .. } => {
                    schematic.component(component).map(|_| probe.signal.clone())
                }
            };
            match signal {
                Some(signal) => {
                    if rename {
                        changed |= signal != probe.signal;
                        probe.signal = signal;
                    }
                    self.probes.push(probe);
                }
                None => {
                    changed = true;
                    removed.push(probe);
                }
            }
        }
        if let Some(first) = self.pending.take() {
            self.pending = live(first.at).map(|net| Pending {
                at: first.at,
                signal: if rename {
                    voltage_signal(net)
                } else {
                    first.signal.clone()
                },
            });
        }
        if changed {
            self.bump();
        }
        removed
    }
}

#[cfg(test)]
mod tests {
    use std::collections::HashSet;

    use super::*;
    use crate::geometry::Orientation;
    use crate::schematic::NodeName;
    use crate::schematic::edit::{add_label, add_wire, place_component};

    fn p(x: i32, y: i32) -> GridPoint {
        GridPoint::new(x, y)
    }

    /// V1 on the left, R1 and R2 in a row; the nets are `n001` (source +), a generated name for
    /// the middle, and ground.
    struct Circuit {
        s: Schematic,
        r1: ComponentId,
        v1: ComponentId,
    }

    /// R1 at (0,0) and R2 at (10,0), wired at (2,0)-(8,0): the middle net has no label. R1's left
    /// end is at (-2,0), and R2's right end at (12,0).
    fn circuit() -> Circuit {
        let mut s = Schematic::default();
        let r1 = place_component(
            &mut s,
            ComponentKind::Resistor,
            p(0, 0),
            Orientation::default(),
        );
        place_component(
            &mut s,
            ComponentKind::Resistor,
            p(10, 0),
            Orientation::default(),
        );
        add_wire(&mut s, &[p(2, 0), p(8, 0)]).unwrap();
        let v1 = place_component(
            &mut s,
            ComponentKind::DcVoltageSource,
            p(-10, 0),
            Orientation::default(),
        );
        Circuit { s, r1, v1 }
    }

    fn conn(s: &Schematic) -> Connectivity {
        Connectivity::build(s, &HashSet::new())
    }

    fn net_at(c: &Connectivity, at: GridPoint) -> Net {
        c.nets[c.net_of_point(at).expect("a net")].clone()
    }

    fn all(_: &str) -> bool {
        true
    }

    fn none(_: &str) -> bool {
        false
    }

    #[test]
    fn a_voltage_probe_toggles_on_the_second_click() {
        let k = circuit();
        let c = conn(&k.s);
        let mid = net_at(&c, p(2, 0));
        assert!(mid.generated, "the middle net has no label");
        let mut set = ProbeSet::default();
        assert_eq!(
            set.toggle_voltage(&mid, p(2, 0), &all),
            Ok(ProbeChange::Added)
        );
        assert_eq!(set.probes().len(), 1);
        assert_eq!(
            set.probes()[0].signal,
            format!("v({})", mid.name.to_lowercase())
        );
        // A second click, anywhere on the same net, removes it.
        let ProbeChange::Removed(gone) = set.toggle_voltage(&mid, p(8, 0), &all).unwrap() else {
            panic!("expected a removal");
        };
        assert_eq!(gone.signal, format!("v({})", mid.name.to_lowercase()));
        assert!(set.is_empty());
    }

    #[test]
    fn a_labeled_net_is_probed_by_its_label() {
        let mut k = circuit();
        add_label(&mut k.s, p(2, 0), NodeName::new("Out").unwrap());
        let c = conn(&k.s);
        let mut set = ProbeSet::default();
        set.toggle_voltage(&net_at(&c, p(2, 0)), p(2, 0), &all)
            .unwrap();
        assert_eq!(set.probes()[0].signal, "v(out)");
    }

    #[test]
    fn two_probes_never_share_a_target_and_revision_follows_changes() {
        let k = circuit();
        let c = conn(&k.s);
        let mid = net_at(&c, p(2, 0));
        let mut set = ProbeSet::default();
        let r0 = set.revision();
        set.toggle_voltage(&mid, p(2, 0), &all).unwrap();
        let r1 = set.revision();
        assert!(r1 > r0);
        set.toggle_voltage(&mid, p(8, 0), &all).unwrap();
        assert!(set.revision() > r1);
        assert!(set.is_empty());
        // A refused click changes nothing.
        let r = set.revision();
        assert!(set.toggle_voltage(&mid, p(2, 0), &none).is_err());
        assert_eq!(set.revision(), r);
    }

    #[test]
    fn a_missing_voltage_and_ground_are_refused() {
        let k = circuit();
        let c = conn(&k.s);
        let mid = net_at(&c, p(2, 0));
        let mut set = ProbeSet::default();
        let signal = format!("v({})", mid.name.to_lowercase());
        assert_eq!(
            set.toggle_voltage(&mid, p(2, 0), &none),
            Err(ProbeError::NotInResult {
                signal: signal.clone()
            })
        );
        assert_eq!(
            ProbeError::NotInResult { signal }.to_string(),
            format!(
                "v({}) is not in this result. Simulate again.",
                mid.name.to_lowercase()
            )
        );
        let ground = Net {
            name: "0".into(),
            is_ground: true,
            generated: false,
            points: vec![],
            terminals: vec![],
        };
        assert_eq!(
            set.toggle_voltage(&ground, p(0, 0), &all),
            Err(ProbeError::Ground)
        );
        assert!(set.is_empty());
    }

    #[test]
    fn a_current_is_found_under_any_of_its_names() {
        let k = circuit();
        for held in ["i(v1)", "V1#BRANCH", "i(@v1[i])", "@V1[I]"] {
            let mut set = ProbeSet::default();
            let holds = |n: &str| n.eq_ignore_ascii_case(held);
            let at = p(-10, 0);
            let got = set.toggle_current(k.v1, at, "V1", ComponentKind::DcVoltageSource, &holds);
            assert_eq!(got, Ok(ProbeChange::Added), "{held}");
            assert!(held.eq_ignore_ascii_case(&set.probes()[0].signal), "{held}");
        }
    }

    #[test]
    fn a_current_probe_toggles_and_a_missing_current_says_how_to_save_it() {
        let k = circuit();
        let mut set = ProbeSet::default();
        let v1 = |n: &str| n == "i(v1)";
        let at = p(-10, 0);
        set.toggle_current(k.v1, at, "V1", ComponentKind::DcVoltageSource, &v1)
            .unwrap();
        assert!(matches!(
            set.toggle_current(k.v1, at, "V1", ComponentKind::DcVoltageSource, &v1),
            Ok(ProbeChange::Removed(_))
        ));
        // A resistor's current is not saved by default.
        let err = set
            .toggle_current(k.r1, p(0, 0), "R1", ComponentKind::Resistor, &none)
            .unwrap_err();
        assert_eq!(
            err.to_string(),
            "The current of R1 is not in this result. ngspice saves the currents of sources and \
             inductors; for R1, add \".save @r1[i]\" in a text block and simulate again."
        );
        // A source's is, so asking again is the only advice.
        let err = set
            .toggle_current(k.v1, at, "V1", ComponentKind::DcVoltageSource, &none)
            .unwrap_err();
        assert_eq!(
            err.to_string(),
            "The current of V1 is not in this result. Simulate again."
        );
        assert!(set.is_empty());
    }

    #[test]
    fn a_ground_symbol_has_no_current() {
        let k = circuit();
        let mut set = ProbeSet::default();
        assert_eq!(
            set.toggle_current(k.r1, p(0, 0), "", ComponentKind::Ground, &all),
            Err(ProbeError::Ground)
        );
    }

    #[test]
    fn a_differential_probe_takes_two_nets_in_order() {
        let mut k = circuit();
        add_label(&mut k.s, p(-2, 0), NodeName::new("In").unwrap());
        let c = conn(&k.s);
        let (a, b) = (net_at(&c, p(-2, 0)), net_at(&c, p(2, 0)));
        let mut set = ProbeSet::default();
        set.start_differential(&a, p(-2, 0), &all).unwrap();
        assert_eq!(set.pending().map(|x| x.signal.as_str()), Some("v(in)"));
        assert!(set.is_empty(), "no probe before the second click");
        assert_eq!(
            set.finish_differential(&b, p(2, 0), &all),
            Ok(ProbeChange::Added)
        );
        assert!(set.pending().is_none());
        let probe = &set.probes()[0];
        assert_eq!(
            probe.signal,
            format!("v(in) - v({})", b.name.to_lowercase())
        );
        assert!(probe.is_differential());
        assert_eq!(
            probe.kind,
            ProbeKind::Differential {
                plus: p(-2, 0),
                minus: p(2, 0)
            }
        );
    }

    #[test]
    fn the_same_net_twice_keeps_waiting_and_cancel_forgets() {
        let k = circuit();
        let c = conn(&k.s);
        let mid = net_at(&c, p(2, 0));
        let mut set = ProbeSet::default();
        set.start_differential(&mid, p(2, 0), &all).unwrap();
        assert_eq!(
            set.finish_differential(&mid, p(8, 0), &all),
            Err(ProbeError::SameNet)
        );
        assert!(set.pending().is_some());
        set.cancel_pending();
        assert!(set.pending().is_none());
        assert_eq!(
            set.finish_differential(&mid, p(8, 0), &all),
            Err(ProbeError::NothingThere)
        );
    }

    #[test]
    fn the_same_pair_twice_removes_the_probe() {
        let mut k = circuit();
        add_label(&mut k.s, p(-2, 0), NodeName::new("In").unwrap());
        let c = conn(&k.s);
        let (a, b) = (net_at(&c, p(-2, 0)), net_at(&c, p(2, 0)));
        let mut set = ProbeSet::default();
        for _ in 0..2 {
            set.start_differential(&a, p(-2, 0), &all).unwrap();
            set.finish_differential(&b, p(2, 0), &all).unwrap();
        }
        assert!(set.is_empty());
    }

    #[test]
    fn refresh_renames_a_probe_when_a_label_is_added() {
        let mut k = circuit();
        let mut set = ProbeSet::default();
        let c = conn(&k.s);
        set.toggle_voltage(&net_at(&c, p(2, 0)), p(2, 0), &all)
            .unwrap();
        let before = set.revision();
        add_label(&mut k.s, p(2, 0), NodeName::new("Mid").unwrap());
        let removed = set.refresh(&conn(&k.s), &k.s);
        assert!(removed.is_empty());
        assert_eq!(set.probes()[0].signal, "v(mid)");
        assert!(set.revision() > before);
        // Nothing changed, so nothing is bumped.
        let steady = set.revision();
        set.refresh(&conn(&k.s), &k.s);
        assert_eq!(set.revision(), steady);
    }

    #[test]
    fn refresh_drops_probes_whose_target_is_gone() {
        let mut k = circuit();
        let c = conn(&k.s);
        let mut set = ProbeSet::default();
        set.toggle_voltage(&net_at(&c, p(2, 0)), p(2, 0), &all)
            .unwrap();
        set.toggle_current(
            k.v1,
            p(-10, 0),
            "V1",
            ComponentKind::DcVoltageSource,
            &|n| n == "i(v1)",
        )
        .unwrap();
        // The wire goes, and with it the middle net's wire points; the resistor ends stay nets.
        k.s.wires.clear();
        k.s.components.retain(|comp| comp.id != k.v1);
        let removed = set.refresh(&conn(&k.s), &k.s);
        let names: Vec<&str> = removed.iter().map(|r| r.signal.as_str()).collect();
        assert!(names.contains(&"i(v1)"), "{names:?}");
        assert!(set.probes().iter().all(|x| x.signal != "i(v1)"));
    }

    #[test]
    fn prune_keeps_signals_and_drops_what_is_gone() {
        let mut k = circuit();
        let mut set = ProbeSet::default();
        let c = conn(&k.s);
        set.toggle_voltage(&net_at(&c, p(2, 0)), p(2, 0), &all)
            .unwrap();
        let old = set.probes()[0].signal.clone();
        add_label(&mut k.s, p(2, 0), NodeName::new("Mid").unwrap());
        // A label would rename the probe on `refresh`; `prune` leaves the run's name alone.
        assert!(set.prune(&conn(&k.s), &k.s).is_empty());
        assert_eq!(set.probes()[0].signal, old);
        // The parts go too, so that no pin holds the net any more.
        k.s.wires.clear();
        k.s.labels.clear();
        k.s.components.clear();
        assert_eq!(set.prune(&conn(&k.s), &k.s).len(), 1);
        assert!(set.is_empty());
    }

    #[test]
    fn a_pending_click_survives_a_refresh_and_clear_empties_everything() {
        let k = circuit();
        let c = conn(&k.s);
        let mid = net_at(&c, p(2, 0));
        let mut set = ProbeSet::default();
        set.start_differential(&mid, p(2, 0), &all).unwrap();
        set.refresh(&c, &k.s);
        assert!(set.pending().is_some());
        set.toggle_voltage(&mid, p(2, 0), &all).unwrap();
        set.clear();
        assert!(set.is_empty() && set.pending().is_none());
    }

    #[test]
    fn every_message_is_the_text_of_the_contract() {
        let text = |e: ProbeError| e.to_string();
        assert_eq!(
            text(ProbeError::NoResult),
            "Run a simulation first, then probe."
        );
        assert_eq!(
            text(ProbeError::CircuitChanged),
            "The circuit changed since the simulation. Simulate again to probe it."
        );
        assert_eq!(
            text(ProbeError::Ground),
            "Ground is always 0 V. Probe another net."
        );
        assert_eq!(
            text(ProbeError::SameNet),
            "Both clicks are on the same net. Click a different net, or Esc to cancel."
        );
    }
}
