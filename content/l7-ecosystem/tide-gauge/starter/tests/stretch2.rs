mod common;

use common::Scratch;
use l7_tide_gauge::run;
use std::io::{Cursor, ErrorKind};

const MONDAY: &str = "# Monday\n03:00 4.79\n09:00 0.71\n15:00 4.66\n";
const MONDAY_REPORT: &str =
    "Readings: 3\nHigh water: 4.79 m at 03:00\nLow water: 0.71 m at 09:00\nRange: 4.08 m\n";

const TUESDAY: &str = "04:00 4.70\n10:00 0.80\n";
const TUESDAY_REPORT: &str =
    "Readings: 2\nHigh water: 4.70 m at 04:00\nLow water: 0.80 m at 10:00\nRange: 3.90 m\n";

/// The arguments as `std::env::args` gives them: the program's name first.
fn args(after_the_name: &[&str]) -> impl Iterator<Item = String> {
    let mut all = vec!["tide-gauge".to_string()];
    all.extend(after_the_name.iter().map(|arg| arg.to_string()));
    all.into_iter()
}

#[test]
fn reads_the_file_the_argument_names_and_writes_the_report_to_stdout() {
    let scratch = Scratch::new("run-file");
    let path = scratch.write("monday.txt", MONDAY);
    let mut stdout = Vec::new();
    run(args(&[&path]), Cursor::new(TUESDAY), &mut stdout).unwrap();
    assert_eq!(String::from_utf8(stdout).unwrap(), MONDAY_REPORT);
}

#[test]
fn reads_stdin_when_the_argument_is_a_dash() {
    let mut stdout = Vec::new();
    run(args(&["-"]), Cursor::new(TUESDAY), &mut stdout).unwrap();
    assert_eq!(String::from_utf8(stdout).unwrap(), TUESDAY_REPORT);
}

#[test]
fn no_argument_is_a_usage_error_and_writes_nothing() {
    let mut stdout = Vec::new();
    let error = run(args(&[]), Cursor::new(TUESDAY), &mut stdout).unwrap_err();
    assert_eq!(error.kind(), ErrorKind::InvalidInput);
    assert!(
        error.to_string().starts_with("usage: "),
        "the error should start with \"usage: \", but it's {:?}",
        error.to_string()
    );
    assert!(stdout.is_empty(), "nothing should be written to stdout");
}

#[test]
fn a_missing_file_is_not_found_and_the_error_names_it() {
    let scratch = Scratch::new("run-missing");
    let path = scratch.folder().join("sunday.txt");
    let path = path.to_str().unwrap();
    let mut stdout = Vec::new();
    let error = run(args(&[path]), Cursor::new(TUESDAY), &mut stdout).unwrap_err();
    assert_eq!(error.kind(), ErrorKind::NotFound);
    assert!(
        error.to_string().contains(path),
        "the error should name {path:?}, but it's {:?}",
        error.to_string()
    );
    assert!(stdout.is_empty(), "nothing should be written to stdout");
}

#[test]
fn a_bad_line_on_stdin_is_the_error_and_writes_nothing() {
    let mut stdout = Vec::new();
    let error = run(
        args(&["-"]),
        Cursor::new("04:00 4.70\n10:00 low\n"),
        &mut stdout,
    )
    .unwrap_err();
    assert_eq!(error.kind(), ErrorKind::InvalidData);
    assert!(error.to_string().contains("line 2"), "got {error}");
    assert!(stdout.is_empty(), "nothing should be written to stdout");
}
