mod behaviour;
mod docs;

use docs::{code_only, doc_blocks, docs_of, examples, library_source, lint_is_off, lint_is_on};

#[test]
fn the_missing_docs_lint_stays_on() {
    let source = library_source();
    assert!(
        !lint_is_off(&source, "missing_docs"),
        "something allows or expects missing_docs: take it out and write the docs instead"
    );
    assert!(
        lint_is_on(&source, "missing_docs"),
        "keep #![warn(missing_docs)] at the top of src/lib.rs"
    );
    assert!(
        !code_only(&source).contains("doc(hidden)"),
        "#[doc(hidden)] hides an item from the docs and from the lint: document it instead"
    );
}

#[test]
fn every_doc_comment_starts_with_a_one_line_summary() {
    for block in doc_blocks(&library_source()) {
        let summary = block.lines[0].trim();
        let item = &block.item;
        assert!(
            !summary.is_empty() && !summary.starts_with("```") && !summary.starts_with('#'),
            "the docs on `{item}` start with {summary:?}: start them with a summary sentence, \
             and put any heading or example after it"
        );
        let runs_on = block
            .lines
            .get(1)
            .is_some_and(|next| !next.trim().is_empty());
        assert!(
            summary.ends_with('.') || !runs_on,
            "the summary on `{item}` runs onto a second line: the whole sentence must fit on \
             the first line, with a blank /// line after it"
        );
        assert!(
            summary.split_whitespace().count() >= 3 && summary.ends_with('.'),
            "the summary on `{item}`, {summary:?}, is too short: write a sentence of at least \
             three words, ending with a full stop"
        );
    }
}

#[test]
fn scale_has_an_example_that_checks_its_answer() {
    let docs = docs_of(&library_source(), "fn scale");
    assert!(
        docs.lines().any(|line| line.trim() == "# Examples"),
        "give Plan::scale's docs an # Examples section"
    );
    assert!(
        examples(&docs)
            .iter()
            .any(|example| example.runs() && example.code.contains("assert")),
        "Plan::scale's example should run and check its answer with assert_eq! or assert!"
    );
}
