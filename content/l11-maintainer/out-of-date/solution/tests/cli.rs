//! End-to-end tests: the `hourline` command run on the sample timesheet,
//! through all three crates.

use std::fs;
use std::path::Path;

use hourline_cli::{run, CliError, Io};

/// The sample timesheet in `samples/`.
fn sample() -> String {
    let path = Path::new(env!("CARGO_MANIFEST_DIR")).join("samples/november.hours");
    fs::read_to_string(&path).unwrap_or_else(|error| panic!("{}: {error}", path.display()))
}

/// Runs the command with `args` on `stdin`, as if today were Thursday
/// 12 November 2026.
fn hourline(args: &[&str], stdin: &str) -> (Result<(), CliError>, String) {
    let mut stdin = stdin.as_bytes();
    let mut stdout = Vec::new();
    let mut io = Io {
        stdin: &mut stdin,
        stdout: &mut stdout,
        today: "2026-11-12".parse().expect("a date"),
    };
    let result = run(args, &mut io);
    (result, String::from_utf8(stdout).expect("UTF-8 output"))
}

#[test]
fn reports_the_sample_by_project() {
    let (result, output) = hourline(&["report", "-"], &sample());
    result.expect("the report runs");
    assert_eq!(
        output,
        "Mon 2 Nov 2026 to Wed 11 Nov 2026\n\
         \n\
         acme/app      15h 45m\n\
         acme/website   9h 30m\n\
         bramble/api   16h 45m\n\
         internal       4h 45m\n\
         \n\
         Total         46h 45m\n"
    );
}

#[test]
fn totals_a_client_in_decimal_hours_for_an_invoice() {
    let (result, output) = hourline(
        &[
            "report",
            "--by",
            "client",
            "--format",
            "markdown",
            "--project",
            "acme",
            "-",
        ],
        &sample(),
    );
    result.expect("the report runs");
    assert!(
        output.contains("| acme | 25h 15m | 25.25 |"),
        "got:\n{output}"
    );
}

#[test]
fn the_sample_has_no_mistakes() {
    let (result, output) = hourline(&["check", "-"], &sample());
    result.expect("the sample checks clean");
    assert_eq!(
        output,
        "standard input: 21 entries on 8 days, 46h 45m in all\n"
    );
}

#[test]
fn a_total_says_which_client_and_tag_it_is_for() {
    let (result, output) = hourline(&["total", "--project", "acme", "-"], &sample());
    result.expect("the total runs");
    assert!(output.ends_with(" for acme\n"), "got: {output}");
    let (result, output) = hourline(&["total", "--tag", "#review", "-"], &sample());
    result.expect("the total runs");
    assert!(output.ends_with(" tagged #review\n"), "got: {output}");
}

#[test]
fn a_mistake_is_reported_with_its_line() {
    let (result, output) = hourline(
        &["report", "-"],
        "2026-11-02 Mon\n09:00-10:30 Acme/website\n",
    );
    assert_eq!(output, "");
    assert_eq!(
        result
            .expect_err("the second line has no valid project")
            .to_string(),
        "standard input: line 2: `Acme/website` is not a project: use lower-case letters, \
         digits, `-` and `_`, as in `client/project`"
    );
}

#[test]
fn totals_the_sample_in_decimal_hours_too() {
    // The figure an invoice needs, after the one people read.
    let (result, output) = hourline(&["total", "-"], &sample());
    result.expect("the total runs");
    assert_eq!(output, "46h 45m (46.75 hours)\n");
}

#[test]
fn a_total_for_a_period_has_its_hours_before_its_dates() {
    let (result, output) = hourline(&["total", "--last-week", "-"], &sample());
    result.expect("the total runs");
    assert_eq!(
        output,
        "28h 15m (28.25 hours) from Mon 2 Nov 2026 to Sun 8 Nov 2026\n"
    );
}
