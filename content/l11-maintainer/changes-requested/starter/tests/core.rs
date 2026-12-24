//! Comments 1, 6 and 8: the three plain defects.

use std::fs;
use std::path::Path;

use hourline_cli::{run, CliError, Io};
use hourline_core::{Date, Timesheet};

fn hourline(args: &[&str], stdin: &str) -> (Result<(), CliError>, String) {
    let mut stdin = stdin.as_bytes();
    let mut stdout = Vec::new();
    let mut io = Io {
        stdin: &mut stdin,
        stdout: &mut stdout,
        today: Date::new(2026, 11, 12).expect("a date"),
    };
    let result = run(args, &mut io);
    (result, String::from_utf8(stdout).expect("UTF-8 output"))
}

fn project_file(name: &str) -> String {
    let path = Path::new(env!("CARGO_MANIFEST_DIR")).join(name);
    fs::read_to_string(&path)
        .unwrap_or_else(|error| panic!("could not read {}: {error}", path.display()))
}

/// How many gaps `Timesheet::gaps` finds in `text`.
fn count_gaps(text: &str) -> usize {
    let sheet = Timesheet::parse(text).expect("a valid timesheet");
    let mut count = 0;
    for _ in sheet.gaps() {
        count += 1;
    }
    count
}

#[test]
fn a_bad_at_least_is_a_mistake_on_the_command_line() {
    let (result, _) = hourline(&["gaps", "--at-least", "soon", "-"], "");
    let error = result.expect_err("`soon` is not a duration");
    assert!(
        matches!(error, CliError::Usage(_)),
        "a bad value for an option is a mistake on the command line, not in a timesheet, \
         but got {error:?}"
    );
    assert_eq!(error.exit_code(), 2);
    assert_eq!(
        error.to_string(),
        "`soon` is neither a time range such as 09:00-10:30 nor a duration such as 1h30m"
    );
}

#[test]
fn a_timesheet_with_no_clock_times_has_no_gaps() {
    assert_eq!(count_gaps(""), 0, "an empty timesheet");
    assert_eq!(
        count_gaps("2026-11-02\n1h30m internal Expenses\n2h acme/app Checkout\n"),
        0,
        "a timesheet of amounts"
    );
    let (result, output) = hourline(&["gaps", "-"], "2026-11-02\n45m internal Expenses\n");
    result.expect("gaps runs on a timesheet of amounts");
    assert_eq!(output, "0 gaps, 0m in all\n");
}

#[test]
fn the_night_between_two_days_is_not_a_gap() {
    let (result, output) = hourline(
        &["gaps", "-"],
        "2026-11-02 Mon\n\
         09:00-12:00  acme/app     Checkout flow\n\
         2026-11-03 Tue\n\
         13:00-14:00  bramble/api  Webhooks\n",
    );
    result.expect("gaps runs");
    assert_eq!(output, "0 gaps, 0m in all\n");
}

#[test]
fn gaps_are_found_day_by_day() {
    let (result, output) = hourline(
        &["gaps", "-"],
        "2026-11-02 Mon\n\
         09:00-10:00  internal     Planning\n\
         14:00-17:30  acme/app     Checkout flow\n\
         2026-11-03 Tue\n\
         08:30-09:00  internal     Email\n\
         09:30-12:00  bramble/api  Webhooks\n\
         13:00-14:00  bramble/api  Webhooks\n",
    );
    result.expect("gaps runs");
    assert_eq!(
        output,
        "Mon 2 Nov 2026   10:00-14:00  4h 00m  between lines 2 and 3\n\
         Tue 3 Nov 2026   09:00-09:30     30m  between lines 5 and 6\n\
         Tue 3 Nov 2026   12:00-13:00  1h 00m  between lines 6 and 7\n\
         3 gaps, 5h 30m in all\n"
    );
}

#[test]
fn the_readme_example_is_what_it_prints() {
    let (result, output) = hourline(
        &["gaps", "--at-least", "30m", "-"],
        &project_file("samples/november.hours"),
    );
    result.expect("gaps runs on the sample");
    assert_eq!(
        output,
        "Mon 2 Nov 2026   12:15-13:00     45m  between lines 6 and 7\n\
         Tue 3 Nov 2026   12:30-13:30  1h 00m  between lines 11 and 12\n\
         Wed 4 Nov 2026   12:00-13:00  1h 00m  between lines 16 and 17\n\
         Mon 9 Nov 2026   12:00-13:00  1h 00m  between lines 29 and 30\n\
         Tue 10 Nov 2026  12:45-13:45  1h 00m  between lines 34 and 35\n\
         5 gaps, 4h 45m in all\n"
    );
}

/// The dates written in `source` outside `//` comments, each once.
fn dates_in(source: &str) -> Vec<String> {
    let mut dates: Vec<String> = Vec::new();
    for line in source.lines() {
        let code = line.split("//").next().unwrap_or_default();
        for candidate in code.as_bytes().windows(10) {
            let shaped = candidate
                .iter()
                .enumerate()
                .all(|(index, byte)| match index {
                    4 | 7 => *byte == b'-',
                    _ => byte.is_ascii_digit(),
                });
            let date = String::from_utf8_lossy(candidate).into_owned();
            if shaped && !dates.contains(&date) {
                dates.push(date);
            }
        }
    }
    dates
}

#[test]
fn tests_gaps_rs_has_a_test_with_more_than_one_day() {
    let source = project_file("tests/gaps.rs");
    // Each `#[test]` up to the next one; the helper above the first is left out.
    let most = source
        .split("#[test]")
        .skip(1)
        .map(|test| dates_in(test).len())
        .max()
        .unwrap_or(0);
    assert!(
        most >= 2,
        "comment 8 asks for a test in tests/gaps.rs whose timesheet has more than one day, \
         but no test in it has two different dates"
    );
}
