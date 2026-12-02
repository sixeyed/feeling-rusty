use l5_highlighter::{find_all, first_line_with, offset_of};

const POEM: &str = "the tide comes in\nthe tide goes out\nnobody minds the tide";

#[test]
fn finds_every_occurrence_in_order() {
    assert_eq!(find_all(POEM, "tide"), ["tide", "tide", "tide"]);
    assert_eq!(find_all(POEM, "goes"), ["goes"]);
    assert!(find_all(POEM, "moon").is_empty());
}

#[test]
fn matches_do_not_overlap_and_an_empty_needle_finds_nothing() {
    assert_eq!(find_all("aaaaa", "aa").len(), 2);
    assert!(find_all("aaaaa", "").is_empty());
    assert!(find_all("", "a").is_empty());
}

#[test]
fn matches_are_slices_of_the_text_not_copies() {
    let text = String::from("the tide comes in, the tide goes out");
    let found = find_all(&text, "tide");
    assert_eq!(offset_of(&text, found[0]), Some(4));
    assert_eq!(offset_of(&text, found[1]), Some(23));
}

#[test]
fn the_needle_can_be_dropped_before_the_matches_are_used() {
    let text = String::from("the tide comes in");
    let found = {
        let needle = String::from("tide");
        find_all(&text, &needle)
    };
    let line = {
        let needle = String::from("comes");
        first_line_with(&text, &needle)
    };
    assert_eq!(found, ["tide"]);
    assert_eq!(line, Some("the tide comes in"));
}

#[test]
fn first_line_with_returns_the_whole_line_without_its_newline() {
    assert_eq!(first_line_with(POEM, "goes"), Some("the tide goes out"));
    assert_eq!(first_line_with(POEM, "tide"), Some("the tide comes in"));
    assert_eq!(first_line_with(POEM, "moon"), None);
    let line = first_line_with(POEM, "nobody").unwrap();
    assert_eq!(offset_of(POEM, line), Some(36));
}

#[test]
fn offset_of_tells_a_real_slice_from_an_equal_copy() {
    let text = String::from("the tide comes in");
    assert_eq!(offset_of(&text, &text[4..8]), Some(4));
    assert_eq!(offset_of(&text, &text), Some(0));
    // Same characters, different allocation: not a slice of `text`.
    let copy = String::from("tide");
    assert_eq!(offset_of(&text, &copy), None);
}
