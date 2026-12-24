//! Four proposed changes, each major or minor. The answers are in the four
//! files the brief names; these tests check that, once you've tried each
//! proposal against the callers, hourline-core's API is back as it was.

mod common;

use hourline_core::{Duration, Entry, Logged, Select, Timesheet};

/// A rule written outside hourline-core, as a caller would write one.
struct LongerThanAnHour;

impl Select for LongerThanAnHour {
    fn selects(&self, entry: &Entry) -> bool {
        entry.duration() > Duration::from_hours(1)
    }
}

const SHEET: &str = "\
2026-11-02 Mon
09:00-10:30  acme/website  Header layout
45m          internal      Planning
";

#[test]
fn select_can_still_be_implemented_with_one_method() {
    let sheet = Timesheet::parse(SHEET).expect("the test's timesheet");
    assert_eq!(sheet.select(&LongerThanAnHour).len(), 1);
}

#[test]
fn an_entry_is_still_logged_as_a_span_or_an_amount() {
    let sheet = Timesheet::parse(SHEET).expect("the test's timesheet");
    let kinds: Vec<&str> = sheet
        .entries()
        .iter()
        .map(|entry| match entry.logged {
            Logged::Span { .. } => "span",
            Logged::Amount(_) => "amount",
        })
        .collect();
    assert_eq!(kinds, ["span", "amount"]);
}

#[test]
fn from_entries_still_takes_the_entries_it_did() {
    let sheet = Timesheet::parse(SHEET).expect("the test's timesheet");
    let entries: Vec<Entry> = sheet.entries().to_vec();
    assert_eq!(Timesheet::from_entries(entries), sheet);
}

#[test]
fn the_callers_are_as_their_authors_wrote_them() {
    common::callers_are_untouched();
}

#[test]
fn the_callers_build_and_give_the_answers_they_did() {
    common::callers_still_work();
}
