mod common;

use common::Scratch;
use l7_bank_import::program::run;
use l7_bank_import::ImportError;
use std::io::{self, ErrorKind, Write};
use std::num::ParseIntError;

const DECEMBER: &str = "\
# Fernhollow Bank, current account, December 2026
ACCOUNT 40-12-07 31415926
2026-12-01,Corner Shop,-1250
2026-12-03,Salary,215000
2026-12-04,Allotment Society,-1500
";

const JANUARY: &str = "\
ACCOUNT 40-12-07 31415926
2027-01-02,Corner Shop,-875
2027-01-05,Salary,215000
";

const BROKEN: &str = "\
ACCOUNT 40-12-07 31415926
2027-01-02,Corner Shop,-875
2027-01-09,Window cleaner,12.50
";

/// Runs the program with `files` as its arguments, after its name, and
/// returns what it returned and what it wrote.
fn run_on(files: &[&str]) -> (anyhow::Result<()>, String) {
    let mut args = vec!["bank-import".to_string()];
    args.extend(files.iter().map(|file| file.to_string()));
    let mut stdout = Vec::new();
    let result = run(args.into_iter(), &mut stdout);
    (result, String::from_utf8(stdout).unwrap())
}

/// A writer whose disk is full: every write is an error.
struct FullDisk;

impl Write for FullDisk {
    fn write(&mut self, _bytes: &[u8]) -> io::Result<usize> {
        Err(io::Error::new(ErrorKind::StorageFull, "the disk is full"))
    }

    fn flush(&mut self) -> io::Result<()> {
        Ok(())
    }
}

#[test]
fn writes_a_line_about_each_statement() {
    let scratch = Scratch::new("summary");
    let december = scratch.write("december.txt", DECEMBER);
    let january = scratch.write("january.txt", JANUARY);
    let (result, stdout) = run_on(&[&december, &january]);
    result.unwrap();
    assert_eq!(
        stdout,
        format!(
            "{december}: account 40-12-07 31415926, 3 transactions, in £2150.00, out £27.50\n\
             {january}: account 40-12-07 31415926, 2 transactions, in £2150.00, out £8.75\n"
        )
    );
}

#[test]
fn a_file_that_will_not_open_says_which_and_keeps_the_io_error() {
    let scratch = Scratch::new("missing");
    let missing = scratch.folder().join("february.txt");
    let missing = missing.to_str().unwrap();
    let (result, _) = run_on(&[missing]);
    let err = result.unwrap_err();

    let chain: Vec<_> = err.chain().collect();
    assert_eq!(chain[0].to_string(), format!("opening {missing}"));
    let cause = chain
        .get(1)
        .and_then(|next| next.downcast_ref::<io::Error>())
        .expect("next in the chain should be the io::Error from opening the file");
    assert_eq!(cause.kind(), ErrorKind::NotFound);
}

#[test]
fn a_statement_that_will_not_import_says_which_and_keeps_the_whole_chain() {
    let scratch = Scratch::new("broken");
    let broken = scratch.write("broken.txt", BROKEN);
    let (result, _) = run_on(&[&broken]);
    let err = result.unwrap_err();

    let chain: Vec<_> = err.chain().collect();
    assert_eq!(chain.len(), 3, "the context, the ImportError and its cause");
    assert_eq!(chain[0].to_string(), format!("importing {broken}"));
    match chain[1].downcast_ref::<ImportError>() {
        Some(ImportError::BadAmount { line: 3, .. }) => {}
        other => panic!("next in the chain should be BadAmount on line 3, not {other:?}"),
    }
    assert!(
        chain[2].is::<ParseIntError>(),
        "last in the chain should be the ParseIntError"
    );
}

#[test]
fn a_summary_that_cannot_be_written_says_so_and_keeps_the_io_error() {
    let scratch = Scratch::new("full-disk");
    let december = scratch.write("december.txt", DECEMBER);
    let args = ["bank-import".to_string(), december];
    let err = run(args.into_iter(), &mut FullDisk).unwrap_err();

    let chain: Vec<_> = err.chain().collect();
    assert_eq!(chain[0].to_string(), "writing the summary");
    let cause = chain
        .get(1)
        .and_then(|next| next.downcast_ref::<io::Error>())
        .expect("next in the chain should be the io::Error from writing");
    assert_eq!(cause.kind(), ErrorKind::StorageFull);
}

#[test]
fn the_first_file_that_fails_stops_the_run_and_nothing_is_written() {
    let scratch = Scratch::new("stops");
    let december = scratch.write("december.txt", DECEMBER);
    let broken = scratch.write("broken.txt", BROKEN);
    let missing = scratch.folder().join("february.txt");
    let missing = missing.to_str().unwrap();
    let (result, stdout) = run_on(&[&december, &broken, missing]);
    let err = result.unwrap_err();
    assert_eq!(err.to_string(), format!("importing {broken}"));
    assert_eq!(stdout, "", "nothing should be written when a file fails");
}
