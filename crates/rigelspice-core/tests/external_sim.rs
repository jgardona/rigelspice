//! Feature 023, US1 and US3: netlists of the file components and their results in ngspice.

mod common_external;

use common_external::{library, place, read, text};

use rigelspice_core::netlist::generate;
use rigelspice_core::schematic::{
    ComponentKind, ComponentParams, GenericDevice, NetlistBlock, Schematic, XspiceDevice,
};
use rigelspice_core::units::Value;

fn source(s: &mut Schematic, node: &str, volts: &str) {
    let mut params = ComponentParams::defaults(ComponentKind::DcVoltageSource);
    assert!(params.set("dc", Value::new(volts)));
    place(s, -40, params, &[node, "0"]);
}

fn load(s: &mut Schematic, x: i32, node: &str, ohms: &str) {
    let mut params = ComponentParams::defaults(ComponentKind::Resistor);
    assert!(params.set("r", Value::new(ohms)));
    place(s, x, params, &[node, "0"]);
}

#[test]
fn nodes_follow_pin_order_and_equal_parts_share_one_wrapper() {
    let mut s = Schematic::new("t");
    let divider = ComponentParams::SpiceLibrary(library("two_parts.lib", "divider"));
    place(&mut s, 0, divider.clone(), &["a", "b", "0"]);
    place(&mut s, 40, divider.clone(), &["c", "d", "0"]);
    let mut other = library("two_parts.lib", "divider");
    other
        .set_params(vec![("k".to_owned(), "3".to_owned())])
        .unwrap();
    place(
        &mut s,
        80,
        ComponentParams::SpiceLibrary(other),
        &["e", "f", "0"],
    );
    let netlist = generate(&s).unwrap();
    let text = netlist.text();
    assert!(text.contains("\nX1 a b 0 rsx_divider\n"), "{text}");
    assert!(text.contains("\nX2 c d 0 rsx_divider\n"), "{text}");
    assert!(text.contains("\nX3 e f 0 rsx_divider_2\n"), "{text}");
    assert!(
        text.contains("X0 rsx_p1 rsx_p2 rsx_p3 divider k=3"),
        "{text}"
    );
    assert_eq!(netlist.externals.len(), 2);
}

#[test]
fn a_device_without_a_part_stops_generation() {
    let mut s = Schematic::new("t");
    place(
        &mut s,
        0,
        ComponentParams::defaults(ComponentKind::SpiceLibrary),
        &[],
    );
    assert!(generate(&s).unwrap_err().to_string().starts_with("X1 "));
}

#[test]
fn generic_lines_are_made_of_the_entries() {
    let mut s = Schematic::new("t");
    let generic = GenericDevice::new(2, 'r', "", "4.7k").unwrap();
    place(
        &mut s,
        0,
        ComponentParams::SpiceGeneric(generic),
        &["a", "b"],
    );
    let xspice = XspiceDevice::new("v,vd,[d,d]", "m1").unwrap();
    place(
        &mut s,
        40,
        ComponentParams::XspiceGeneric(xspice),
        &["a", "b", "c", "d", "e"],
    );
    let text = generate(&s).unwrap().text();
    assert!(text.contains("\nRGD1 a b 4.7k\n"), "{text}");
    assert!(
        text.contains("\nA1 %v(a) %vd(b c) [%d(d) %d(e)] m1\n"),
        "{text}"
    );
}

/// Expected values follow from the resistor dividers of the project's test models.
#[cfg(feature = "ngspice-tests")]
mod ngspice {
    use std::time::Duration;

    use crate::common_external::definition;
    use rigelspice_core::document::format::to_text;
    use rigelspice_core::sim::compat::CompatMode;
    use rigelspice_core::sim::ngspice::NgspiceSimulator;
    use rigelspice_core::sim::results::ResultSet;
    use rigelspice_core::sim::{RunRequest, RunStatus, Simulator};

    use super::*;

    fn run(s: &Schematic, mode: CompatMode) -> ResultSet {
        let mut run = NgspiceSimulator::new()
            .start(RunRequest {
                netlist: generate(s).unwrap().text(),
                working_dir_hint: None,
                ngspice_path: None,
                compat_mode: mode,
            })
            .expect("ngspice starts");
        loop {
            match run.poll() {
                RunStatus::Running => std::thread::sleep(Duration::from_millis(10)),
                RunStatus::Succeeded(out) => return out.results.clone().expect("results"),
                other => panic!("{other:?}"),
            }
        }
    }

    fn close(results: &ResultSet, node: &str, expected: f64) {
        let name = format!("v({node})");
        let plot = &results.plots[0];
        // The first variable of an operating point is kept as the plot's scale.
        let value = plot
            .vector(&name)
            .or_else(|| (plot.scale.name == name).then_some(&plot.scale))
            .unwrap_or_else(|| panic!("no {name}"))
            .data
            .real_parts()[0];
        assert!(
            (value - expected).abs() <= 0.01 * expected.abs(),
            "{name} = {value}, expected {expected}"
        );
    }

    #[test]
    fn same_named_helpers_of_two_files_stay_apart() {
        let mut s = Schematic::new("t");
        source(&mut s, "in", "1");
        for (x, file, part, out) in [
            (0, "helpers_a.lib", "res_a", "oa"),
            (40, "helpers_b.lib", "res_b", "ob"),
        ] {
            let device = ComponentParams::SpiceLibrary(library(file, part));
            place(&mut s, x, device, &["in", out]);
            load(&mut s, x + 20, out, "1k");
        }
        text(&mut s, ".op");
        let results = run(&s, CompatMode::NotSet);
        close(&results, "oa", 0.5);
        close(&results, "ob", 0.25);
    }

