use l7_bank_import::{import, ImportError};
use std::error::Error;
use std::io::{self, BufReader, Cursor, ErrorKind, Read};
use std::num::{IntErrorKind, ParseIntError};

const HEADER: &str = "# Fernhollow Bank, current account\nACCOUNT 40-12-07 31415926\n";

/// A reader whose line has dropped: every read is an error.
struct DroppedLine;

impl Read for DroppedLine {
    fn read(&mut self, _buffer: &mut [u8]) -> io::Result<usize> {
        Err(io::Error::new(
            ErrorKind::ConnectionReset,
            "the line dropped",
        ))
    }
}

/// Uses `?` on an `io::Error` in a function that returns `ImportError`.
fn fails_to_read() -> Result<(), ImportError> {
    Err(io::Error::new(ErrorKind::BrokenPipe, "the pipe broke"))?;
    Ok(())
}

#[test]
fn an_io_error_converts_into_import_error_with_from_and_question_mark() {
    match ImportError::from(io::Error::new(ErrorKind::BrokenPipe, "the pipe broke")) {
        ImportError::Io(cause) => assert_eq!(cause.kind(), ErrorKind::BrokenPipe),
        other => panic!("an io::Error should convert into Io, not {other:?}"),
    }
    match fails_to_read() {
        Err(ImportError::Io(cause)) => assert_eq!(cause.kind(), ErrorKind::BrokenPipe),
        other => panic!("? on an io::Error should give Io, not {other:?}"),
    }
}

#[test]
fn a_failed_read_is_the_source_of_io() {
    let reader = BufReader::new(Cursor::new(HEADER).chain(DroppedLine));
    let err = import(reader).unwrap_err();
    let source = err
        .source()
        .expect("Io should have a source: the reader's error");
    let cause = source
        .downcast_ref::<io::Error>()
        .expect("Io's source should be the io::Error itself");
    assert_eq!(cause.kind(), ErrorKind::ConnectionReset);
}

#[test]
fn a_bad_amount_has_the_parse_error_as_its_source() {
    let err = import(Cursor::new(format!("{HEADER}2026-12-05,Bakery,3.20\n"))).unwrap_err();
    assert_eq!(
        err.to_string(),
        "line 3: \"3.20\" is not an amount in pence"
    );
    let source = err
        .source()
        .expect("BadAmount should have a source: the ParseIntError");
    let cause = source
        .downcast_ref::<ParseIntError>()
        .expect("BadAmount's source should be the ParseIntError");
    assert_eq!(cause.kind(), &IntErrorKind::InvalidDigit);
    assert!(
        source.source().is_none(),
        "the chain should end at the ParseIntError"
    );
}

#[test]
fn the_source_says_why_an_amount_was_bad() {
    let err = import(Cursor::new(format!(
        "{HEADER}2026-12-05,Lottery,99999999999999999999\n"
    )))
    .unwrap_err();
    match &err {
        ImportError::BadAmount { line: 3, .. } => {}
        other => panic!("an amount too big for an i64 should be BadAmount, not {other:?}"),
    }
    let cause = err
        .source()
        .and_then(|source| source.downcast_ref::<ParseIntError>())
        .expect("BadAmount's source should be the ParseIntError");
    assert_eq!(cause.kind(), &IntErrorKind::PosOverflow);
}

#[test]
fn failures_with_no_cause_have_no_source() {
    let missing = import(Cursor::new("2026-12-01,Corner Shop,-1250\n")).unwrap_err();
    assert!(
        missing.source().is_none(),
        "MissingAccount has nothing behind it"
    );
    let wrong = import(Cursor::new(format!("{HEADER}2026-12-05,Bakery\n"))).unwrap_err();
    assert!(
        wrong.source().is_none(),
        "WrongFields has nothing behind it"
    );
}
