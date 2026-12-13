mod behaviour;
mod docs;

use docs::{docs_of, library_source, links, lint_is_on};

#[test]
fn the_errors_and_panics_lints_are_on() {
    let source = library_source();
    for lint in ["missing_errors_doc", "missing_panics_doc"] {
        assert!(
            lint_is_on(&source, lint) || lint_is_on(&source, "pedantic"),
            "switch on clippy::{lint} with #![warn(...)] at the top of src/lib.rs"
        );
        assert!(
            !docs::lint_is_off(&source, lint),
            "something allows or expects clippy::{lint}: write the section instead"
        );
    }
}

#[test]
fn unit_links_to_scale() {
    let docs = docs_of(&library_source(), "enum Unit");
    assert!(
        links(&docs).iter().any(|target| target == "Recipe::scale"),
        "Unit's docs should link to Recipe::scale, written as [`Recipe::scale`]"
    );
}

#[test]
fn parse_links_to_its_error_type() {
    let docs = docs_of(&library_source(), "fn parse");
    assert!(
        links(&docs)
            .iter()
            .any(|target| target.starts_with("ParseError")),
        "Recipe::parse's # Errors section should link to ParseError or its variants"
    );
}

#[test]
fn save_links_to_parse() {
    let docs = docs_of(&library_source(), "fn save");
    assert!(
        links(&docs).iter().any(|target| target == "Recipe::parse"),
        "Recipe::save's docs should link to Recipe::parse, which reads the card back"
    );
}
