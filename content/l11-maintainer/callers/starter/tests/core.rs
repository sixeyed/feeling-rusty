//! Issue #160: leave out the entries with a tag, and break nobody.

mod common;

use hourline_core::{Filter, Timesheet};

const SHEET: &str = "\
2026-11-02 Mon
09:00-10:30  acme/website  Header layout  #design
10:30-11:00  acme/website  Call about the header  #unbilled
1h           internal      Planning
2026-11-03 Tue
2h           acme/app      Checkout  #unbilled #review
45m          acme/app      Checkout fixes  #review
";

fn sheet() -> Timesheet {
    Timesheet::parse(SHEET).expect("the test's timesheet")
}

/// The line each entry is on, in the order the timesheet holds them.
fn lines(sheet: &Timesheet) -> Vec<usize> {
    sheet.entries().iter().map(|entry| entry.line).collect()
}

#[test]
fn without_tag_leaves_out_the_entries_with_that_tag() {
    assert_eq!(lines(&sheet().without_tag("unbilled")), [2, 4, 7]);
    assert_eq!(lines(&sheet().without_tag("review")), [2, 3, 4]);
}

#[test]
fn without_tag_takes_the_tag_with_or_without_its_hash() {
    assert_eq!(lines(&sheet().without_tag("#unbilled")), [2, 4, 7]);
    assert_eq!(lines(&sheet().without_tag("#design")), [3, 4, 6, 7]);
}

#[test]
fn without_a_tag_nobody_used_everything_is_kept() {
    let sheet = sheet();
    assert_eq!(sheet.without_tag("holiday"), sheet);
    assert_eq!(
        Timesheet::default().without_tag("unbilled"),
        Timesheet::default()
    );
}

#[test]
fn without_tag_goes_after_a_filter() {
    let acme = sheet().filter(&Filter::new().project("acme"));
    assert_eq!(lines(&acme.without_tag("unbilled")), [2, 7]);
    let reviews = sheet().filter(&Filter::new().tag("review"));
    assert_eq!(lines(&reviews.without_tag("unbilled")), [7]);
}

#[test]
fn the_callers_are_as_their_authors_wrote_them() {
    common::callers_are_untouched();
}

#[test]
fn the_callers_build_and_give_the_answers_they_did() {
    common::callers_still_work();
}
