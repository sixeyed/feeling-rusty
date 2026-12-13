mod common;

use common::Scratch;
use l7_tide_gauge::{report_path, run_with, units, Units};
use std::fs;
use std::io::{Cursor, ErrorKind};
use std::path::{Path, PathBuf};

const TUESDAY: &str = "04:00 4.70\n10:00 0.80\n";
const TUESDAY_IN_FEET: &str =
    "Readings: 2\nHigh water: 15.42 ft at 04:00\nLow water: 2.62 ft at 10:00\nRange: 12.80 ft\n";

/// An environment with nothing set.
fn nothing_set(_name: &str) -> Option<String> {
    None
}

/// An environment where `GAUGE_UNITS` is `value` and nothing else is set.
fn gauge_units(value: &'static str) -> impl Fn(&str) -> Option<String> {
    move |name| {
        if name == "GAUGE_UNITS" {
            Some(value.to_string())
        } else {
            None
        }
    }
}

/// The arguments as `std::env::args` gives them: the program's name first.
fn args(after_the_name: &[&str]) -> impl Iterator<Item = String> {
    let mut all = vec!["tide-gauge".to_string()];
    all.extend(after_the_name.iter().map(|arg| arg.to_string()));
    all.into_iter()
}

#[test]
fn units_come_from_gauge_units_and_are_metres_when_it_is_not_set() {
    assert_eq!(units(nothing_set).unwrap(), Units::Metres);
    assert_eq!(units(gauge_units("feet")).unwrap(), Units::Feet);
    assert_eq!(units(gauge_units("metres")).unwrap(), Units::Metres);
}

#[test]
fn any_other_units_are_invalid_input_and_the_error_names_them() {
    let error = units(gauge_units("fathoms")).unwrap_err();
    assert_eq!(error.kind(), ErrorKind::InvalidInput);
    assert!(error.to_string().contains("fathoms"), "got {error}");
}

#[test]
fn run_with_writes_the_report_in_the_units_from_the_environment() {
    let mut stdout = Vec::new();
    run_with(
        args(&["-"]),
        Cursor::new(TUESDAY),
        &mut stdout,
        gauge_units("feet"),
    )
    .unwrap();
    assert_eq!(String::from_utf8(stdout).unwrap(), TUESDAY_IN_FEET);
}

#[test]
fn the_report_path_is_the_input_file_stem_dot_report_in_the_folder() {
    let folder = Path::new("reports");
    assert_eq!(
        report_path("data/tuesday.txt", folder),
        PathBuf::from("reports/tuesday.report")
    );
    assert_eq!(
        report_path("pier.north.txt", folder),
        PathBuf::from("reports/pier.north.report")
    );
    assert_eq!(
        report_path("tuesday", folder),
        PathBuf::from("reports/tuesday.report")
    );
    assert_eq!(
        report_path("-", folder),
        PathBuf::from("reports/stdin.report")
    );
    assert_eq!(
        report_path("..", folder),
        PathBuf::from("reports/readings.report")
    );
}

#[test]
fn a_second_argument_saves_the_report_in_that_folder_and_says_where() {
    let scratch = Scratch::new("run-with-folder");
    let input = scratch.write("tuesday.txt", TUESDAY);
    let reports = scratch.folder().join("reports");
    fs::create_dir(&reports).unwrap();
    let mut stdout = Vec::new();
    run_with(
        args(&[&input, reports.to_str().unwrap()]),
        Cursor::new(""),
        &mut stdout,
        gauge_units("feet"),
    )
    .unwrap();
    let saved = reports.join("tuesday.report");
    assert_eq!(fs::read_to_string(&saved).unwrap(), TUESDAY_IN_FEET);
    assert_eq!(
        String::from_utf8(stdout).unwrap(),
        format!("Saved {}\n", saved.display())
    );
}

#[test]
fn standard_input_saved_in_a_folder_is_stdin_dot_report() {
    let scratch = Scratch::new("run-with-stdin-folder");
    let mut stdout = Vec::new();
    run_with(
        args(&["-", scratch.folder().to_str().unwrap()]),
        Cursor::new(TUESDAY),
        &mut stdout,
        gauge_units("feet"),
    )
    .unwrap();
    let saved = scratch.folder().join("stdin.report");
    assert_eq!(fs::read_to_string(&saved).unwrap(), TUESDAY_IN_FEET);
    assert_eq!(
        String::from_utf8(stdout).unwrap(),
        format!("Saved {}\n", saved.display())
    );
}

#[test]
fn more_than_two_arguments_is_a_usage_error_and_writes_nothing() {
    let mut stdout = Vec::new();
    let error = run_with(
        args(&["-", "reports", "extra"]),
        Cursor::new(TUESDAY),
        &mut stdout,
        nothing_set,
    )
    .unwrap_err();
    assert_eq!(error.kind(), ErrorKind::InvalidInput);
    assert!(
        error.to_string().starts_with("usage: "),
        "the error should start with \"usage: \", but it's {:?}",
        error.to_string()
    );
    assert!(stdout.is_empty(), "nothing should be written to stdout");
}
