//! Acceptance tests for the callers: the command's own weeks still run from
//! Monday to Sunday now that `hourline-core` gets them right.

use hourline_cli::{run, Io};

/// One entry on each of the days around the weeks the tests ask about, each
/// with a different number of hours, so that a total says which days it
/// counted.
const SHEET: &str = "\
2026-10-25 Sun
1h      internal  Planning
2026-10-26 Mon
2h      acme/app  Checkout
2026-11-01 Sun
4h      acme/app  Release
2026-11-02 Mon
8h      acme/app  Checkout
2026-11-04 Wed
16h     acme/app  Checkout
2026-11-08 Sun
32h     acme/app  Release
2026-11-09 Mon
64h     acme/app  Checkout
";

/// What `hourline <args>` prints for the sheet above, as if today were
/// `today`.
fn hourline(args: &[&str], today: &str) -> String {
    let mut stdin = SHEET.as_bytes();
    let mut stdout = Vec::new();
    let mut io = Io {
        stdin: &mut stdin,
        stdout: &mut stdout,
        today: today.parse().expect("a date"),
    };
    run(args, &mut io).expect("the command runs");
    String::from_utf8(stdout).expect("UTF-8 output")
}

#[test]
fn this_week_runs_from_monday_to_sunday() {
    assert_eq!(
        hourline(&["total", "--this-week", "-"], "2026-11-04"),
        "56h 00m from Mon 2 Nov 2026 to Sun 8 Nov 2026\n",
        "on Wed 4 Nov 2026, this week is Mon 2 Nov to Sun 8 Nov"
    );
}

#[test]
fn this_week_on_a_monday_starts_that_day() {
    assert_eq!(
        hourline(&["total", "--this-week", "-"], "2026-11-02"),
        "56h 00m from Mon 2 Nov 2026 to Sun 8 Nov 2026\n"
    );
}

#[test]
fn this_week_on_a_sunday_is_the_week_that_sunday_ends() {
    assert_eq!(
        hourline(&["total", "--this-week", "-"], "2026-11-08"),
        "56h 00m from Mon 2 Nov 2026 to Sun 8 Nov 2026\n"
    );
}

#[test]
fn last_week_is_the_monday_to_sunday_before() {
    assert_eq!(
        hourline(&["total", "--last-week", "-"], "2026-11-04"),
        "6h 00m from Mon 26 Oct 2026 to Sun 1 Nov 2026\n"
    );
    assert_eq!(
        hourline(&["total", "--last-week", "-"], "2026-11-08"),
        "6h 00m from Mon 26 Oct 2026 to Sun 1 Nov 2026\n"
    );
}

#[test]
fn a_weekly_report_of_this_week_is_one_week() {
    assert_eq!(
        hourline(
            &["report", "--this-week", "--by", "week", "-"],
            "2026-11-05"
        ),
        "Mon 2 Nov 2026 to Sun 8 Nov 2026\n\
         \n\
         Week of Mon 2 Nov 2026  56h 00m\n\
         \n\
         Total                   56h 00m\n"
    );
}

#[test]
fn months_are_still_calendar_months() {
    assert_eq!(
        hourline(&["total", "--this-month", "-"], "2026-11-04"),
        "124h 00m from Sun 1 Nov 2026 to Mon 30 Nov 2026\n"
    );
}
