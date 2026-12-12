//! Acceptance tests for issue #87.
//!
//! The reporter found that whether a row fails depends on what comes before
//! it in the file, so most of these checks are repeated with many different
//! amounts of data in front of the interesting part.

use sepval::{Error, Reader, SyntaxError};
use std::io::{self, Read};

/// The row from the issue, as it appears in the reporter's file.
const REPORTED_ROW: &str =
    "5312,\"Hartley & Sons\",\"Leave at the \"\"back gate\"\", not reception\",2026-11-12\n";

/// Parses `tail` once for each of a few hundred different lengths of
/// preceding data, handing the rows that came from `tail` to `check`.
fn wherever_it_falls(tail: &str, check: impl Fn(Result<Vec<Vec<String>>, Error>, usize)) {
    for filler in 8_000..=8_300 {
        let mut text = "x".repeat(filler);
        text.push('\n');
        text.push_str(tail);

        let rows: Result<Vec<Vec<String>>, Error> = Reader::new(text.as_bytes())
            .skip(1)
            .map(|record| record.map(|record| record.into_fields()))
            .collect();
        check(rows, filler);
    }
}

/// A source that hands over only a few bytes per `read` call, the way a
/// socket or a pipe may.
struct Trickle<'a> {
    data: &'a [u8],
    step: usize,
}

impl Read for Trickle<'_> {
    fn read(&mut self, buffer: &mut [u8]) -> io::Result<usize> {
        let count = self.step.min(buffer.len()).min(self.data.len());
        buffer[..count].copy_from_slice(&self.data[..count]);
        self.data = &self.data[count..];
        Ok(count)
    }
}

#[test]
fn the_reported_row_parses_wherever_it_falls_in_a_file() {
    wherever_it_falls(REPORTED_ROW, |rows, filler| {
        let rows = rows.unwrap_or_else(|error| panic!("after {filler} bytes: {error}"));
        assert_eq!(
            rows,
            [[
                "5312",
                "Hartley & Sons",
                "Leave at the \"back gate\", not reception",
                "2026-11-12"
            ]],
            "after {filler} bytes"
        );
    });
}

#[test]
fn a_large_export_parses_from_start_to_finish() {
    let mut export = String::from("id,customer,note,date\n");
    for id in 1..=20_000 {
        export.push_str(&format!(
            "{id},\"Customer {id}\",\"Leave at the \"\"back gate\"\", ask for \"\"{id}\"\"\",2026-11-12\n"
        ));
    }

    let mut count = 0;
    for (index, record) in Reader::new(export.as_bytes()).enumerate().skip(1) {
        let record = record.unwrap_or_else(|error| panic!("row {index}: {error}"));
        assert_eq!(
            record.get(2),
            Some(format!("Leave at the \"back gate\", ask for \"{index}\"").as_str())
        );
        count += 1;
    }
    assert_eq!(count, 20_000);
}

#[test]
fn doubled_quotes_at_the_edges_of_a_field_parse_wherever_they_fall() {
    let tail = "\"\"\"start\",\"end\"\"\",\"\"\"\"\n\"\"\"\"\"\",x\n";
    wherever_it_falls(tail, |rows, filler| {
        let rows = rows.unwrap_or_else(|error| panic!("after {filler} bytes: {error}"));
        assert_eq!(
            rows,
            [vec!["\"start", "end\"", "\""], vec!["\"\"", "x"]],
            "after {filler} bytes"
        );
    });
}

#[test]
fn doubled_quotes_parse_from_a_source_that_trickles() {
    for step in 1..=7 {
        let source = Trickle {
            data: REPORTED_ROW.as_bytes(),
            step,
        };
        let record = Reader::new(source)
            .next()
            .expect("one record")
            .unwrap_or_else(|error| panic!("{step} bytes per read: {error}"));
        assert_eq!(
            record.get(2),
            Some("Leave at the \"back gate\", not reception"),
            "{step} bytes per read"
        );
    }
}

#[test]
fn text_after_a_closing_quote_is_still_rejected_wherever_it_falls() {
    wherever_it_falls("a,b\n\"closed\"oops,c\n", |rows, filler| {
        let error = rows.expect_err("`\"closed\"oops` is malformed");
        assert!(
            matches!(
                error,
                Error::Syntax {
                    line: 3,
                    kind: SyntaxError::TextAfterQuote('o')
                }
            ),
            "after {filler} bytes: got {error:?}"
        );
    });
}

#[test]
fn an_unclosed_quote_is_still_an_error_wherever_it_falls() {
    // The input ends straight after a doubled quote, still inside the field.
    wherever_it_falls("a,\"never closed\"\"", |rows, filler| {
        let error = rows.expect_err("the quote is never closed");
        assert!(
            matches!(
                error,
                Error::Syntax {
                    kind: SyntaxError::UnterminatedQuote,
                    ..
                }
            ),
            "after {filler} bytes: got {error:?}"
        );
    });
}

#[test]
fn a_quoted_field_at_the_very_end_of_the_input_parses_wherever_it_falls() {
    wherever_it_falls("a,\"say \"\"hi\"\"\"", |rows, filler| {
        let rows = rows.unwrap_or_else(|error| panic!("after {filler} bytes: {error}"));
        assert_eq!(rows, [["a", "say \"hi\""]], "after {filler} bytes");
    });
}
