//! Reading Qucs-S library files (`library/*.lib`).
//!
//! The format is that of `qucs/components/libcomp.cpp` (`LibComp::loadSection`): a header line,
//! then `<Component NAME>` blocks holding the sections `Description`, `Model`, `Spice` and
//! `Symbol`, and tags naming attached files.

use std::collections::HashSet;

/// The kind of a part's model.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ModelShape {
    /// One `<Diode …>` component line.
    Diode,
    /// One `<_BJT …>` component line.
    Bjt,
    /// One `<_MOSFET …>` component line.
    Mosfet,
    /// One `<VDMOS …>` component line.
    Vdmos,
    /// Another component line, which has no RigelSpice symbol.
    OtherComponent,
    /// A sub-circuit netlist (`.Def:`), possibly with a SPICE form.
    Subcircuit,
    /// No Qucs model; only another form.
    Missing,
}

impl ModelShape {
    /// Whether the model is a single component line that a schematic can hold.
    pub fn is_component_line(self) -> bool {
        matches!(
            self,
            ModelShape::Diode | ModelShape::Bjt | ModelShape::Mosfet | ModelShape::Vdmos
        )
    }
}

/// One `<Component>` of a library.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct LibEntry {
    /// Part name.
    pub name: String,
    /// Description lines, trimmed, without empty ones.
    pub description: Vec<String>,
    /// The lines of the `<Model>` section as they are, without trailing white space.
    pub model: Vec<String>,
    /// Files the part attaches (`<…Attach "file">`).
    pub attached: Vec<String>,
}

impl LibEntry {
    /// The kind of the model.
    pub fn shape(&self) -> ModelShape {
        let Some(first) = self.model.first().map(|l| l.trim_start()) else {
            return ModelShape::Missing;
        };
        if first.starts_with(".Def:") {
            return ModelShape::Subcircuit;
        }
        match first
            .strip_prefix('<')
            .and_then(|l| l.split_whitespace().next())
        {
            Some("Diode") => ModelShape::Diode,
            Some("_BJT") => ModelShape::Bjt,
            Some("_MOSFET") => ModelShape::Mosfet,
            Some("VDMOS") => ModelShape::Vdmos,
            Some(_) => ModelShape::OtherComponent,
            None => ModelShape::Missing,
        }
    }
}

/// The entries of a library file.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Library {
    /// The first entry of every name, in file order. Qucs-S reads the first.
    pub entries: Vec<LibEntry>,
    /// The names of later entries that repeat one.
    pub duplicates: Vec<String>,
}

/// The lines between `<tag>` and `</tag>`, without the empty ones around them.
fn section<'a>(block: &[&'a str], tag: &str) -> Vec<&'a str> {
    let open = format!("<{tag}>");
    let close = format!("</{tag}>");
    let mut inside = false;
    let mut lines = Vec::new();
    for line in block {
        let trimmed = line.trim();
        if trimmed == close {
            break;
        }
        if inside {
            lines.push(line.trim_end());
        } else if trimmed == open {
            inside = true;
        }
    }
    while lines.first().is_some_and(|l| l.is_empty()) {
        lines.remove(0);
    }
    while lines.last().is_some_and(|l| l.is_empty()) {
        lines.pop();
    }
    lines
}

/// The quoted names of the `<…Attach "a" "b">` tags of a block.
fn attached(block: &[&str]) -> Vec<String> {
    block
        .iter()
        .map(|l| l.trim())
        .filter(|l| {
            l.strip_prefix('<')
                .and_then(|l| l.split_whitespace().next())
                .is_some_and(|tag| tag.ends_with("Attach"))
        })
        .flat_map(|l| l.split('"').skip(1).step_by(2))
        .filter(|name| !name.is_empty())
        .map(str::to_owned)
        .collect()
}

/// Parses the text of a `.lib` file.
///
/// # Errors
///
/// Returns a message when the text is not a Qucs library or a component is not closed.
pub fn parse(text: &str) -> Result<Library, String> {
    let lines: Vec<&str> = text.lines().collect();
    if !lines
        .first()
        .is_some_and(|l| l.starts_with("<Qucs Library "))
    {
        return Err("not a Qucs library".to_owned());
    }
    let mut library = Library::default();
    let mut seen = HashSet::new();
    let mut i = 0;
    while i < lines.len() {
        let Some(name) = lines[i]
            .strip_prefix("<Component ")
            .and_then(|rest| rest.trim_end().strip_suffix('>'))
        else {
            i += 1;
            continue;
        };
        let length = lines[i..]
            .iter()
            .position(|l| l.trim_end() == "</Component>")
            .ok_or_else(|| format!("component '{name}' is not closed"))?;
        let block = &lines[i..i + length];
        i += length + 1;
        if !seen.insert(name.to_owned()) {
            library.duplicates.push(name.to_owned());
            continue;
        }
        library.entries.push(LibEntry {
            name: name.to_owned(),
            description: section(block, "Description")
                .into_iter()
                .map(str::trim)
                .filter(|l| !l.is_empty())
                .map(str::to_owned)
                .collect(),
            model: section(block, "Model")
                .into_iter()
                .map(str::to_owned)
                .collect(),
            attached: attached(block),
        });
    }
    Ok(library)
}

#[cfg(test)]
mod tests {
    use super::*;

    const SAMPLE: &str = r#"<Qucs Library 0.0.10 "Sample">

<Component D1>
  <Description>
    a diode

    Manufacturer: X
  </Description>
  <Model>
    <Diode D_ 1 0 0 -26 13 0 0 "1p" 1>
  </Model>
</Component>

<Component sub>
  <Description>
  </Description>
  <Model>
.Def:Sample_sub _a _b
  Diode:D1 _a _b Is="1"
.Def:End
  </Model>
  <Spice>
.subckt Sample_sub gnd a b
.ends
  </Spice>
<SpiceAttach "x.cir" "y.cir">
<ModelIncludes "z.lst">
</Component>

<Component D1>
  <Model>
    <JFET J_ 1>
  </Model>
</Component>
"#;

    #[test]
    fn entries_sections_and_duplicates() {
        let library = parse(SAMPLE).unwrap();
        assert_eq!(library.duplicates, ["D1"]);
        let [diode, sub] = library.entries.as_slice() else {
            panic!("two entries");
        };
        assert_eq!(diode.name, "D1");
        assert_eq!(diode.description, ["a diode", "Manufacturer: X"]);
        assert_eq!(diode.shape(), ModelShape::Diode);
        assert_eq!(diode.model, [r#"    <Diode D_ 1 0 0 -26 13 0 0 "1p" 1>"#]);
        assert!(diode.attached.is_empty());
        assert_eq!(sub.shape(), ModelShape::Subcircuit);
        assert_eq!(sub.model.len(), 3);
        assert_eq!(sub.attached, ["x.cir", "y.cir"]);
    }

    #[test]
    fn other_shapes_and_bad_files() {
        let text = "<Qucs Library 1 \"s\">\n<Component j>\n<Model>\n<JFET J 1>\n</Model>\n\
                    </Component>\n<Component n>\n</Component>\n";
        let shapes: Vec<ModelShape> = parse(text)
            .unwrap()
            .entries
            .iter()
            .map(LibEntry::shape)
            .collect();
        assert_eq!(shapes, [ModelShape::OtherComponent, ModelShape::Missing]);
        assert!(!ModelShape::OtherComponent.is_component_line());
        assert!(parse("hello").is_err());
        assert!(parse("<Qucs Library 1 \"s\">\n<Component j>\n").is_err());
    }
}