    /// Regression: the pins of a wrapper took the name of the model `N1` of the file, and
    /// ngspice stopped with "could not find a valid modelname".
    /// Expected value: the gate is at 0 V, so the transistor is off and no current flows
    /// through the 1 kOhm resistor: v(o) is the 1 V of the source (analytical).
    #[test]
    fn a_model_named_like_a_wrapper_pin_simulates() {
        let mut s = Schematic::new("t");
        source(&mut s, "in", "1");
        let mut resistor = ComponentParams::defaults(ComponentKind::Resistor);
        assert!(resistor.set("r", Value::new("1k")));
        place(&mut s, 40, resistor, &["in", "o"]);
        let device = ComponentParams::SpiceLibrary(library("pin_names.lib", "pulldown"));
        place(&mut s, 0, device, &["0", "o", "0"]);
        text(&mut s, ".op");
        let results = run(&s, CompatMode::NotSet);
        close(&results, "o", 1.0);
    }

    #[test]
    fn parameters_includes_and_sections_take_effect() {
        let mut s = Schematic::new("t");
        source(&mut s, "in", "3");
        let mut divider = library("two_parts.lib", "divider");
        divider
            .set_params(vec![("k".to_owned(), "{1+1}".to_owned())])
            .unwrap();
        place(
            &mut s,
            0,
            ComponentParams::SpiceLibrary(divider),
            &["in", "d", "0"],
        );
        // 2 kΩ inside, in parallel with the 2 kΩ of the section `slow`: 1 kΩ.
        let top = ComponentParams::SpiceLibrary(library("includes/main.lib", "top"));
        place(&mut s, 40, top, &["in", "t"]);
        load(&mut s, 60, "t", "1k");
        text(&mut s, ".op");
        let results = run(&s, CompatMode::NotSet);
        close(&results, "d", 1.0);
        close(&results, "t", 1.5);
    }

    #[test]
    fn pspice_parts_run_in_the_pspice_modes() {
        let mut s = Schematic::new("t");
        source(&mut s, "in", "1");
        let mut control = ComponentParams::defaults(ComponentKind::DcVoltageSource);
        assert!(control.set("dc", Value::new("5")));
        place(&mut s, -80, control, &["c", "0"]);
        let switch = ComponentParams::SpiceLibrary(library("pspice_switch.lib", "psw"));
        place(&mut s, 0, switch, &["in", "o", "c"]);
        load(&mut s, 40, "o", "1k");
        text(&mut s, ".op");
        for mode in [CompatMode::PsLibraries, CompatMode::PsNetlist] {
            close(&run(&s, mode), "o", 0.999);
        }
    }

    #[test]
    fn netlist_generic_and_xspice_devices_simulate() {
        let mut s = Schematic::new("t");
        source(&mut s, "in", "2");
        let mut block = NetlistBlock::default();
        block.set_definition(std::sync::Arc::new(
            read("block.cir")
                .block(&["in".to_owned(), "out".to_owned()])
                .unwrap(),
        ));
        place(
            &mut s,
            0,
            ComponentParams::SpiceNetlist(block),
            &["in", "b"],
        );
        let generic = GenericDevice::new(2, 'R', "", "1k").unwrap();
        place(
            &mut s,
            40,
            ComponentParams::SpiceGeneric(generic),
            &["in", "g"],
        );
        load(&mut s, 60, "g", "1k");
        let gain = XspiceDevice::new("v,v", "amp").unwrap();
        place(
            &mut s,
            80,
            ComponentParams::XspiceGeneric(gain),
            &["in", "x"],
        );
        load(&mut s, 100, "x", "1k");
        text(&mut s, ".model amp gain(gain=3)\n.op");
        let results = run(&s, CompatMode::NotSet);
        close(&results, "b", 1.0);
        close(&results, "g", 1.0);
        close(&results, "x", 6.0);
        // The helper keeps the definition of a part usable twice.
        assert_eq!(definition("two_parts.lib", "series").pins().len(), 2);
    }

    #[test]
    fn a_block_from_a_file_with_a_title_simulates() {
        let mut s = Schematic::new("t");
        source(&mut s, "in", "1");
        let mut block = NetlistBlock::default();
        let file = read("titled.cir");
        block.set_definition(std::sync::Arc::new(file.block(&file.nodes()).unwrap()));
        place(
            &mut s,
            0,
            ComponentParams::SpiceNetlist(block),
            &["in", "out", "0"],
        );
        text(&mut s, ".op");
        close(&run(&s, CompatMode::NotSet), "out", 0.5);
    }

    /// FR-008: the saved file is complete by itself.
    #[test]
    fn a_saved_circuit_runs_with_ngspice_alone() {
        let mut s = Schematic::new("saved");
        source(&mut s, "in", "1");
        let device = ComponentParams::SpiceLibrary(library("helpers_b.lib", "res_b"));
        place(&mut s, 0, device, &["in", "o"]);
        load(&mut s, 20, "o", "1k");
        text(&mut s, ".control\nop\nprint v(o)\nquit\n.endc");
        let path = std::env::temp_dir().join(format!("rigelspice-023-{}.cir", std::process::id()));
        std::fs::write(&path, to_text(&s)).unwrap();
        let out = std::process::Command::new("ngspice")
            .arg("-b")
            .arg(&path)
            .output()
            .expect("ngspice on PATH");
        std::fs::remove_file(&path).unwrap();
        let printed = String::from_utf8_lossy(&out.stdout);
        // 3 kΩ inside the part over a 1 kΩ load.
        assert!(printed.contains("v(o) = 2.500000e-01"), "{printed}");
    }
}
