//! The circuit each part is checked in (research R3). The part's definitions stand in `ext.inc`,
//! included as RigelSpice includes copied definitions (feature 023, research R3).

/// The file name of the included definitions.
pub const INCLUDE: &str = "ext.inc";

/// The element lines of a circuit using the `.model` `name` of `device_type`, or `None` for a type
/// without a test circuit.
pub fn model_circuit(name: &str, device_type: &str) -> Option<String> {
    let lines = match device_type.to_ascii_lowercase().as_str() {
        "d" => format!("D1 a 0 {name}\nR1 s a 1k\nV1 s 0 5"),
        "npn" => format!("Q1 c b 0 {name}\nRB s b 100k\nRC s c 1k\nV1 s 0 5"),
        "pnp" | "lpnp" => format!("Q1 c b s {name}\nRB b 0 100k\nRC c 0 1k\nV1 s 0 5"),
        "nmos" => format!("M1 d g 0 0 {name}\nRD s d 1k\nVG g 0 3\nV1 s 0 5"),
        "pmos" => format!("M1 d g s s {name}\nRD d 0 1k\nVG g 0 2\nV1 s 0 5"),
        "vdmos" => format!("M1 d g 0 {name}\nRD s d 1k\nVG g 0 5\nV1 s 0 10"),
        "njf" => format!("J1 d 0 0 {name}\nRD s d 1k\nV1 s 0 5"),
        "pjf" => format!("J1 d 0 0 {name}\nRD d s 1k\nV1 s 0 -5"),
        _ => return None,
    };
    Some(lines)
}

/// The supply a pin of this name gets: +5 V, −5 V or none.
fn supply(pin: &str) -> Option<i32> {
    match pin.to_ascii_lowercase().as_str() {
        "vcc" | "vdd" | "v+" | "vp" | "vpos" | "vplus" | "vs+" | "vcc+" => Some(5),
        "vee" | "vss" | "v-" | "vn" | "vneg" | "vminus" | "vs-" | "vcc-" => Some(-5),
        _ => None,
    }
}

/// The element lines of a circuit using the sub-circuit `name`: each pin on 1 MΩ to ground, or on
/// a supply when its name marks one.
pub fn subcircuit_circuit(name: &str, pins: &[String]) -> String {
    let nodes: Vec<String> = (1..=pins.len()).map(|i| format!("rsn{i}")).collect();
    let mut lines = vec![format!("X1 {} {name}", nodes.join(" "))];
    for (i, (pin, node)) in pins.iter().zip(&nodes).enumerate() {
        lines.push(match supply(pin) {
            Some(v) => format!("VS{i} {node} 0 {v}"),
            None => format!("RL{i} {node} 0 1Meg"),
        });
    }
    lines.join("\n")
}

/// The whole netlist around element lines.
pub fn netlist(elements: &str) -> String {
    format!("* rigelspice part check\n.include {INCLUDE}\n{elements}\n.op\n.end\n")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_model_type_has_a_biased_circuit_using_the_part() {
        for t in [
            "d", "NPN", "pnp", "lpnp", "nmos", "pmos", "vdmos", "njf", "pjf",
        ] {
            let c = model_circuit("PART1", t).unwrap();
            assert!(c.lines().next().unwrap().ends_with(" PART1"), "{t}: {c}");
            assert!(c.contains("V1 s 0"), "{t}");
        }
        assert!(
            model_circuit("PN", "lpnp")
                .unwrap()
                .starts_with("Q1 c b s PN")
        );
        assert_eq!(model_circuit("x", "ako:"), None);
        assert_eq!(model_circuit("x", "sw"), None);
    }

    #[test]
    fn sub_circuit_pins_get_loads_or_supplies() {
        let pins: Vec<String> = ["IN+", "in-", "VCC", "vee", "OUT", "V+"]
            .iter()
            .map(|p| (*p).to_owned())
            .collect();
        let c = subcircuit_circuit("LM358/NS", &pins);
        let lines: Vec<&str> = c.lines().collect();
        assert_eq!(lines[0], "X1 rsn1 rsn2 rsn3 rsn4 rsn5 rsn6 LM358/NS");
        assert_eq!(lines[1], "RL0 rsn1 0 1Meg");
        assert_eq!(lines[3], "VS2 rsn3 0 5");
        assert_eq!(lines[4], "VS3 rsn4 0 -5");
        assert_eq!(lines[6], "VS5 rsn6 0 5");
    }

    #[test]
    fn the_netlist_includes_the_definitions_and_runs_an_operating_point() {
        let n = netlist("R1 a 0 1k");
        assert!(n.starts_with('*'));
        assert!(n.contains(".include ext.inc\nR1 a 0 1k\n.op\n.end\n"));
    }
}
