use l1_weather_station::{compass_point, lowest, summary};

/// The learner's library source, so the tests can look at its comments.
const SOURCE: &str = include_str!("../src/lib.rs");

/// Counts the lines of the source that start with `prefix`, ignoring indentation.
fn lines_starting_with(prefix: &str) -> usize {
    let mut count = 0;
    for line in SOURCE.lines() {
        if line.trim_start().starts_with(prefix) {
            count += 1;
        }
    }
    count
}

#[test]
fn crate_denies_missing_docs() {
    assert_eq!(
        lines_starting_with("#![deny(missing_docs)]"),
        1,
        "add #![deny(missing_docs)] near the top of src/lib.rs"
    );
}

#[test]
fn file_opens_with_crate_docs() {
    let first_line = SOURCE.lines().next().unwrap_or("");
    assert!(
        first_line.starts_with("//!"),
        "the first line of src/lib.rs should be a //! comment, but it is: {first_line}"
    );
}

#[test]
fn crate_docs_include_an_example() {
    assert!(
        lines_starting_with("//! ```") >= 2,
        "the //! docs need a code block: a line of //! ``` before and after the example"
    );
}

#[test]
fn at_least_two_items_have_a_doc_test() {
    assert!(
        lines_starting_with("/// ```") >= 4,
        "two /// code blocks means four lines of /// ```"
    );
}

#[test]
fn old_notes_are_gone() {
    assert!(!SOURCE.contains("TODO"), "the TODO note is done: remove it");
    assert_eq!(
        lines_starting_with("// pub fn"),
        0,
        "delete commented-out code rather than keeping it"
    );
}

#[test]
fn behaviour_is_unchanged() {
    assert_eq!(lowest(&[30, -15, 85]), -15);
    assert_eq!(compass_point(350), "N");
    assert_eq!(
        summary(&[-15, 30, 85]),
        "3 readings: low -1.5C, high 8.5C, mean 3.3C, frosts 1"
    );
}
