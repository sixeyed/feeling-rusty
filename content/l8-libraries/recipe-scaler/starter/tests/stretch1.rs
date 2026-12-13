mod behaviour;
mod docs;

use docs::{all_docs, docs_of, examples, library_source};

#[test]
fn the_example_that_panics_is_marked_should_panic() {
    let marked = examples(&all_docs(&library_source()))
        .iter()
        .any(|example| example.has("should_panic"));
    assert!(
        marked,
        "no example is marked should_panic: the one that panics on purpose needs it"
    );
}

#[test]
fn the_example_that_cannot_compile_is_marked_compile_fail() {
    let marked = examples(&all_docs(&library_source()))
        .iter()
        .any(|example| example.has("compile_fail"));
    assert!(
        marked,
        "no example is marked compile_fail: the one that shows what callers can't write needs it"
    );
}

#[test]
fn the_example_that_saves_a_file_is_marked_no_run() {
    let docs = docs_of(&library_source(), "fn save");
    let save = examples(&docs);
    assert!(
        save.iter().any(|example| example.has("no_run")),
        "Recipe::save's example should be marked no_run, so it is compiled but never writes a file"
    );
    assert!(
        save.iter().any(|example| example.code.contains(")?;")),
        "Recipe::save's example should pass its errors on with ?, as the old one did"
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
