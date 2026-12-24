//! Regression tests: weeks run from Monday to Sunday.

use hourline_core::{Date, Timesheet};
use hourline_report::{Grouping, Report, ReportOptions};

fn date(text: &str) -> Date {
    text.parse().expect("a date")
}

#[test]
fn a_sunday_belongs_to_the_week_that_started_the_monday_before() {
    // Sun 8 Nov 2026 ends the week of Mon 2 Nov.
    assert_eq!(date("2026-11-08").week_start(), date("2026-11-02"));
    assert_eq!(date("2026-11-02").week_start(), date("2026-11-02"));
}

#[test]
fn a_weekly_report_puts_sunday_with_the_days_before_it() {
    let sheet = Timesheet::parse("2026-11-06 Fri\n1h internal\n2026-11-08 Sun\n2h internal\n")
        .expect("the timesheet reads");
    let options = ReportOptions {
        grouping: Grouping::Week,
        ..ReportOptions::default()
    };
    let report = Report::build(&sheet, &options);
    assert_eq!(report.groups.len(), 1, "Friday and Sunday are one week");
    assert_eq!(report.groups[0].key.to_string(), "Week of Mon 2 Nov 2026");
}
