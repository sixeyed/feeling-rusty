mod common;

use common::Scratch;
use l7_bank_import::program::{exit_code, run};
use l7_bank_import::ImportError;
use std::io::{self, ErrorKind, Write};

const DECEMBER: &str = "\
# Fernhollow Bank, current account, December 2026
ACCOUNT 40-12-07 31415926
2026-12-01,Corner Shop,-1250
2026-12-03,Salary,215000
";

const SAVINGS: &str = "\
# Fernhollow Bank, savings account, December 2026
ACCOUNT 40-12-07 27182818
2026-12-01,Interest,412
";

const BROKEN: &str = "\
ACCOUNT 40-12-07 31415926
2027-01-09,Window cleaner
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
fn no_statement_files_is_a_usage_error_with_exit_code_1() {
    let (result, stdout) = run_on(&[]);
    let err = result.unwrap_err();
    assert_eq!(err.to_string(), "usage: bank-import <statement file>...");
    assert_eq!(exit_code(&err), 1);
    assert_eq!(stdout, "");
}

#[test]
fn statements_for_two_accounts_are_refused_with_exit_code_1() {
    let scratch = Scratch::new("two-accounts");
    let december = scratch.write("december.txt", DECEMBER);
    let savings = scratch.write("savings.txt", SAVINGS);
    let (result, stdout) = run_on(&[&december, &savings]);
    let err = result.unwrap_err();
    assert_eq!(
        err.to_string(),
        format!("{savings} is for account 40-12-07 27182818, not 40-12-07 31415926")
    );
    assert_eq!(exit_code(&err), 1);
    assert_eq!(stdout, "");
}

#[test]
fn statements_for_one_account_are_still_summarised() {
    let scratch = Scratch::new("one-account");
    let december = scratch.write("december.txt", DECEMBER);
    let again = scratch.write("again.txt", DECEMBER);
    let (result, stdout) = run_on(&[&december, &again]);
    result.unwrap();
    assert_eq!(stdout.lines().count(), 2);
}

#[test]
fn a_statement_not_in_the_banks_format_is_exit_code_2() {
    let scratch = Scratch::new("format");
    let broken = scratch.write("broken.txt", BROKEN);
    let (result, _) = run_on(&[&broken]);
    assert_eq!(exit_code(&result.unwrap_err()), 2);
}

#[test]
fn a_file_that_will_not_open_is_exit_code_3() {
    let scratch = Scratch::new("missing");
    let missing = scratch.folder().join("february.txt");
    let (result, _) = run_on(&[missing.to_str().unwrap()]);
    assert_eq!(exit_code(&result.unwrap_err()), 3);
}

#[test]
fn a_read_that_fails_inside_import_is_exit_code_3() {
    let dropped = io::Error::new(ErrorKind::ConnectionReset, "the line dropped");
    let err = anyhow::Error::from(ImportError::Io(dropped)).context("importing cable.txt");
    assert_eq!(exit_code(&err), 3);
}

#[test]
fn a_summary_that_cannot_be_written_is_exit_code_3() {
    let scratch = Scratch::new("full-disk");
    let december = scratch.write("december.txt", DECEMBER);
    let args = ["bank-import".to_string(), december];
    let err = run(args.into_iter(), &mut FullDisk).unwrap_err();
    assert_eq!(exit_code(&err), 3);
}
