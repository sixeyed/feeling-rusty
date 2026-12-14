mod behaviour;
mod docs;

use docs::{docs_of, empty_sections, library_source, links, lint_is_on};

#[test]
fn the_errors_and_panics_lints_are_on_and_each_section_says_when() {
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
    for heading in ["# Errors", "# Panics"] {
        let empty = empty_sections(&source, heading);
        assert!(
            empty.is_empty(),
            "the {heading} section on `{}` has nothing under it: say when it happens",
            empty.join("`, `")
        );
    }
}

#[test]
fn unit_links_to_scale() {
    let docs = docs_of(&library_source(), "enum Unit");
    assert!(
        links(&docs).iter().any(|target| target == "Plan::scale"),
        "Unit's docs should link to Plan::scale, written as [`Plan::scale`]"
    );
}

#[test]
fn parse_links_to_its_error_type() {
    let docs = docs_of(&library_source(), "fn parse");
    assert!(
        links(&docs)
            .iter()
            .any(|target| target.starts_with("ParseError")),
        "Plan::parse's # Errors section should link to ParseError or its variants"
    );
}

#[test]
fn save_links_to_parse() {
    let docs = docs_of(&library_source(), "fn save");
    assert!(
        links(&docs).iter().any(|target| target == "Plan::parse"),
        "Plan::save's docs should link to Plan::parse, which reads the plan back"
    );
}
