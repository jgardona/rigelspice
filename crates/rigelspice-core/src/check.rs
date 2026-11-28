//! Pre-simulation checks (FR-030). Warnings never block a run; the user may proceed anyway.

use std::fmt;

use crate::connectivity::Connectivity;
use crate::schematic::{ComponentKind, ComponentParams, Schematic};

/// A problem found before simulation.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum CheckWarning {
    /// The circuit has no ground symbol; ngspice needs node `0`.
    NoGround,
    /// A terminal is not connected to anything else.
    UnconnectedTerminal {
        /// Component designator.
        designator: String,
        /// Terminal name (`p`, `n`, `cp`, `cn`).
        terminal: String,
    },
    /// No analysis command (`.tran`, `.ac`, `.dc`, `.op`, … or a `.control` command) was found.
    NoAnalysis,
    /// A current-controlled switch refers to a voltage source that does not exist.
    MissingSwitchControl {
        /// Switch designator.
        switch: String,
        /// The control source it names.
        control: String,
    },
}

impl fmt::Display for CheckWarning {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            CheckWarning::NoGround => {
                write!(
                    f,
                    "The circuit has no ground; ngspice needs a reference node (0)."
                )
            }
            CheckWarning::UnconnectedTerminal {
                designator,
                terminal,
            } => write!(f, "Terminal '{terminal}' of {designator} is not connected."),
            CheckWarning::NoAnalysis => write!(
                f,
                "No analysis is defined; add .tran, .ac, .dc or .op in a text block."
            ),
            CheckWarning::MissingSwitchControl { switch, control } => write!(
                f,
                "{switch} is controlled by '{control}', which is not a voltage source in the circuit."
            ),
        }
    }
}

const ANALYSIS_DIRECTIVES: [&str; 9] = [
    ".tran", ".ac", ".dc", ".op", ".noise", ".tf", ".sens", ".pz", ".disto",
];
const CONTROL_COMMANDS: [&str; 5] = ["tran", "ac", "dc", "op", "run"];

/// Returns `true` when the text defines at least one analysis, either as a directive or as a
/// command inside a `.control` section.
pub fn has_analysis(text: &str) -> bool {
    let mut in_control = false;
    for line in text.lines() {
        let line = line.trim();
        let first = line
            .split_whitespace()
            .next()
            .unwrap_or("")
            .to_ascii_lowercase();
        if first == ".control" {
            in_control = true;
            continue;
        }
        if first == ".endc" {
            in_control = false;
            continue;
        }
        if in_control {
            if CONTROL_COMMANDS.contains(&first.as_str()) {
                return true;
            }
        } else if ANALYSIS_DIRECTIVES.contains(&first.as_str()) {
            return true;
        }
    }
    false
}

/// Returns `true` when some text line starts with `name` as its first word (an element defined
/// in a text block), ignoring case.
fn defined_in_text(s: &Schematic, name: &str) -> bool {
    s.text_blocks.iter().any(|t| {
        t.text.lines().any(|l| {
            l.split_whitespace()
                .next()
                .is_some_and(|w| w.eq_ignore_ascii_case(name))
        })
    })
}

