//! Regression tests for bugs found after release. Each one fails on the
//! version that had the bug.

use sepval::{Dialect, Reader};

fn rows(capacity: usize, text: &str, dialect: Dialect) -> Vec<Vec<String>> {
    Reader::with_capacity(capacity, text.as_bytes(), dialect)
        .map(|record| record.map(|record| record.into_fields()))
        .collect::<Result<_, _>>()
        .unwrap_or_else(|error| panic!("buffer of {capacity} bytes: {error}"))
}

#[test]
fn doubled_quote_split_across_a_buffer_boundary_is_one_literal_quote() {
    // A 4-byte buffer makes the first read `"ab"` and the second start with
    // `"c",`, so the two quotes of the pair arrive in different reads.
    let text = "\"ab\"\"c\",d\n";
    assert_eq!(&text[3..5], "\"\"", "the pair sits at bytes 3 and 4");
    assert_eq!(rows(4, text, Dialect::default()), [["ab\"c", "d"]]);
}

#[test]
fn doubled_quotes_parse_the_same_at_every_buffer_size() {
    let text = "id,note\n1,\"Leave at the \"\"back gate\"\", not reception\"\n2,\"\"\"\"\n";
    let expected = [
        vec!["id", "note"],
        vec!["1", "Leave at the \"back gate\", not reception"],
        vec!["2", "\""],
    ];
    for capacity in 1..=text.len() {
        assert_eq!(
            rows(capacity, text, Dialect::default()),
            expected,
            "buffer of {capacity} bytes"
        );
    }
}

#[test]
fn first_field_is_trimmed_after_a_row_ending_in_a_quoted_field() {
    let text = "1  , \"likes tea\"\n2  , none\n";
    assert_eq!(
        rows(sepval::DEFAULT_CAPACITY, text, Dialect::new().trim(true)),
        [["1", "likes tea"], ["2", "none"]]
    );
}
