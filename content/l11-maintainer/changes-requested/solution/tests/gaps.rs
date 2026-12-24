//! End-to-end tests for `hourline gaps`: the time between entries that
//! nothing is logged against.

use hourline_cli::{run, CliError, Io};
use hourline_core::Date;

/// Runs the command with `args` on `stdin`. `gaps` doesn't look at today's
/// date, but every run needs one.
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

#[test]
fn lists_the_gaps_between_entries() {
    let (result, output) = hourline(
        &["gaps", "-"],
        "2026-11-02 Mon\n\
         09:00-10:30  acme/website  Header layout\n\
         10:45-12:15  acme/website  Header layout\n\
         13:00-14:00  internal      Planning\n",
    );
    result.expect("gaps runs");
    assert_eq!(
        output,
        "Mon 2 Nov 2026   10:30-10:45     15m  between lines 2 and 3\n\
         Mon 2 Nov 2026   12:15-13:00     45m  between lines 3 and 4\n\
         2 gaps, 1h 00m in all\n"
    );
}

#[test]
fn entries_that_touch_leave_no_gap() {
    let (result, output) = hourline(
        &["gaps", "-"],
        "2026-11-02\n09:00-10:00 internal\n10:00-11:00 acme/app\n11:00-12:00 internal\n",
    );
    result.expect("gaps runs");
    assert_eq!(output, "0 gaps, 0m in all\n");
}

#[test]
fn at_least_leaves_out_short_gaps() {
    let (result, output) = hourline(
        &["gaps", "--at-least", "30m", "-"],
        "2026-11-02\n09:00-10:00 a\n10:15-11:00 b\n12:00-13:00 c\n",
    );
    result.expect("gaps runs");
    assert_eq!(
        output,
        "Mon 2 Nov 2026   11:00-12:00  1h 00m  between lines 3 and 4\n\
         1 gap, 1h 00m in all\n"
    );
}

#[test]
fn amounts_have_no_place_in_the_day() {
    let (result, output) = hourline(
        &["gaps", "-"],
        "2026-11-02\n09:00-10:00 a\n1h30m internal Expenses\n11:00-12:00 b\n",
    );
    result.expect("gaps runs");
    assert_eq!(
        output,
        "Mon 2 Nov 2026   10:00-11:00  1h 00m  between lines 2 and 4\n\
         1 gap, 1h 00m in all\n"
    );
}

#[test]
fn the_night_between_two_days_is_not_a_gap() {
    let (result, output) = hourline(
        &["gaps", "-"],
        "2026-11-02 Mon\n\
         09:00-12:00  acme/app     Checkout flow\n\
         2026-11-03 Tue\n\
         13:00-14:00  bramble/api  Webhooks\n\
         14:30-15:00  bramble/api  Webhooks\n",
    );
    result.expect("gaps runs");
    assert_eq!(
        output,
        "Tue 3 Nov 2026   14:00-14:30     30m  between lines 4 and 5\n\
         1 gap, 30m in all\n"
    );
}

#[test]
fn a_timesheet_of_amounts_has_no_gaps() {
    let (result, output) = hourline(&["gaps", "-"], "2026-11-02\n1h30m internal Expenses\n");
    result.expect("gaps runs");
    assert_eq!(output, "0 gaps, 0m in all\n");
}

#[test]
fn a_bad_at_least_is_a_mistake_on_the_command_line() {
    let (result, _) = hourline(&["gaps", "--at-least", "soon", "-"], "");
    let error = result.expect_err("`soon` is not a duration");
    assert!(matches!(error, CliError::Usage(_)), "{error:?}");
    assert_eq!(error.exit_code(), 2);
}
