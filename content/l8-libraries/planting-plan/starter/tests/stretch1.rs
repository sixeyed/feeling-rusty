mod behaviour;
mod docs;

use docs::{all_docs, docs_of, examples, library_source, Example};

/// The examples in the docs of each item named, one after another.
fn examples_on(items: &[&str]) -> Vec<Example> {
    let source = library_source();
    items
        .iter()
        .flat_map(|item| examples(&docs_of(&source, item)))
        .collect()
}

#[test]
fn the_example_that_panics_is_marked_should_panic() {
    let new = examples_on(&["fn new"]);
    assert!(
        new.iter().any(|example| example.has("should_panic")),
        "Plan::new's example panics on purpose: mark it should_panic"
    );
    assert!(
        !new.iter().any(|example| example.has("no_run")),
        "an example on Plan::new is marked no_run: the panic is the point, so let it run as \
         should_panic"
    );
}

#[test]
fn the_example_that_cannot_compile_is_marked_compile_fail() {
    let shows_the_literal = examples_on(&["struct Plan", "fn new"])
        .iter()
        .any(|example| {
            let code: String = example.code.split_whitespace().collect();
            example.has("compile_fail") && code.contains("Plan{")
        });
    assert!(
        shows_the_literal,
        "the example that writes a Plan as a struct literal shows what callers can't write: keep \
         it on Plan, marked compile_fail"
    );
}

#[test]
fn the_example_that_saves_a_file_is_marked_no_run() {
    let save = examples_on(&["fn save"]);
    let saves: Vec<_> = save
        .iter()
        .filter(|example| example.is_rust() && example.code.contains(".save("))
        .collect();
    assert!(
        saves.iter().any(|example| example.has("no_run")),
        "Plan::save's example, the one that calls save, should be marked no_run, so it is \
         compiled but never writes a file"
    );
    assert!(
        saves
            .iter()
            .any(|example| example.has("no_run") && example.code.contains(")?;")),
        "Plan::save's example should pass its errors on with ?, as the old one did"
    );
}

#[test]
fn examples_use_question_mark_and_none_is_ignored() {
    for example in examples(&all_docs(&library_source())) {
        assert!(
            !example.has("ignore"),
            "an example is marked ignore, so it's never checked: make it pass instead"
        );
        assert!(
            !example.code.contains(".unwrap()") && !example.code.contains(".expect("),
            "an example uses unwrap or expect:\n{}\nuse ? with a hidden Ok line instead",
            example.code
        );
    }
}
