//! Asking Qucs-S to write library parts as ngspice netlists (research R1).
//!
//! Qucs-S looks for its libraries in `../share/qucs-s/library` beside the folder of its program
//! (`qucs/main.cpp`), so the program and the libraries are copied into a folder of that layout,
//! with a private home folder. Nothing outside that folder is written.

use std::collections::HashMap;
use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;

/// The DC analysis that every exported schematic holds; Qucs-S writes no netlist without one.
const ANALYSIS: &str = r#"<.DC DC1 1 100 50000 0 38 0 0 "26.85" 0 "0.001" 0 "1 pA" 0 "1 uV" 0 "no" 0 "150" 0 "no" 0 "none" 0 "CroutLU" 0>"#;

/// How many component lines are placed in one row.
const COLUMNS: usize = 40;

/// Distance between two placed parts.
const SPACING: usize = 200;

/// The netlist lines of one exported part.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Instance {
    /// The element line that instantiates the part, as Qucs-S wrote it.
    pub element: String,
    /// The lines that define what the element line refers to.
    pub definition: Vec<String>,
}

/// A relocated copy of Qucs-S.
#[derive(Clone, Debug)]
pub struct Qucs {
    program: PathBuf,
    work: PathBuf,
}

fn copy_folder(from: &Path, to: &Path) -> Result<(), String> {
    let wrong = |e: std::io::Error| format!("cannot copy {}: {e}", from.display());
    fs::create_dir_all(to).map_err(wrong)?;
    for entry in fs::read_dir(from).map_err(wrong)? {
        let entry = entry.map_err(wrong)?;
        let target = to.join(entry.file_name());
        if entry.file_type().map_err(wrong)?.is_dir() {
            copy_folder(&entry.path(), &target)?;
        } else {
            fs::copy(entry.path(), target).map_err(wrong)?;
        }
    }
    Ok(())
}

impl Qucs {
    /// Copies `program` and the `library` folder into `work`.
    ///
    /// # Errors
    ///
    /// Returns a message naming the program or folder that is missing or cannot be copied.
    pub fn new(program: &Path, library: &Path, work: &Path) -> Result<Self, String> {
        if !program.is_file() {
            return Err(format!("no Qucs-S program at {}", program.display()));
        }
        if !library.is_dir() {
            return Err(format!("no library folder at {}", library.display()));
        }
        copy_folder(library, &work.join("share/qucs-s/library"))?;
        for folder in ["bin", "home/.config"] {
            fs::create_dir_all(work.join(folder)).map_err(|e| e.to_string())?;
        }
        let copy = work.join("bin/qucs-s");
        fs::copy(program, &copy).map_err(|e| format!("cannot copy {}: {e}", program.display()))?;
        Ok(Self {
            program: copy,
            work: work.to_owned(),
        })
    }

    /// Writes a schematic with `components` and returns the netlist Qucs-S makes of it. `tag`
    /// names the files, so that exports may run side by side.
    ///
    /// # Errors
    ///
    /// Returns a message when Qucs-S cannot be run or writes no netlist.
    pub fn export(&self, tag: &str, components: &[String]) -> Result<String, String> {
        let input = self.work.join(format!("{tag}.sch"));
        let output = self.work.join(format!("{tag}.cir"));
        fs::write(&input, schematic(components)).map_err(|e| e.to_string())?;
        let home = self.work.join("home");
        let run = Command::new(&self.program)
            .args(["-n", "--ngspice", "-i"])
            .arg(&input)
            .arg("-o")
            .arg(&output)
            .env("HOME", &home)
            .env("XDG_CONFIG_HOME", home.join(".config"))
            .env("QT_QPA_PLATFORM", "offscreen")
            .output()
            .map_err(|e| format!("cannot run Qucs-S: {e}"))?;
        let netlist = fs::read_to_string(&output).unwrap_or_default();
        if !run.status.success() || !netlist.contains(".control") {
            let said: Vec<String> = String::from_utf8_lossy(&run.stderr)
                .lines()
                .filter(|l| !l.contains("QFont"))
                .map(str::to_owned)
                .collect();
            return Err(format!(
                "Qucs-S wrote no netlist for {tag} ({}): {}",
                run.status,
                said.join("; ")
            ));
        }
        Ok(netlist)
    }
}

/// The text of a schematic that holds `components`.
pub fn schematic(components: &[String]) -> String {
    let mut out = String::from(
        "<Qucs Schematic 26.1.1>\n<Properties>\n</Properties>\n<Symbol>\n</Symbol>\n<Components>\n",
    );
    for line in components.iter().map(String::as_str).chain([ANALYSIS]) {
        out.push_str("  ");
        out.push_str(line);
        out.push('\n');
    }
    out.push_str(
        "</Components>\n<Wires>\n</Wires>\n<Diagrams>\n</Diagrams>\n<Paintings>\n</Paintings>\n",
    );
    out
}