/// Runs every check.
pub fn check(s: &Schematic, conn: &Connectivity) -> Vec<CheckWarning> {
    let mut warnings = Vec::new();
    if !s
        .components
        .iter()
        .any(|c| c.kind() == ComponentKind::Ground)
    {
        warnings.push(CheckWarning::NoGround);
    }
    for c in &s.components {
        let Some(designator) = &c.designator else {
            continue;
        };
        for (i, terminal) in c.kind().terminals().iter().enumerate() {
            let alone = conn
                .terminal_net(c.id, i)
                .is_none_or(|net| net.terminals.len() < 2);
            if alone {
                warnings.push(CheckWarning::UnconnectedTerminal {
                    designator: designator.to_string(),
                    terminal: terminal.name.to_owned(),
                });
            }
        }
    }
    let all_text: String = s
        .text_blocks
        .iter()
        .map(|t| t.text.as_str())
        .collect::<Vec<_>>()
        .join("\n");
    if !has_analysis(&all_text) {
        warnings.push(CheckWarning::NoAnalysis);
    }
    for c in &s.components {
        if let ComponentParams::CurrentSwitch(p, _) = &c.params {
            let control = p.control.as_str();
            let is_source = s.component_by_designator(control).is_some_and(|src| {
                matches!(
                    src.kind(),
                    ComponentKind::DcVoltageSource | ComponentKind::AcVoltageSource
                )
            });
            if !is_source && !defined_in_text(s, control) {
                warnings.push(CheckWarning::MissingSwitchControl {
                    switch: c
                        .designator
                        .as_ref()
                        .map_or_else(String::new, ToString::to_string),
                    control: control.to_owned(),
                });
            }
        }
    }
    warnings
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::geometry::{GridPoint, Orientation};
    use crate::schematic::TextOrigin;
    use crate::schematic::edit::{add_text_block, place_component, set_param};
    use crate::units::Value;

    fn p(x: i32, y: i32) -> GridPoint {
        GridPoint::new(x, y)
    }

    fn run(s: &Schematic) -> Vec<CheckWarning> {
        check(s, &Connectivity::build(s, &Default::default()))
    }

    #[test]
    fn empty_circuit_warns_no_ground_and_no_analysis() {
        let w = run(&Schematic::default());
        assert_eq!(w, vec![CheckWarning::NoGround, CheckWarning::NoAnalysis]);
    }

    #[test]
    fn unconnected_terminal_is_named() {
        let mut s = Schematic::default();
        place_component(
            &mut s,
            ComponentKind::Resistor,
            p(0, 0),
            Orientation::default(),
        );
        place_component(
            &mut s,
            ComponentKind::Ground,
            p(2, 0),
            Orientation::default(),
        );
        add_text_block(&mut s, p(0, 9), ".op", TextOrigin::User);
        let w = run(&s);
        assert_eq!(
            w,
            vec![CheckWarning::UnconnectedTerminal {
                designator: "R1".into(),
                terminal: "p".into()
            }]
        );
    }

    #[test]
    fn complete_circuit_has_no_warnings() {
        let mut s = Schematic::default();
        place_component(
            &mut s,
            ComponentKind::Resistor,
            p(0, 0),
            Orientation::default(),
        );
        place_component(
            &mut s,
            ComponentKind::Ground,
            p(2, 0),
            Orientation::default(),
        );
        place_component(
            &mut s,
            ComponentKind::Ground,
            p(-2, 0),
            Orientation::default(),
        );
        add_text_block(&mut s, p(0, 9), "* sim\n.TRAN 1u 1m", TextOrigin::User);
        assert!(run(&s).is_empty());
    }

    #[test]
    fn analysis_detection() {
        assert!(has_analysis(".ac dec 10 1 1meg"));
        assert!(has_analysis(".control\nrun\n.endc"));
        assert!(has_analysis(".control\n  tran 1u 1m\n.endc"));
        assert!(!has_analysis(".param r=1k\n.include x.lib"));
        assert!(!has_analysis("tran 1u 1m"));
    }

    #[test]
    fn missing_switch_control() {
        let mut s = Schematic::default();
        let w = place_component(
            &mut s,
            ComponentKind::CurrentSwitch,
            p(0, 0),
            Orientation::default(),
        );
        set_param(&mut s, w, "control", Value::new("Vsense"));
        let warnings = run(&s);
        assert!(warnings.contains(&CheckWarning::MissingSwitchControl {
            switch: "W1".into(),
            control: "Vsense".into()
        }));
        add_text_block(&mut s, p(0, 9), "Vsense a b 0", TextOrigin::User);
        assert!(
            !run(&s)
                .iter()
                .any(|w| matches!(w, CheckWarning::MissingSwitchControl { .. }))
        );
    }
}
