//! Acceptance tests for the fix: a week runs from Monday to Sunday, in the
//! core library and in every report built on it.

use hourline_cli::{run, Io};
use hourline_core::{Date, Timesheet, Weekday};
use hourline_report::{GroupKey, Grouping, Report, ReportOptions};

/// The timesheet from the issue.
const REPORTED: &str = "\
2026-10-30 Fri
09:00-12:30  acme/website   Checkout page
13:30-17:00  acme/website   Checkout page
2026-11-01 Sun
10:00-12:00  bramble/app    Release prep  #weekend
2026-11-02 Mon
09:00-11:00  acme/website   Review fixes
";

fn date(text: &str) -> Date {
    text.parse().expect("a date")
}

fn report(text: &str, grouping: Grouping) -> Report {
    let sheet = Timesheet::parse(text).expect("the timesheet reads");
    let options = ReportOptions {
        grouping,
        ..ReportOptions::default()
    };
    Report::build(&sheet, &options)
}

/// What `hourline <args>` prints for `stdin`.
fn hourline(args: &[&str], stdin: &str) -> String {
    let mut stdin = stdin.as_bytes();
    let mut stdout = Vec::new();
    let mut io = Io {
        stdin: &mut stdin,
        stdout: &mut stdout,
        today: date("2026-11-20"),
    };
    run(args, &mut io).expect("the command runs");
    String::from_utf8(stdout).expect("UTF-8 output")
}

#[test]
fn every_day_of_a_week_starts_on_its_monday() {
    let monday = date("2026-11-02");
    for offset in 0..7 {
        let day = monday.add_days(offset);
        assert_eq!(
            day.week_start(),
            monday,
            "the week of {} ({}) should start on Mon 2 Nov 2026",
            day.long(),
            day.weekday()
        );
    }
    assert_eq!(
        date("2026-11-01").week_start(),
        date("2026-10-26"),
        "Sun 1 Nov 2026 ends the week that starts on Mon 26 Oct 2026"
    );
}

#[test]
fn weeks_start_on_a_monday_across_months_years_and_leap_days() {
    for (day, monday) in [
        ("2027-01-01", "2026-12-28"),
        ("2027-01-03", "2026-12-28"),
        ("2027-01-04", "2027-01-04"),
        ("2028-02-29", "2028-02-28"),
        ("2028-03-05", "2028-02-28"),
        ("1970-01-01", "1969-12-29"),
    ] {
        assert_eq!(date(day).week_start(), date(monday), "the week of {day}");
    }
    let first = date("2026-01-01");
    for offset in 0..366 {
        let day = first.add_days(offset);
        assert_eq!(
            day.week_start().weekday(),
            Weekday::Monday,
            "the week of {day}"
        );
    }
}

#[test]
fn sunday_counts_in_the_week_it_ends() {
    let report = report(REPORTED, Grouping::Week);
    let keys: Vec<String> = report
        .groups
        .iter()
        .map(|group| group.key.to_string())
        .collect();
    assert_eq!(keys, ["Week of Mon 26 Oct 2026", "Week of Mon 2 Nov 2026"]);
    let first = report
        .group(&GroupKey::Week(date("2026-10-26")))
        .expect("a group for the week starting Mon 26 Oct 2026");
    assert_eq!(first.total.to_string(), "9h 00m");
    assert_eq!(first.entries, 3);
}

#[test]
fn the_reporters_weekly_report_reads_as_they_expected() {
    assert_eq!(
        hourline(&["report", "--by", "week", "-"], REPORTED),
        "Fri 30 Oct 2026 to Mon 2 Nov 2026\n\
         \n\
         Week of Mon 26 Oct 2026   9h 00m\n\
         Week of Mon 2 Nov 2026    2h 00m\n\
         \n\
         Total                    11h 00m\n"
    );
}

#[cfg(feature = "csv")]
#[test]
fn weeks_in_csv_are_their_mondays() {
    assert_eq!(
        hourline(
            &["report", "--by", "week", "--format", "csv", "-"],
            REPORTED
        ),
        "week,minutes,hours\n2026-10-26,540,9.00\n2026-11-02,120,2.00\n"
    );
}

#[test]
fn days_and_months_are_grouped_as_before() {
    let days: Vec<String> = report(REPORTED, Grouping::Day)
        .groups
        .iter()
        .map(|group| format!("{} {}", group.key, group.total))
        .collect();
    assert_eq!(
        days,
        [
            "Fri 30 Oct 2026 7h 00m",
            "Sun 1 Nov 2026 2h 00m",
            "Mon 2 Nov 2026 2h 00m"
        ]
    );
    let months: Vec<String> = report(REPORTED, Grouping::Month)
        .groups
        .iter()
        .map(|group| format!("{} {}", group.key, group.total))
        .collect();
    assert_eq!(months, ["October 2026 7h 00m", "November 2026 4h 00m"]);
}
