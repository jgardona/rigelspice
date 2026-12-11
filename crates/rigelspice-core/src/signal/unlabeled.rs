//! Which signals of a result are not offered: the voltages of nodes that the user did not name,
//! and the currents inside subcircuits (spec 011).
//!
//! Only signals that are known to be such are recognized, so that signals created by a script,
//! whatever their name and type, are never taken for them (research R2 and R3).

use std::collections::{HashMap, HashSet};

use crate::netlist::Netlist;
use crate::netlist::reader::{Line, read};
use crate::sim::{Quantity, ResultSet, Vector};

pub use super::stash::Stash;

use super::math::normalized;

/// What one netlist says about its unlabeled nodes and subcircuits. The default value hides
/// nothing.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct UnlabeledNodes(Option<Names>);

/// The names of a netlist that decide which nodes are unlabeled, all in lower case.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
struct Names {
    /// Names made up for nets without a label.
    generated: HashSet<String>,
    /// Names of labeled nets, which are never unlabeled.
    labels: HashSet<String>,
    /// Names of the elements at top level.
    elements: HashSet<String>,
    /// The words of the element lines at top level.
    written: HashSet<String>,
}

impl Names {
    /// Why the voltage of the node `node`, in lower case, is not offered; `None` when it is,
    /// because the user named it or it is no node.
    fn voltage(&self, node: &str) -> Option<Reason> {
        if self.labels.contains(node) {
            return None;
        }
        if self.generated.contains(node) {
            return Some(Reason::UnlabeledNode);
        }
        // Results of a transfer function, such as `v1#input_impedance`, are not nodes.
        if node.ends_with("#input_impedance") || node.ends_with("#output_impedance") {
            return None;
        }
        // The forms of the nodes inside a subcircuit (`x1.m`) and inside a device (`q1#c`).
        let inner = (node.starts_with('x') && node.contains('.')) || node.contains('#');
        let of_element = || {
            node.split(['.', '#'])
                .next()
                .is_some_and(|owner| self.elements.contains(owner))
        };
        // A node of such a form that the user typed is theirs, unless it belongs to an element.
        (inner && (!self.written.contains(node) || of_element())).then_some(Reason::Inside)
    }

    /// Whether the current of `element`, in lower case, is that of an element inside a
    /// subcircuit, which ngspice names after the instance: `r.x1.r1`, or `@r.x1.r1[i]`.
    fn is_inner_current(&self, element: &str) -> bool {
        let element = element.strip_prefix('@').unwrap_or(element);
        let element = element.split_once('[').map_or(element, |(name, _)| name);
        let mut parts = element.split('.');
        let in_instance = parts.nth(1).is_some_and(|part| part.starts_with('x'));
        in_instance && parts.next().is_some() && !self.elements.contains(element)
    }
}

/// The names of the signals that were taken out of one result set, with the reason.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct HiddenSignals {
    /// Why each removed signal was removed, by normalized name.
    reasons: HashMap<String, Reason>,
}

/// Why a signal is not offered.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Reason {
    /// The voltage of a node without a label; with a label it is offered.
    UnlabeledNode,
    /// A voltage or current inside a subcircuit or device; only a script reaches it.
    Inside,
}

impl UnlabeledNodes {
    /// What `netlist` says about its unlabeled nodes.
    pub fn of(netlist: &Netlist) -> Self {
        let lower = |names: &[String]| names.iter().map(|n| n.to_ascii_lowercase()).collect();
        let mut names = Names {
            generated: lower(&netlist.generated_nodes),
            labels: lower(&netlist.labeled_nodes),
            ..Names::default()
        };
        // Reading leaves `.control` and `.subckt` sections out of the element lines.
        for line in read(&netlist.text()).lines {
            let Line::Element { text, .. } = line else {
                continue;
            };
            let text = text.to_ascii_lowercase();
            let mut words = text
                .split(|c: char| c.is_whitespace() || matches!(c, '(' | ')' | ',' | '='))
                .filter(|word| !word.is_empty())
                .map(str::to_owned);
            if let Some(element) = words.next() {
                names.written.insert(element.clone());
                names.elements.insert(element);
            }
            names.written.extend(words);
        }
        Self(Some(names))
    }

    /// Whether `vector` is not offered: the voltage of an unlabeled node, or a current inside a
    /// subcircuit.
    pub fn contains(&self, vector: &Vector) -> bool {
        self.reason(vector).is_some()
    }

