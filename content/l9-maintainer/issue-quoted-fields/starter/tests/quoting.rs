use sepval::{Dialect, Error, Reader, SyntaxError};

fn first_row(text: &str) -> Vec<String> {
    sepval::parse_str(text).unwrap().remove(0).into_fields()
}

#[test]
fn quotes_protect_delimiters() {
    assert_eq!(first_row("a,\"b,c\",d\n"), ["a", "b,c", "d"]);
}

#[test]
fn doubled_quotes_are_one_literal_quote() {
    assert_eq!(first_row("\"say \"\"hi\"\"\",x\n"), ["say \"hi\"", "x"]);
}

#[test]
fn a_quoted_field_may_be_empty() {
    assert_eq!(first_row("\"\",a\n"), ["", "a"]);
}

#[test]
fn quoted_fields_may_span_lines() {
    let records = sepval::parse_str("a,\"two\nlines\"\nb,c\n").unwrap();
    assert_eq!(records[0].fields(), ["a", "two\nlines"]);
    assert_eq!(records[1].fields(), ["b", "c"]);
}

#[test]
fn a_quote_inside_an_unquoted_field_is_literal() {
    assert_eq!(first_row("5\" nail,x\n"), ["5\" nail", "x"]);
}

#[test]
fn quoted_fields_keep_their_padding_when_trimming() {
    let dialect = Dialect::new().trim(true);
    let records = sepval::parse_str_with("a , \"  b  \" , c\n", dialect).unwrap();
    assert_eq!(records[0].fields(), ["a", "  b  ", "c"]);
}

#[test]
fn text_after_a_closing_quote_is_an_error() {
    let error = sepval::parse_str("ok\n\"a\"b,c\n").unwrap_err();
    assert_eq!(
        error.to_string(),
        "line 2: unexpected `b` after closing quote"
    );
}

#[test]
fn an_unclosed_quote_is_an_error() {
    let error = sepval::parse_str("a,\"never closed\n").unwrap_err();
    assert!(matches!(
        error,
        Error::Syntax {
            kind: SyntaxError::UnterminatedQuote,
            ..
        }
    ));
}

#[test]
fn reader_stops_after_an_error() {
    let mut reader = Reader::new("\"a\"b\nmore\n".as_bytes());
    assert!(reader.next().unwrap().is_err());
    assert!(reader.next().is_none());
}

#[test]
fn custom_quote_character() {
    let dialect = Dialect::new().quote(b'\'');
    let records = sepval::parse_str_with("'it''s, fine',x\n", dialect).unwrap();
    assert_eq!(records[0].fields(), ["it's, fine", "x"]);
}