/// A library component line renamed to `P<n>` and moved to a place of its own, or `None` when
/// the line has no such fields.
pub fn line_instance(line: &str, n: usize) -> Option<String> {
    let mut fields: Vec<String> = line.trim().splitn(6, ' ').map(str::to_owned).collect();
    if fields.len() < 6 {
        return None;
    }
    fields[1] = format!("P{n}");
    fields[2] = "1".to_owned();
    fields[3] = (SPACING * (n % COLUMNS + 1)).to_string();
    fields[4] = (SPACING * (n / COLUMNS + 1)).to_string();
    Some(fields.join(" "))
}

/// The schematic line of the library part `name` of `library`, called `P<n>`.
pub fn library_instance(n: usize, library: &str, name: &str) -> String {
    format!(r#"<Lib P{n} 1 200 200 10 10 0 0 "{library}" 0 "{name}" 0>"#)
}

/// The netlist lines before the simulation script, without the comment that names the file.
fn circuit(netlist: &str) -> impl Iterator<Item = &str> {
    netlist
        .lines()
        .skip(1)
        .take_while(|l| !l.trim().eq_ignore_ascii_case(".control"))
}

/// The number of the part that the element name `word` belongs to: `P<n>`, possibly after the
/// element letter.
fn part_number(word: &str) -> Option<usize> {
    let rest = if word.starts_with('P') {
        word
    } else {
        word.get(1..)?
    };
    rest.strip_prefix('P')?.parse().ok()
}

/// The instances of a netlist of component lines: for every part its element line and the model
/// line that follows it.
pub fn line_netlist(netlist: &str) -> HashMap<usize, Instance> {
    let lines: Vec<&str> = circuit(netlist).collect();
    lines
        .windows(2)
        .filter(|pair| {
            pair[1]
                .trim_start()
                .to_ascii_uppercase()
                .starts_with(".MODEL ")
        })
        .filter_map(|pair| {
            let n = part_number(pair[0].split_whitespace().next()?)?;
            let instance = Instance {
                element: pair[0].trim().to_owned(),
                definition: vec![pair[1].trim().to_owned()],
            };
            Some((n, instance))
        })
        .collect()
}

/// The instance of a netlist of one library part `P<n>`: its `X` line and everything else.
pub fn library_netlist(netlist: &str, n: usize) -> Option<Instance> {
    let name = format!("XP{n}");
    let is_element = |line: &str| line.split_whitespace().next() == Some(name.as_str());
    let element = circuit(netlist).find(|l| is_element(l))?.trim().to_owned();
    let definition = circuit(netlist)
        .filter(|l| !is_element(l))
        .map(|l| l.trim_end().to_owned())
        .collect();
    Some(Instance {
        element,
        definition,
    })
}

/// The Qucs-S version that the first comment of a netlist names.
pub fn version(netlist: &str) -> Option<&str> {
    netlist
        .lines()
        .next()?
        .strip_prefix("* Qucs ")?
        .split_whitespace()
        .next()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn schematic_lines() {
        let part = line_instance(r#"<Diode D_1_ 1 0 0 -26 13 0 0 "222p" 1>"#, 41).unwrap();
        assert_eq!(part, r#"<Diode P41 1 400 400 -26 13 0 0 "222p" 1>"#);
        assert_eq!(line_instance("<Diode x>", 1), None);
        let text = schematic(&[part]);
        assert!(text.starts_with("<Qucs Schematic 26.1.1>\n"));
        assert!(text.contains("<Components>\n  <Diode P41 "));
        assert!(text.contains("\n  <.DC DC1 "));
        assert_eq!(
            library_instance(7, "LEDs", "red"),
            r#"<Lib P7 1 200 200 10 10 0 0 "LEDs" 0 "red" 0>"#
        );
    }

    #[test]
    fn component_line_netlists_are_split_by_part() {
        let netlist = "* Qucs 26.1.1  /tmp/x.sch\nDP1 0 0 DMOD_P1 AREA=1.0\n.MODEL DMOD_P1 D (Is=1 )\n\
                       MP12 a b c c MMOD_P12 L=1\n.MODEL MMOD_P12 NMOS (Vt0=1)\n\n.control\nop\n";
        let parts = line_netlist(netlist);
        assert_eq!(parts.len(), 2);
        assert_eq!(parts[&1].element, "DP1 0 0 DMOD_P1 AREA=1.0");
        assert_eq!(parts[&12].definition, [".MODEL MMOD_P12 NMOS (Vt0=1)"]);
        assert_eq!(version(netlist), Some("26.1.1"));
    }

    #[test]
    fn a_library_netlist_keeps_its_definition() {
        let netlist = "* Qucs 26.1.1  /tmp/x.sch\n\n.SUBCKT L_x gnd a\nR1 a 0 1\n.ENDS\n  \n\
                       XP3 0 _net0 L_x\n\n.control\nop\n.endc\n.END\n";
        let part = library_netlist(netlist, 3).unwrap();
        assert_eq!(part.element, "XP3 0 _net0 L_x");
        assert!(part.definition.contains(&".SUBCKT L_x gnd a".to_owned()));
        assert!(!part.definition.iter().any(|l| l.contains("XP3")));
        assert!(!part.definition.iter().any(|l| l.contains(".control")));
        assert_eq!(library_netlist(netlist, 4), None);
    }
}