    /// Why `vector` is not offered; `None` when it is.
    pub fn reason(&self, vector: &Vector) -> Option<Reason> {
        let names = self.0.as_ref()?;
        let name = vector.name.to_ascii_lowercase();
        // What stands between the parentheses of `v(node)` or `i(element)`.
        let of = |prefix| name.strip_prefix(prefix)?.strip_suffix(')');
        match vector.quantity {
            Quantity::Voltage => names.voltage(of("v(")?),
            Quantity::Current => names.is_inner_current(of("i(")?).then_some(Reason::Inside),
            _ => None,
        }
    }

    /// Takes the signals that are not offered out of every plot of `results`, and returns their
    /// names. The scale of a plot always stays. An operating point shows its scale as a signal,
    /// so when that is not offered its name is returned too, for the table to leave it out.
    pub fn remove_from(&self, results: &mut ResultSet) -> HiddenSignals {
        self.split_from(results).0
    }

    /// Does what [`Self::remove_from`] does, and also returns what it took out, so that a signal
    /// can be brought back for as long as it is wanted (spec 028).
    pub fn split_from(&self, results: &mut ResultSet) -> (HiddenSignals, Stash) {
        let mut hidden = HiddenSignals::default();
        let mut plots = Vec::new();
        for plot in &mut results.plots {
            if plot.is_operating_point()
                && let Some(reason) = self.reason(&plot.scale)
            {
                hidden.reasons.insert(normalized(&plot.scale.name), reason);
            }
            let (gone, kept): (Vec<Vector>, Vec<Vector>) = std::mem::take(&mut plot.vectors)
                .into_iter()
                .partition(|vector| self.contains(vector));
            plot.vectors = kept;
            for vector in &gone {
                let reason = self.reason(vector).unwrap_or(Reason::Inside);
                hidden.reasons.insert(normalized(&vector.name), reason);
            }
            plots.push(gone);
        }
        (hidden, Stash::new(plots))
    }
}

impl HiddenSignals {
    /// Whether `name`, as written in a math expression, is one of the removed signals. Spaces and
    /// letter case are ignored.
    pub fn contains(&self, name: &str) -> bool {
        self.reason(name).is_some()
    }

