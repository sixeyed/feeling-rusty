use sepval::{Dialect, Error, Reader, SyntaxError};

fn rows(text: &str) -> Vec<Vec<String>> {
    sepval::parse_str(text)
        .unwrap()
        .into_iter()
        .map(|record| record.into_fields())
        .collect()
}

#[test]
fn reads_plain_rows() {
    assert_eq!(
        rows("id,name\n1,Ana\n2,Bo\n"),
        [["id", "name"], ["1", "Ana"], ["2", "Bo"]]
    );
}

#[test]
fn last_line_does_not_need_a_newline() {
    assert_eq!(rows("a,b\nc,d"), [["a", "b"], ["c", "d"]]);
}

#[test]
fn empty_fields_are_kept() {
    assert_eq!(rows("a,,c\n,,\n"), [["a", "", "c"], ["", "", ""]]);
}

#[test]
fn blank_lines_are_skipped() {
    assert_eq!(rows("a\n\n\nb\n\n"), [["a"], ["b"]]);
}

#[test]
fn crlf_line_endings_are_understood() {
    assert_eq!(rows("a,b\r\nc,d\r\n\r\n"), [["a", "b"], ["c", "d"]]);
}

#[test]
fn empty_input_has_no_records() {
    assert!(rows("").is_empty());
}

#[test]
fn tsv_dialect_splits_on_tabs() {
    let records = sepval::parse_str_with("a\tb,c\td\n", Dialect::tsv()).unwrap();
    assert_eq!(records[0].fields(), ["a", "b,c", "d"]);
}

#[test]
fn trim_drops_padding_around_unquoted_fields() {
    let dialect = Dialect::new().trim(true);
    let records = sepval::parse_str_with("  a , b  ,c\n", dialect).unwrap();
    assert_eq!(records[0].fields(), ["a", "b", "c"]);
}

#[test]
fn a_small_buffer_still_reads_everything() {
    let text = "id,name,city\n1,Ana,Lisbon\n2,Bo,Oslo\n3,Cy,Cardiff\n";
    let records: Vec<_> = Reader::with_capacity(4, text.as_bytes(), Dialect::default())
        .collect::<Result<_, _>>()
        .unwrap();
    assert_eq!(records.len(), 4);
    assert_eq!(records[3].fields(), ["3", "Cy", "Cardiff"]);
}

#[test]
fn record_accessors_agree() {
    let records = sepval::parse_str("x,y,z\n").unwrap();
    let record = &records[0];
    assert_eq!(record.len(), 3);
    assert_eq!(record.get(1), Some("y"));
    assert_eq!(record.get(3), None);
    assert_eq!(&record[2], "z");
    assert_eq!(record.iter().collect::<Vec<_>>(), ["x", "y", "z"]);
}

#[test]
fn invalid_utf8_is_reported_with_its_line() {
    let bytes: &[u8] = b"ok\nbad\xff\n";
    let error = Reader::new(bytes).nth(1).unwrap().unwrap_err();
    assert!(matches!(
        error,
        Error::Syntax {
            line: 2,
            kind: SyntaxError::InvalidUtf8
        }
    ));
}
