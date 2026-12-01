//! Math signals: the list of expressions over result signals and the rules by which it changes
//! (spec 003, FR-026 to FR-029).

use rigelspice_core::signal::math::{Expression, MathError};
use rigelspice_core::signal::unlabeled::Reason;
use rigelspice_core::sim::PlotData;

use super::ac::AcQuantity;
use super::view::PlotView;

/// A signal defined by an expression, calculated again for every result.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct MathSignal {
    /// Its name, different from every other signal.
    pub name: String,
    /// The expression over result signals.
    pub expression: String,
}

impl MathSignal {
    /// Whether every signal that the expression uses is among the results of `plot`.
    pub fn available(&self, plot: &PlotData) -> bool {
        Expression::parse(&self.expression).is_ok_and(|e| e.unit(plot).is_ok())
    }
}

/// The trace name `trace` of the signal `old` under the name `new`: AC traces add a suffix.
fn renamed(trace: &str, old: &str, new: &str) -> Option<String> {
    if trace == old {
        return Some(new.to_owned());
    }
    let signal = AcQuantity::strip(trace)?;
    (signal == old).then(|| format!("{new}{}", &trace[signal.len()..]))
}

impl PlotView {
    /// Adds a math signal and shows it, or with `editing` replaces that one, keeping what is
    /// shown, measured and compared under the new name. An empty `name` stands for the
    /// expression itself.
    ///
    /// # Errors
    ///
    /// The expression is wrong or uses a signal that `plot` does not have (one that was hidden is
    /// reported with the reason), or the name is already in use. Nothing changes then.
    pub fn save_math(
        &mut self,
        editing: Option<usize>,
        name: &str,
        expression: &str,
        plot: &PlotData,
    ) -> Result<(), MathError> {
        let expression = expression.trim();
        Expression::parse(expression)?
            .unit(plot)
            .map_err(|error| self.explain(error))?;
        let name = match name.trim() {
            "" => expression,
            name => name,
        };
        let of_results = std::iter::once(&plot.scale)
            .chain(&plot.vectors)
            .any(|v| v.name.eq_ignore_ascii_case(name));
        let of_math = self
            .math
            .iter()
            .enumerate()
            .any(|(i, m)| Some(i) != editing && m.name.eq_ignore_ascii_case(name));
        if of_results || of_math {
            return Err(MathError::NameInUse(name.to_owned()));
        }
        let signal = MathSignal {
            name: name.to_owned(),
            expression: expression.to_owned(),
        };
        match editing.filter(|&i| i < self.math.len()) {
            Some(i) => {
                let old = std::mem::replace(&mut self.math[i], signal).name;
                self.rename_signal(&old, name);
            }
            None => {
                self.math.push(signal);
                self.selected.show(name);
            }
        }
        self.reset = true;
        Ok(())
    }

    /// Says of an unknown signal that was taken out of the results why it cannot be used.
    fn explain(&self, error: MathError) -> MathError {
        let MathError::UnknownSignal { name, position } = error else {
            return error;
        };
        match self.hidden.reason(&name) {
            Some(Reason::UnlabeledNode) => MathError::UnlabeledNode { name, position },
            Some(Reason::Inside) => MathError::Inside { name, position },
            None => MathError::UnknownSignal { name, position },
        }
    }

    /// Removes a math signal, with everything that referred to it.
    pub fn remove_math(&mut self, index: usize) {
        if index >= self.math.len() {
            return;
        }
        let name = self.math.remove(index).name;
        let is_it = |trace: &str| renamed(trace, &name, &name).is_some();
        self.selected.hide(&name);
        self.measured.retain(|m| !is_it(&m.signal));
        if self.compare.iter().flatten().any(|s| is_it(s)) {
            self.compare = [None, None];
        }
        self.reset = true;
    }

