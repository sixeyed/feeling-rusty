use std::borrow::Cow;

use l5_highlighter::Highlighter;

#[test]
fn matches_are_wrapped_in_square_brackets_by_default() {
    let highlighter = Highlighter::new("tide");
    assert_eq!(
        highlighter.highlight("the tide comes in, the tide goes out"),
        "the [tide] comes in, the [tide] goes out"
    );
}

#[test]
fn matches_at_the_very_start_and_end_are_wrapped_too() {
    let highlighter = Highlighter::new("ab");
    assert_eq!(highlighter.highlight("ab"), "[ab]");
    assert_eq!(highlighter.highlight("abab"), "[ab][ab]");
    assert_eq!(highlighter.highlight("ab-ab"), "[ab]-[ab]");
}

#[test]
fn custom_markers_can_be_any_length() {
    let highlighter = Highlighter::with_markers("tide", "<mark>", "</mark>");
    assert_eq!(
        highlighter.highlight("the tide comes in"),
        "the <mark>tide</mark> comes in"
    );
    assert_eq!(highlighter.needle(), "tide");
}

#[test]
fn text_with_a_match_comes_back_owned() {
    let highlighter = Highlighter::new("tide");
    let marked = highlighter.highlight("the tide comes in");
    assert!(matches!(marked, Cow::Owned(_)));
}

#[test]
fn text_without_a_match_comes_back_borrowed() {
    let highlighter = Highlighter::new("moon");
    let text = String::from("the tide comes in");
    let unchanged = highlighter.highlight(&text);
    assert!(matches!(unchanged, Cow::Borrowed(_)));
    // Not just equal: the very same bytes we passed in.
    assert_eq!(unchanged.as_ptr(), text.as_ptr());
    assert_eq!(unchanged.len(), text.len());
}

#[test]
fn an_empty_needle_never_changes_the_text() {
    let highlighter = Highlighter::new("");
    assert!(matches!(
        highlighter.highlight("anything"),
        Cow::Borrowed(_)
    ));
}

#[test]
fn the_result_outlives_the_highlighter() {
    let text = String::from("the tide comes in");
    let (marked, unchanged) = {
        let needle = String::from("tide");
        let highlighter = Highlighter::new(&needle);
        (
            highlighter.highlight(&text),
            highlighter.highlight("dry land"),
        )
    };
    assert_eq!(marked, "the [tide] comes in");
    assert_eq!(unchanged, "dry land");
}
