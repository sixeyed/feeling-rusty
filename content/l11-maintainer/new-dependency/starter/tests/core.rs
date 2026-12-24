//! What did the pull request pull in? The answers are in the three files the
//! brief names; these tests check that the pull request still does what it
//! was for, and that vendor/ is as it brought it.

mod common;

use hourline_cli::{run, Io};

const SHEET: &str = "\
2026-11-02 Mon
09:00-17:30  acme/website  Header layout
15m          acme/app      Release notes
2026-11-03 Tue
2h           internal      Planning
";

/// The text that `hourline` prints for `args`, reading `SHEET`.
fn hourline(args: &[&str]) -> String {
    let mut stdin = SHEET.as_bytes();
    let mut stdout = Vec::new();
    let mut io = Io {
        stdin: &mut stdin,
        stdout: &mut stdout,
        today: "2026-11-12".parse().expect("a date"),
    };
    run(args, &mut io).expect("the report runs");
    String::from_utf8(stdout).expect("UTF-8 output")
}

#[test]
fn the_text_report_has_a_rule_above_the_total() {
    assert_eq!(
        hourline(&["report", "-"]),
        "Mon 2 Nov 2026 to Tue 3 Nov 2026\n\
         \n\
         acme/app          15m\n\
         acme/website   8h 30m\n\
         internal       2h 00m\n\
         ─────────────────────\n\
         Total         10h 45m\n"
    );
}

#[test]
fn the_rule_is_as_wide_as_the_table_with_subgroups() {
    assert_eq!(
        hourline(&["report", "--by", "client", "--then-by", "project", "-"]),
        "Mon 2 Nov 2026 to Tue 3 Nov 2026\n\
         \n\
         acme             8h 45m\n\
         \x20 acme/app          15m\n\
         \x20 acme/website   8h 30m\n\
         internal         2h 00m\n\
         \x20 internal       2h 00m\n\
         ───────────────────────\n\
         Total           10h 45m\n"
    );
}

#[test]
fn the_vendored_crates_are_as_their_authors_wrote_them() {
    common::vendor_is_untouched();
}