    /// Why the signal `name`, as written in a math expression, was removed; `None` when it was
    /// not. Spaces and letter case are ignored.
    pub fn reason(&self, name: &str) -> Option<Reason> {
        self.reasons.get(&normalized(name)).copied()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::geometry::GridPoint;
    use crate::netlist::generate_lenient;
    use crate::schematic::edit::add_text_block;
    use crate::schematic::{Schematic, TextOrigin};
    use crate::sim::{AnalysisKind, PlotData, Quantity, VectorData};

    /// The rules of a netlist with these text lines, generated and labeled node names.
    fn nodes(text: &str, generated: &[&str], labels: &[&str]) -> UnlabeledNodes {
        let mut s = Schematic::new("t");
        add_text_block(&mut s, GridPoint::new(0, 0), text, TextOrigin::User);
        let mut netlist = generate_lenient(&s);
        netlist.generated_nodes = generated.iter().map(ToString::to_string).collect();
        netlist.labeled_nodes = labels.iter().map(ToString::to_string).collect();
        UnlabeledNodes::of(&netlist)
    }

    fn vector(name: &str, quantity: Quantity) -> Vector {
        Vector {
            name: name.into(),
            quantity,
            data: VectorData::Real(vec![0.0, 1.0]),
        }
    }

    fn voltage(name: &str) -> Vector {
        vector(name, Quantity::Voltage)
    }

    fn assert_hidden(rules: &UnlabeledNodes, names: &[&str]) {
        for name in names {
            assert!(rules.contains(&voltage(name)), "{name} is listed");
        }
    }

    fn assert_listed(rules: &UnlabeledNodes, names: &[&str]) {
        for name in names {
            assert!(!rules.contains(&voltage(name)), "{name} is hidden");
        }
    }

    #[test]
    fn a_generated_node_is_unlabeled() {
        let rules = nodes(".tran 1u 1m", &["n001", "n002"], &["Vin"]);
        assert_hidden(&rules, &["v(n001)", "v(n002)", "V(N001)"]);
        assert_listed(&rules, &["v(vin)", "V(VIN)", "v(n003)", "v(mid)"]);
    }

    #[test]
    fn a_label_is_listed_whatever_it_looks_like() {
        let rules = nodes("X1 a b s", &[], &["n001", "x1.Out", "a#b"]);
        assert_listed(&rules, &["v(n001)", "v(x1.out)", "v(a#b)"]);
        assert_hidden(&rules, &["v(x1.m)"]);
    }

    #[test]
    fn a_node_inside_a_subcircuit_is_unlabeled() {
        // The instances may be in an included file, which the netlist does not show.
        let rules = nodes(".include lib.inc", &[], &[]);
        assert_hidden(
            &rules,
            &["v(xop1.int)", "v(xinc.m)", "v(xo.xin.m)", "V(X1.M)"],
        );
        assert_listed(&rules, &["v(out.x)", "v(xout)"]);
    }

    #[test]
    fn an_internal_device_node_is_unlabeled() {
        let rules = nodes("Q1 c b 0 mod", &[], &[]);
        assert_hidden(&rules, &["v(q1#collector)", "v(d9#internal)"]);
    }

    #[test]
    fn a_node_typed_on_an_element_line_stays_listed() {
        let rules = nodes("R1 x.y 0 1k\nR2 a#b 0 1k\nR3 xa.b\n+ 0 1k", &[], &[]);
        assert_listed(&rules, &["v(x.y)", "v(a#b)", "v(xa.b)"]);
    }

    #[test]
    fn an_inner_node_of_an_element_is_hidden_although_a_line_mentions_it() {
        let rules = nodes(
            "X1 a 0 s\nB1 b 0 V=v(x1.m)\nQ1 c b 0 mod\nR1 q1#c 0 1",
            &[],
            &[],
        );
        assert_hidden(&rules, &["v(x1.m)", "v(q1#c)"]);
    }

    #[test]
    fn names_inside_sections_do_not_count_as_written() {
        let text = ".subckt s a\nR1 a x.y 1\n.ends\n.control\nlet z = v(x.z)\n.endc";
        assert_hidden(&nodes(text, &[], &[]), &["v(x.y)", "v(x.z)"]);
    }

    #[test]
    fn a_current_inside_a_subcircuit_is_hidden() {
        let rules = nodes(".include lib.inc", &[], &[]);
        for name in [
            "i(e.x1.e1)",
            "i(v.xo.xin.v2)",
            "i(@r.x1.r1[i])",
            "i(@q.x1.q1[ic])",
            "I(L.X1.L1)",
            "i(a$poly$e.x1.e2)",
        ] {
            assert!(
                rules.contains(&vector(name, Quantity::Current)),
                "{name} is listed"
            );
        }
        // Currents of the elements of the circuit itself, also under ngspice's own names.
        for name in ["i(v1)", "i(@r1[i])", "i(a$poly$e1)", "i(cur)", "i(l.x)"] {
            assert!(
                !rules.contains(&vector(name, Quantity::Current)),
                "{name} is hidden"
            );
        }
        // An element that the user typed with such a name is theirs.
        let typed = nodes("v.xa.b 1 0 1", &[], &[]);
        assert!(!typed.contains(&vector("i(v.xa.b)", Quantity::Current)));
    }

    #[test]
    fn what_is_inside_a_part_is_told_from_an_unlabeled_node() {
        let rules = nodes("X1 a 0 s", &["n001"], &[]);
        let reason = |name, quantity| rules.reason(&vector(name, quantity));
        assert_eq!(
            reason("v(n001)", Quantity::Voltage),
            Some(Reason::UnlabeledNode)
        );
        // Also the inner nodes of a transmission line inside a subcircuit, as ngspice names them.
        for name in ["v(x1.m)", "v(t.x1.t1#int1)", "v(o.x1.o1#i1)", "v(q1#c)"] {
            assert_eq!(
                reason(name, Quantity::Voltage),
                Some(Reason::Inside),
                "{name}"
            );
        }
        assert_eq!(
            reason("i(e.x1.e1)", Quantity::Current),
            Some(Reason::Inside)
        );
        assert_eq!(reason("i(v1)", Quantity::Current), None);
    }

    #[test]
    fn the_impedances_of_a_transfer_function_are_not_device_nodes() {
        let rules = nodes("V1 a 0 1\nI1 0 a 1\nVs a 0 1", &[], &[]);
        assert_listed(
            &rules,
            &[
                "v(v1#input_impedance)",
                "v(vs#output_impedance)",
                "v(i1#input_impedance)",
                "v(output_impedance_at_v(out,n001))",
                "v(transfer_function)",
            ],
        );
    }

    #[test]
    fn other_signals_are_never_unlabeled() {
        let rules = nodes("X1 a 0 s", &["n001"], &[]);
        for v in [
            vector("i(v1)", Quantity::Current),
            vector("v(n001)", Quantity::Other("notype".into())),
            vector("first_drop", Quantity::Other("notype".into())),
            // A script copy of a voltage, and a vector that is not written as `v(…)`.
            voltage("v(copy)"),
            voltage("n001"),
        ] {
            assert!(!rules.contains(&v), "{} is hidden", v.name);
        }
    }

    #[test]
    fn the_default_hides_nothing() {
        let rules = UnlabeledNodes::default();
        assert_listed(&rules, &["v(n001)", "v(x1.m)", "v(q1#c)"]);
    }

    #[test]
    fn removal_covers_every_plot_and_keeps_the_scales() {
        let plot = |analysis, points: usize| PlotData {
            name: "p".into(),
            analysis,
            scale: Vector {
                name: "v(n001)".into(),
                quantity: Quantity::Voltage,
                data: VectorData::Real(vec![0.0; points]),
            },
            vectors: vec![voltage("v(n001)"), voltage("v(Vin)"), voltage("v(x1.M)")],
        };
        let mut results = ResultSet {
            plots: vec![
                plot(AnalysisKind::DcSweep, 2),
                plot(AnalysisKind::Op, 2),
                plot(AnalysisKind::Transient, 1),
            ],
        };
        let rules = nodes("X1 a 0 s", &["n001"], &["Vin"]);
        let hidden = rules.remove_from(&mut results);
        let names = |i: usize| -> Vec<&str> {
            results.plots[i]
                .vectors
                .iter()
                .map(|v| v.name.as_str())
                .collect()
        };
        // A sweep, an operating point and a result of a single point.
        for (i, plot) in results.plots.iter().enumerate() {
            assert_eq!(names(i), ["v(Vin)"], "plot {i}");
            assert_eq!(plot.scale.name, "v(n001)");
        }
        for name in ["v(n001)", "V(N001)", " v( x1.m ) "] {
            assert!(hidden.contains(name), "{name}");
        }
        for name in ["v(vin)", "v(n002)", "n001"] {
            assert!(!hidden.contains(name), "{name}");
        }
    }

    #[test]
    fn an_unlabeled_first_signal_of_an_operating_point_is_reported_hidden() {
        let plot = |analysis| PlotData {
            name: "p".into(),
            analysis,
            scale: voltage("v(x1.k)"),
            vectors: vec![voltage("v(vin)")],
        };
        let rules = nodes("X1 a 0 s", &[], &["Vin"]);
        // It is a signal of the table, which cannot be taken out, so its name is given.
        let mut table = ResultSet {
            plots: vec![plot(AnalysisKind::Op)],
        };
        assert!(rules.remove_from(&mut table).contains("v(x1.k)"));
        // The scale of any other result is no signal.
        let mut sweep = ResultSet {
            plots: vec![plot(AnalysisKind::DcSweep)],
        };
        assert!(!rules.remove_from(&mut sweep).contains("v(x1.k)"));
    }

    #[test]
    fn split_from_keeps_what_it_takes_out_apart_and_removes_the_same_as_remove_from() {
        let rules = nodes("", &["n001"], &["out"]);
        let plot = || PlotData {
            name: "p".into(),
            analysis: AnalysisKind::Transient,
            scale: vector("time", Quantity::Time),
            vectors: vec![
                voltage("v(out)"),
                voltage("v(n001)"),
                vector("i(v1)", Quantity::Current),
            ],
        };
        let mut a = ResultSet {
            plots: vec![plot()],
        };
        let mut b = a.clone();
        let (hidden, stash) = rules.split_from(&mut a);
        assert_eq!(rules.remove_from(&mut b), hidden);
        assert_eq!(a, b, "the results left are the same");
        assert!(
            stash.find(0, "V(N001)").is_some(),
            "found whatever the case"
        );
        assert!(
            stash.find(0, "v(out)").is_none(),
            "what stayed is not in it"
        );
        assert!(stash.find(1, "v(n001)").is_none(), "no such plot");
        assert!(!stash.is_empty());
        assert!(Stash::default().is_empty());
    }
}
