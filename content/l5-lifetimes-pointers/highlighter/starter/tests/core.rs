use l5_highlighter::{find_all, find_first, first_line_with, offset_of};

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

#[test]
fn find_first_picks_the_earliest_match_and_breaks_ties_by_list_order() {
    assert_eq!(
        find_first(POEM, &["goes", "comes", "moon"]),
        Some(("comes", "comes"))
    );
    assert_eq!(find_first(POEM, &["ti", "tide"]), Some(("ti", "ti")));
    assert_eq!(find_first(POEM, &["tide", "ti"]), Some(("tide", "tide")));
    // An empty needle would "match" at 0; it never counts.
    assert_eq!(find_first(POEM, &["", "comes"]), Some(("comes", "comes")));
    assert_eq!(find_first(POEM, &["moon", ""]), None);
    assert_eq!(find_first(POEM, &[]), None);
}

#[test]
fn find_first_hands_back_the_callers_needle_and_a_slice_of_the_text() {
    let text = String::from("the tide comes in");
    let comes = String::from("comes");
    let tide = String::from("tide");
    let (needle, found) = find_first(&text, &[comes.as_str(), tide.as_str()]).unwrap();
    // Not just equal: the needle is the caller's own, the match is in `text`.
    assert_eq!(needle.as_ptr(), tide.as_ptr());
    assert_eq!(offset_of(&text, found), Some(4));
    assert_eq!(found.len(), 4);
}

#[test]
fn the_needle_and_the_match_can_each_outlive_the_other() {
    let text = String::from("the tide comes in");
    let found = {
        let tide = String::from("tide");
        let needles = vec![tide.as_str(), "moon"];
        find_first(&text, &needles).map(|(_, found)| found)
    };
    // The needles have gone; the match only ever borrowed from `text`.
    assert_eq!(found, Some("tide"));

    let keywords = [String::from("moon"), String::from("tide")];
    let which = {
        let text = String::from("the tide comes in");
        let needles: Vec<&str> = keywords.iter().map(String::as_str).collect();
        find_first(&text, &needles).map(|(needle, _)| needle)
    };
    // The text and the list have gone; the needle borrowed from `keywords`.
    assert_eq!(which, Some("tide"));
}
