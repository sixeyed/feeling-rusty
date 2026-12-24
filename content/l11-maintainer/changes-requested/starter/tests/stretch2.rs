//! The comment that is wrong: what the code must go on doing.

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

#[test]
fn a_call_in_the_middle_of_a_workshop_leaves_no_gap() {
    let (result, output) = hourline(
        &["gaps", "-"],
        "2026-11-02 Mon\n\
         09:00-12:00  acme/website  Workshop with the client\n\
         10:00-10:30  internal      Call with the bank\n\
         12:00-13:00  acme/website  Workshop notes\n",
    );
    result.expect("gaps runs");
    assert_eq!(
        output, "0 gaps, 0m in all\n",
        "the README and `Timesheet::gaps`'s documentation both say that an entry \
         inside a longer one doesn't end the longer one's time"
    );
}

#[test]
fn the_gap_after_a_long_entry_starts_when_it_ends() {
    let sheet = Timesheet::parse(
        "2026-11-02\n\
         09:00-12:00  acme/website  Workshop with the client\n\
         10:00-10:30  internal      Call with the bank\n\
         13:00-14:00  acme/website  Workshop notes\n",
    )
    .expect("a valid timesheet");
    let gaps: Vec<_> = sheet.gaps().collect();
    assert_eq!(gaps.len(), 1, "one gap, from 12:00 to 13:00: {gaps:?}");
    assert_eq!(gaps[0].start.to_string(), "12:00");
    assert_eq!(gaps[0].end.to_string(), "13:00");
    assert!(
        std::ptr::eq(gaps[0].before, &sheet.entries()[0]),
        "the gap comes after the workshop, which ends last, not after the call inside it"
    );
}

#[test]
fn several_entries_inside_one_leave_no_gap() {
    let (result, output) = hourline(
        &["gaps", "-"],
        "2026-11-03 Tue\n\
         13:00-17:00  bramble/api  Pairing on webhooks\n\
         13:30-14:00  internal     Expenses\n\
         14:15-14:30  acme/app     Release call\n\
         16:00-16:15  internal     Standup\n\
         17:30-18:00  internal     Planning\n",
    );
    result.expect("gaps runs");
    assert_eq!(
        output,
        "Tue 3 Nov 2026   17:00-17:30     30m  between lines 2 and 6\n\
         1 gap, 30m in all\n"
    );
}
