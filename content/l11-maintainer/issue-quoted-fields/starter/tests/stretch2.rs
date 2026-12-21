use sepval::Dialect;

fn trimmed(text: &str) -> Vec<Vec<String>> {
    sepval::parse_str_with(text, Dialect::new().trim(true))
        .unwrap()
        .into_iter()
        .map(|record| record.into_fields())
        .collect()
}

/// The padded export from the follow-up comment on the issue.
const PADDED_EXPORT: &str = "\
id   , name , note
1    , Ana  , \"likes tea\"
2    , Bo   , \"no sugar\"
3    , Cy   , none
4    , Di   , \"oat milk\"
";

#[test]
fn the_padded_export_from_the_issue_is_trimmed_on_every_row() {
    assert_eq!(
        trimmed(PADDED_EXPORT),
        [
            ["id", "name", "note"],
            ["1", "Ana", "likes tea"],
            ["2", "Bo", "no sugar"],
            ["3", "Cy", "none"],
            ["4", "Di", "oat milk"],
        ]
    );
}

#[test]
fn first_field_is_trimmed_after_a_row_that_ends_with_a_quoted_field() {
    assert_eq!(trimmed("a,\"b\"\nc  ,d\n"), [["a", "b"], ["c", "d"]]);
}

#[test]
fn a_single_column_is_trimmed_after_a_quoted_row() {
    assert_eq!(
        trimmed("\"quoted\"\nplain  \t\nlast \n"),
        [["quoted"], ["plain"], ["last"]]
    );
}

#[test]
fn trimming_survives_a_quoted_field_at_the_end_of_a_crlf_line() {
    assert_eq!(trimmed("a,\"b\"\r\nc  ,d\r\n"), [["a", "b"], ["c", "d"]]);
}

#[test]
fn quoted_fields_still_keep_their_padding() {
    assert_eq!(
        trimmed("x , \"  keep  \"\n\"  me too  \" , y  \n"),
        [["x", "  keep  "], ["  me too  ", "y"]]
    );
}

#[test]
fn nothing_is_trimmed_when_trim_is_off() {
    let records = sepval::parse_str("a,\"b\"\nc  ,d \n").unwrap();
    assert_eq!(records[1].fields(), ["c  ", "d "]);
}
