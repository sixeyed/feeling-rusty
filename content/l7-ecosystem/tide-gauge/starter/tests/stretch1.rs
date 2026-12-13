mod common;

use common::Scratch;
use l7_tide_gauge::{save_report, write_report, Reading, Units};
use std::fs;
use std::io::{BufWriter, ErrorKind};
use std::path::Path;

fn day() -> Vec<Reading> {
    [
        ("03:00", 4.79),
        ("06:00", 3.10),
        ("09:00", 0.71),
        ("12:00", 2.38),
        ("15:00", 4.66),
        ("18:00", 3.45),
    ]
    .into_iter()
    .map(|(time, metres)| Reading {
        time: time.to_string(),
        metres,
    })
    .collect()
}

fn report(readings: &[Reading], units: Units) -> String {
    let mut out = Vec::new();
    write_report(readings, units, &mut out).unwrap();
    String::from_utf8(out).unwrap()
}

#[test]
fn the_report_gives_the_count_high_and_low_water_and_the_range() {
    assert_eq!(
        report(&day(), Units::Metres),
        "Readings: 6\n\
         High water: 4.79 m at 03:00\n\
         Low water: 0.71 m at 09:00\n\
         Range: 4.08 m\n"
    );
}

#[test]
fn the_report_can_give_heights_in_feet() {
    assert_eq!(
        report(&day(), Units::Feet),
        "Readings: 6\n\
         High water: 15.72 ft at 03:00\n\
         Low water: 2.33 ft at 09:00\n\
         Range: 13.39 ft\n"
    );
}

#[test]
fn a_report_on_no_readings_says_so_and_nothing_else() {
    assert_eq!(report(&[], Units::Metres), "Readings: 0\n");
}

#[test]
fn the_report_has_been_flushed_through_a_buffered_writer() {
    let mut out = BufWriter::new(Vec::new());
    write_report(&day(), Units::Metres, &mut out).unwrap();
    let passed_on = String::from_utf8(out.get_ref().clone()).unwrap();
    assert!(
        passed_on.starts_with("Readings: 6\n") && passed_on.ends_with("Range: 4.08 m\n"),
        "the BufWriter should have passed on the whole report by the time write_report returns, \
         but it has passed on {passed_on:?}"
    );
}

#[test]
fn save_report_writes_the_report_to_a_new_file() {
    let scratch = Scratch::new("save-report");
    let path = scratch.folder().join("monday.report");
    save_report(&day(), Units::Feet, &path).unwrap();
    let saved = fs::read_to_string(&path).unwrap();
    assert_eq!(saved, report(&day(), Units::Feet));
}

#[test]
fn save_report_replaces_a_file_that_is_already_there() {
    let scratch = Scratch::new("save-report-replaces");
    let path = scratch.write(
        "monday.report",
        "An old report, much longer than the new one will be.\n\n\n\n\n\n\n\n\n\n\n\n",
    );
    save_report(&day(), Units::Metres, Path::new(&path)).unwrap();
    assert_eq!(
        fs::read_to_string(&path).unwrap(),
        report(&day(), Units::Metres)
    );
}

#[test]
fn save_report_into_a_folder_that_does_not_exist_is_not_found() {
    let scratch = Scratch::new("save-report-missing");
    let path = scratch
        .folder()
        .join("no such folder")
        .join("monday.report");
    let error = save_report(&day(), Units::Metres, &path).unwrap_err();
    assert_eq!(error.kind(), ErrorKind::NotFound);
}
