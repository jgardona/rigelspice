//! Feature 034: the `.rsym` file (contracts/symbol-file.md).

use rigelspice_core::symbol::format::{
    MAX_BYTES, SymbolFormatError, from_text, load, save, to_text,
};
use rigelspice_core::symbol::{Item, Pin, Point, Symbol, SymbolError};

const EXAMPLE: &str = r#"{
  "format": "rigelspice-symbol",
  "version": 1,
  "name": "regulator",
  "description": "Adjustable regulator",
  "pins": [
    { "name": "IN",  "at": [-400, 0], "label": [20, 0],  "align": "left",   "show": true },
    { "name": "ADJ", "at": [0, 300],  "label": [-20, 0], "align": "center", "show": true },
    { "name": "OUT", "at": [400, 0],  "label": [-20, 0], "align": "right",  "show": true }
  ],
  "items": [
    { "rect": { "a": [-400, -300], "b": [400, 300], "filled": false } },
    { "text": { "at": [0, 0], "text": "REG", "size": 100, "align": "center" } }
  ]
}"#;

fn example() -> Symbol {
    from_text(EXAMPLE).expect("the example of the contract")
}

#[test]
fn the_example_of_the_contract_reads() {
    let symbol = example();
    assert_eq!(symbol.name, "regulator");
    let names: Vec<&str> = symbol.pins.iter().map(|p| p.name.as_str()).collect();
    assert_eq!(names, ["IN", "ADJ", "OUT"]);
    assert_eq!(symbol.pins[1].at, Point::new(0, 300));
    assert!(matches!(symbol.items[0], Item::Rect { filled: false, .. }));
}

#[test]
fn writing_and_reading_again_gives_the_same_text() {
    let first = to_text(&example());
    let second = to_text(&from_text(&first).expect("written text"));
    assert_eq!(first, second);
    assert!(first.ends_with("}\n"));
    let at = |key: &str| first.find(key).expect(key);
    assert!(at("\"format\"") < at("\"version\""));
    assert!(at("\"description\"") < at("\"pins\""));
    assert!(at("\"pins\"") < at("\"items\""));
}

#[test]
fn what_is_not_a_symbol_is_refused() {
    let replaced = |from: &str, to: &str| from_text(&EXAMPLE.replacen(from, to, 1));
    for bad in [
        from_text("not json"),
        replaced("rigelspice-symbol", "something"),
        replaced(
            "\"name\": \"regulator\",",
            "\"name\": \"regulator\", \"extra\": 1,",
        ),
        replaced("\"rect\"", "\"blob\""),
    ] {
        assert!(
            matches!(bad, Err(SymbolFormatError::NotSymbol(_))),
            "{bad:?}"
        );
    }
    assert_eq!(
        replaced("\"version\": 1", "\"version\": 2"),
        Err(SymbolFormatError::Newer(2))
    );
    assert_eq!(
        replaced("[-400, 0]", "[-450, 0]"),
        Err(SymbolFormatError::Invalid(SymbolError::OffGrid(
            "IN".into()
        )))
    );
    assert_eq!(
        from_text(&" ".repeat(MAX_BYTES + 1)),
        Err(SymbolFormatError::TooLarge)
    );
}

#[test]
fn files_are_saved_and_loaded_and_errors_name_them() {
    let dir = std::env::temp_dir().join(format!("rigel-symbol-{}", std::process::id()));
    std::fs::create_dir_all(&dir).expect("temporary folder");
    let path = dir.join("reg.rsym");
    save(&example(), &path).expect("saved");
    assert_eq!(load(&path).expect("loaded"), example());

    let mut bad = example();
    bad.name = String::new();
    assert!(save(&bad, &path).is_err());
    assert_eq!(load(&path).expect("unchanged"), example());

    let message = load(&dir.join("missing.rsym"))
        .expect_err("missing")
        .to_string();
    assert!(message.contains("missing.rsym"), "{message}");
    std::fs::remove_dir_all(dir).expect("cleanup");
}

#[test]
fn pins_that_share_a_name_or_have_none_keep_their_order() {
    let mut symbol = Symbol::new("s");
    symbol.pins = ["vcc", "", "vcc"]
        .iter()
        .zip(0..)
        .map(|(name, i)| Pin {
            name: (*name).to_owned(),
            at: Point::new(i * 100, 0),
            ..Pin::default()
        })
        .collect();
    let read = from_text(&to_text(&symbol)).expect("read");
    assert_eq!(read, symbol);
}
