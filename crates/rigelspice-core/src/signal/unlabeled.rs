//! Which signals of a result are not offered: the voltages of nodes that the user did not name,
//! and the currents inside subcircuits (spec 011).
//!
//! Only signals that are known to be such are recognized, so that signals created by a script,
//! whatever their name and type, are never taken for them (research R2 and R3).

use std::collections::{HashMap, HashSet};

use crate::netlist::Netlist;
use crate::netlist::reader::{Line, read};
use crate::sim::{Quantity, ResultSet, Vector};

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

/// The signals that were taken out of one result set: their names with the reason, and their
/// data, which a probe can bring back (spec 015).
///
/// The data is moved out of the results, not copied, so it costs no memory beyond what the
/// results held before.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct HiddenSignals {
    /// Why each removed signal was removed, by normalized name.
    reasons: HashMap<String, Reason>,
    /// The removed vectors of each plot, by normalized name; the index is that of the plot.
    withheld: Vec<HashMap<String, Vector>>,
    /// Names, normalized, that a probe brought back: they are no longer refused.
    revealed: HashSet<String>,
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
        let mut hidden = HiddenSignals::default();
        for plot in &mut results.plots {
            if plot.is_operating_point()
                && let Some(reason) = self.reason(&plot.scale)
            {
                hidden.reasons.insert(normalized(&plot.scale.name), reason);
            }
            let mut withheld = HashMap::new();
            let (gone, kept): (Vec<Vector>, Vec<Vector>) = std::mem::take(&mut plot.vectors)
                .into_iter()
                .partition(|vector| self.contains(vector));
            plot.vectors = kept;
            for vector in gone {
                let reason = self.reason(&vector).unwrap_or(Reason::Inside);
                let name = normalized(&vector.name);
                hidden.reasons.insert(name.clone(), reason);
                withheld.insert(name, vector);
            }
            hidden.withheld.push(withheld);
        }
        hidden
    }
}

impl HiddenSignals {
    /// Whether `name`, as written in a math expression, is one of the removed signals. Spaces and
    /// letter case are ignored.
    pub fn contains(&self, name: &str) -> bool {
        self.reason(name).is_some()
    }

    /// Why the signal `name`, as written in a math expression, was removed; `None` when it was
    /// not, or when a probe brought it back. Spaces and letter case are ignored.
    pub fn reason(&self, name: &str) -> Option<Reason> {
        let name = normalized(name);
        if self.revealed.contains(&name) {
            return None;
        }
        self.reasons.get(&name).copied()
    }

    /// The data of the removed signal `name` in the plot with index `plot`, whether or not it is
    /// revealed; `None` when that plot never held it.
    pub fn withheld(&self, plot: usize, name: &str) -> Option<&Vector> {
        self.withheld.get(plot)?.get(&normalized(name))
    }

    /// Sets the signals that probes bring back: exactly these stop being refused, and no other.
    /// Names that were not removed have no effect.
    pub fn set_revealed<S: AsRef<str>>(&mut self, names: impl IntoIterator<Item = S>) {
        self.revealed = names.into_iter().map(|n| normalized(n.as_ref())).collect();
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

    /// Two plots, each with the unlabeled `v(n001)` and the labeled `v(Vin)`; the data of
    /// `v(n001)` is `[5, 5]` in the first and `[7, 7]` in the second (spec 015, research R1).
    fn two_plots() -> ResultSet {
        let plot = |level: f64| PlotData {
            name: "p".into(),
            analysis: AnalysisKind::Transient,
            scale: vector("time", Quantity::Time),
            vectors: vec![
                Vector {
                    name: "v(n001)".into(),
                    quantity: Quantity::Voltage,
                    data: VectorData::Real(vec![level, level]),
                },
                voltage("v(Vin)"),
            ],
        };
        ResultSet {
            plots: vec![plot(5.0), plot(7.0)],
        }
    }

    #[test]
    fn removed_vectors_are_kept_with_their_samples() {
        let mut results = two_plots();
        let hidden = nodes("X1 a 0 s", &["n001"], &["Vin"]).remove_from(&mut results);
        for (index, level) in [(0, 5.0), (1, 7.0)] {
            assert!(results.plots[index].vector("v(n001)").is_none());
            let kept = hidden.withheld(index, "V(N001)").expect("withheld");
            assert_eq!(kept.data, VectorData::Real(vec![level, level]));
        }
        assert!(hidden.withheld(0, "v(vin)").is_none(), "a listed signal");
        assert!(hidden.withheld(2, "v(n001)").is_none(), "no such plot");
    }

    #[test]
    fn revealing_frees_the_named_signals_and_no_other() {
        let mut results = two_plots();
        let mut hidden = nodes("X1 a 0 s", &["n001"], &["Vin"]).remove_from(&mut results);
        hidden.set_revealed(["v(N001)"]);
        assert!(!hidden.contains("v(n001)"));
        // The data stays available, and a signal that was never removed is not affected.
        assert!(hidden.withheld(0, "v(n001)").is_some());
        assert!(!hidden.contains("v(vin)"));
        // Replacing the set refuses it again; nothing else was revealed.
        hidden.set_revealed(Vec::<String>::new());
        assert!(hidden.contains("v(n001)"));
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
}
