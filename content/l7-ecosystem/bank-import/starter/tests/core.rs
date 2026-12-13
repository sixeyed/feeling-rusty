use l7_bank_import::{import, ImportError, Statement, Transaction};
use std::io::{self, BufReader, Cursor, ErrorKind, Read};

const DECEMBER: &str = "\
# Fernhollow Bank, current account, December 2026
ACCOUNT 40-12-07 31415926

2026-12-01,Corner Shop,-1250
2026-12-03,Salary,215000
2026-12-04,Allotment Society,-1500
";

/// Imports a statement from text, and says what the result's type must be.
fn import_text(text: &str) -> Result<Statement, ImportError> {
    import(Cursor::new(text))
}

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

fn transaction(date: &str, payee: &str, pence: i64) -> Transaction {
    Transaction {
        date: date.to_string(),
        payee: payee.to_string(),
        pence,
    }
}

#[test]
fn imports_the_account_and_every_transaction_in_order() {
    let statement = import_text(DECEMBER).unwrap();
    assert_eq!(
        statement,
        Statement {
            account: "40-12-07 31415926".to_string(),
            transactions: vec![
                transaction("2026-12-01", "Corner Shop", -1250),
                transaction("2026-12-03", "Salary", 215000),
                transaction("2026-12-04", "Allotment Society", -1500),
            ],
        }
    );
}

#[test]
fn a_statement_with_no_account_line_is_missing_account() {
    for text in [
        "",
        "# nothing but a comment\n",
        "2026-12-01,Corner Shop,-1250\n",
    ] {
        match import_text(text) {
            Err(ImportError::MissingAccount) => {}
            other => panic!("{text:?} should be MissingAccount, but it's {other:?}"),
        }
    }
}

#[test]
fn a_line_without_three_fields_is_wrong_fields_with_its_number_and_count() {
    let short = format!("{DECEMBER}2026-12-05,Bakery\n");
    match import_text(&short) {
        Err(ImportError::WrongFields { line, found }) => {
            assert_eq!(
                (line, found),
                (7, 2),
                "the line number, and the fields found"
            );
        }
        other => panic!("a line of two fields should be WrongFields, but it's {other:?}"),
    }
    let long = "ACCOUNT 40-12-07 31415926\n2026-12-05,Bakery,-320,cake\n";
    match import_text(long) {
        Err(ImportError::WrongFields { line, found }) => {
            assert_eq!(
                (line, found),
                (2, 4),
                "the line number, and the fields found"
            );
        }
        other => panic!("a line of four fields should be WrongFields, but it's {other:?}"),
    }
}

#[test]
fn an_amount_that_is_not_whole_pence_is_bad_amount_with_its_line_and_text() {
    let text = format!("{DECEMBER}2026-12-05,Bakery, 3.20 \n");
    match import_text(&text) {
        Err(ImportError::BadAmount { line, text, .. }) => {
            assert_eq!(line, 7, "the line number");
            assert_eq!(
                text, "3.20",
                "the amount as written, without the spaces round it"
            );
        }
        other => panic!("an amount of 3.20 should be BadAmount, but it's {other:?}"),
    }
}

#[test]
fn a_reader_that_fails_is_io_holding_the_readers_error() {
    let reader = BufReader::new(Cursor::new("ACCOUNT 40-12-07 31415926\n").chain(DroppedLine));
    match import(reader) {
        Err(ImportError::Io(cause)) => assert_eq!(cause.kind(), ErrorKind::ConnectionReset),
        other => panic!("a failed read should be Io, but it's {other:?}"),
    }
}

#[test]
fn each_failure_has_its_own_message_without_its_cause() {
    let cases = [
        (
            format!("{DECEMBER}2026-12-05,Bakery\n"),
            "line 7: expected 3 fields, found 2",
        ),
        (
            format!("{DECEMBER}2026-12-05,Bakery,3.20\n"),
            "line 7: \"3.20\" is not an amount in pence",
        ),
        (String::new(), "the statement has no ACCOUNT line"),
    ];
    for (text, message) in cases {
        let err = import_text(&text).unwrap_err();
        assert_eq!(err.to_string(), message);
    }
    let err = import(BufReader::new(DroppedLine)).unwrap_err();
    assert_eq!(err.to_string(), "could not read the statement");
}