    fn rename_signal(&mut self, old: &str, new: &str) {
        let apply = |name: &mut String| {
            if let Some(n) = renamed(name, old, new) {
                *name = n;
            }
        };
        self.selected.rename(old, new);
        self.measured.iter_mut().for_each(|m| apply(&mut m.signal));
        self.compare.iter_mut().flatten().for_each(apply);
        for cursor in self.x_cursors.iter_mut().flatten() {
            if let Some(attach) = cursor.attach.as_mut() {
                apply(&mut attach.signal);
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::super::fixtures::*;
    use super::*;
    use rigelspice_core::geometry::{GridPoint, Orientation};
    use rigelspice_core::netlist::generate_lenient;
    use rigelspice_core::schematic::edit::place_component;
    use rigelspice_core::schematic::{ComponentKind, Schematic};
    use rigelspice_core::signal::unlabeled::UnlabeledNodes;
    use rigelspice_core::sim::{Quantity, ResultSet, Vector};

    #[test]
    fn renaming_and_removing_carry_what_referred_to_the_signal() {
        let plot = tran();
        let mut view = view_of(&plot);
        view.save_math(None, "d", "v(out) * 2", &plot).unwrap();
        view.set_measured("d", true, &plot.analysis);
        view.compare = [Some("d".into()), Some("v(out)".into())];
        view.cached_traces(&plot);
        view.place_x(0, 1e-3);
        view.attach(0, Some("d"));
        let color = view.selected.slot("d");
        view.save_math(Some(0), "d", "v(out) * 4", &plot).unwrap();
        assert_eq!(view.selected.slot("d"), color);
        view.save_math(Some(0), "e", "v(out) * 3", &plot).unwrap();
        assert!(view.selected.contains("e"));
        assert_eq!(view.selected.slot("e"), color);
        assert_eq!(view.measured[0].signal, "e");
        assert_eq!(view.compare[0].as_deref(), Some("e"));
        let attach = view.x_cursors[0].as_ref().unwrap().attach.clone();
        assert_eq!(attach.unwrap().signal, "e");
        view.remove_math(0);
        assert!(view.math.is_empty() && view.measured.is_empty());
        assert_eq!(view.compare, [None, None]);
        assert!(!view.selected.contains("e"));
        assert_eq!(renamed("e dB", "e", "f").as_deref(), Some("f dB"));
        assert_eq!(renamed("ee", "e", "f"), None);
    }

    #[test]
    fn a_hidden_voltage_is_refused_with_its_reason() {
        // A resistor with unconnected terminals: both nodes get generated names.
        let mut s = Schematic::default();
        place_component(
            &mut s,
            ComponentKind::Resistor,
            GridPoint::new(0, 0),
            Orientation::default(),
        );
        let mut plot = tran();
        plot.vectors.push(Vector {
            name: "v(n001)".into(),
            ..plot.vectors[0].clone()
        });
        for (name, quantity) in [
            ("v(x1.m)", Quantity::Voltage),
            ("i(e.x1.e1)", Quantity::Current),
        ] {
            plot.vectors.push(Vector {
                name: name.into(),
                quantity,
                ..plot.vectors[0].clone()
            });
        }
        let mut results = ResultSet { plots: vec![plot] };
        let hidden = UnlabeledNodes::of(&generate_lenient(&s)).remove_from(&mut results);
        let plot = results.plots[0].clone();
        let mut view = view_of(&plot);
        view.save_math(None, "d", "v(out) * 2", &plot).unwrap();
        view.set_hidden(hidden);
        for (editing, expression, name, position) in [
            (None, "v(out) - v(n001)", "v(n001)", 10),
            (None, "\"V(N001)\"", "V(N001)", 1),
            (Some(0), "v(n001)", "v(n001)", 1),
        ] {
            let refused = MathError::UnlabeledNode {
                name: name.into(),
                position,
            };
            assert_eq!(
                view.save_math(editing, "x", expression, &plot),
                Err(refused)
            );
        }
        for name in ["v(x1.m)", "i(e.x1.e1)"] {
            let inside = MathError::Inside {
                name: name.into(),
                position: 1,
            };
            assert_eq!(view.save_math(None, "x", name, &plot), Err(inside));
        }
        assert_eq!(view.math.len(), 1);
        assert_eq!(view.math[0].expression, "v(out) * 2");
        // A signal that never existed is still unknown.
        let unknown = view.save_math(None, "x", "v(zz)", &plot);
        assert!(matches!(unknown, Err(MathError::UnknownSignal { .. })));
        // New results forget what was hidden in the old ones.
        view.on_new_results(&results);
        let forgotten = view.save_math(None, "x", "v(n001)", &plot);
        assert!(matches!(forgotten, Err(MathError::UnknownSignal { .. })));
    }

    #[test]
    fn math_traces_are_calculated_and_kept_across_runs() {
        let plot = tran();
        let mut view = view_of(&plot);
        view.save_math(None, "twice", "v(out) * 2", &plot).unwrap();
        let cache = view.cached_traces(&plot);
        let trace = cache.traces.iter().find(|t| t.name == "twice").unwrap();
        assert_eq!(trace.ys, [0.0, 1.0, 2.0]);
        // After the two result signals that are displayed.
        assert_eq!(trace.color.index(), 2);
        let without = plot_of(&["i(v1)"]);
        view.on_new_results(&ResultSet {
            plots: vec![without.clone()],
        });
        assert!(!view.math[0].available(&without));
        assert!(view.selected.contains("twice"));
        // The current that the transient result also had is still shown; `twice` is not.
        let cache = view.cached_traces(&without);
        let names: Vec<&str> = cache.traces.iter().map(|t| t.name.as_str()).collect();
        assert_eq!(names, ["i(v1)"]);
    }
}
