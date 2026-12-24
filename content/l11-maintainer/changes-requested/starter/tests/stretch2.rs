//! What `hourline gaps` is documented to do, which has to hold whichever of
//! the open comments you apply.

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

const DOCUMENTED: &str = "see `Timesheet::gaps`'s documentation and the README";

#[test]
fn entries_that_touch_leave_no_gap_between_them() {
    let (result, output) = hourline(
        &["gaps", "-"],
        "2026-11-02 Mon\n\
         09:00-10:00  internal      Planning\n\
         10:00-11:30  acme/website  Header layout\n\
         11:30-12:00  internal      Email\n",
    );
    result.expect("gaps runs");
    assert_eq!(output, "0 gaps, 0m in all\n", "{DOCUMENTED}");
}

#[test]
fn gaps_stay_within_their_own_day() {
    let (result, output) = hourline(
        &["gaps", "-"],
        "2026-11-04 Wed\n\
         09:30-12:00  acme/app     Checkout flow\n\
         13:00-17:30  acme/app     Checkout flow\n\
         2026-11-05 Thu\n\
         08:00-09:00  internal     Email\n\
         09:00-11:00  acme/app     Checkout flow\n",
    );
    result.expect("gaps runs");
    assert_eq!(
        output,
        "Wed 4 Nov 2026   12:00-13:00  1h 00m  between lines 2 and 3\n\
         1 gap, 1h 00m in all\n",
        "{DOCUMENTED}"
    );
}

#[test]
fn a_short_entry_during_a_long_one() {
    let (result, output) = hourline(
        &["gaps", "-"],
        "2026-11-02 Mon\n\
         09:00-12:00  acme/website  Workshop with the client\n\
         10:00-10:30  internal      Call with the bank\n\
         12:00-13:00  acme/website  Workshop notes\n",
    );
    result.expect("gaps runs");
    assert_eq!(output, "0 gaps, 0m in all\n", "{DOCUMENTED}");
}

#[test]
fn the_gap_after_a_crowded_morning() {
    let sheet = Timesheet::parse(
        "2026-11-03\n\
         09:00-12:00  bramble/api  Pairing on webhooks\n\
         09:30-10:00  internal     Expenses\n\
         10:15-10:30  acme/app     Release call\n\
         13:00-14:00  bramble/api  Webhooks\n",
    )
    .expect("a valid timesheet");
    let gaps: Vec<_> = sheet.gaps().collect();
    assert_eq!(gaps.len(), 1, "{DOCUMENTED}: {gaps:?}");
    assert_eq!(gaps[0].start.to_string(), "12:00", "{DOCUMENTED}");
    assert_eq!(gaps[0].end.to_string(), "13:00", "{DOCUMENTED}");
    assert!(
        std::ptr::eq(gaps[0].before, &sheet.entries()[0]),
        "{DOCUMENTED}: `before` is the entry that ends last of those before the gap"
    );
}

#[test]
fn amounts_have_no_place_in_the_day() {
    let (result, output) = hourline(
        &["gaps", "-"],
        "2026-11-06 Fri\n\
         09:00-10:00  bramble/api  Rate limits\n\
         2h           internal     Week notes\n\
         10:30-13:00  bramble/api  Rate limits\n",
    );
    result.expect("gaps runs");
    assert_eq!(
        output,
        "Fri 6 Nov 2026   10:00-10:30     30m  between lines 2 and 4\n\
         1 gap, 30m in all\n",
        "{DOCUMENTED}"
    );
}

#[test]
fn an_unknown_option_is_a_mistake_on_the_command_line() {
    let (result, _) = hourline(&["gaps", "--by", "week", "-"], "");
    let error = result.expect_err("`gaps` has no `--by`");
    assert!(matches!(error, CliError::Usage(_)), "{error:?}");
    assert!(error
        .to_string()
        .starts_with("`--by` is not an option for `gaps`"));
}
