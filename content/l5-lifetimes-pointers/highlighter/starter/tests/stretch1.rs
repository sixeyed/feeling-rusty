use l5_highlighter::{offset_of, Highlighter};

#[test]
fn a_highlighter_remembers_its_needle() {
    let highlighter = Highlighter::new("tide");
    assert_eq!(highlighter.needle(), "tide");
}

#[test]
fn the_highlighter_borrows_its_needle_rather_than_copying_it() {
    let needle = String::from("tide");
    let highlighter = Highlighter::new(&needle);
    assert_eq!(highlighter.needle().as_ptr(), needle.as_ptr());
}

#[test]
fn one_highlighter_searches_many_texts() {
    let highlighter = Highlighter::new("tide");
    assert_eq!(highlighter.matches("the tide comes in").len(), 1);
    assert_eq!(highlighter.matches("tide after tide").len(), 2);
    assert!(highlighter.matches("no sea here").is_empty());
}

#[test]
fn matches_are_slices_of_the_searched_text() {
    let text = String::from("tide after tide");
    let highlighter = Highlighter::new("tide");
    let found = highlighter.matches(&text);
    assert_eq!(offset_of(&text, found[0]), Some(0));
    assert_eq!(offset_of(&text, found[1]), Some(11));
}

#[test]
fn matches_outlive_the_highlighter_that_found_them() {
    let text = String::from("tide after tide");
    let found = {
        let highlighter = Highlighter::new("tide");
        highlighter.matches(&text)
    };
    // The highlighter is gone; the matches only ever borrowed from `text`.
    assert_eq!(found, ["tide", "tide"]);
}

#[test]
fn matches_outlive_the_needle_they_were_found_with() {
    let text = String::from("tide after tide");
    let found = {
        let needle = String::from("tide");
        let highlighter = Highlighter::new(&needle);
        highlighter.matches(&text)
    };
    // The needle and the text are borrowed separately: only `text` is still needed.
    assert_eq!(found, ["tide", "tide"]);
}

#[test]
fn the_needle_outlives_the_highlighter_that_held_it() {
    let needle = String::from("tide");
    let from_highlighter = {
        let highlighter = Highlighter::new(&needle);
        highlighter.needle()
    };
    assert_eq!(from_highlighter, "tide");
}
