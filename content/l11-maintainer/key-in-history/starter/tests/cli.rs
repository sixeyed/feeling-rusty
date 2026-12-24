//! End-to-end tests: the `hourline` command run on the sample timesheet,
//! through all three crates.

use std::fs;
use std::path::Path;

use hourline_cli::invoice::{import_file, ApiKey};
use hourline_cli::{run, CliError, Io};
use hourline_core::{Filter, Timesheet};
use hourline_report::{Report, ReportOptions};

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
fn invoices_a_client_s_projects() {
    // The tests are built without TALLOWBOOK_KEY, so `hourline invoice`
    // can't run here: build the file with a key of the test's own.
    let sheet = Timesheet::parse(&sample()).expect("the sample parses");
    let options = ReportOptions {
        filter: Filter::new().project("acme"),
        ..ReportOptions::default()
    };
    let report = Report::build(&sheet, &options);
    let key = ApiKey::new("TLWB-TEST-0000-0000-0000-0000");
    let file = import_file(&report, "acme", &key);
    assert_eq!(
        file.lines().collect::<Vec<_>>(),
        [
            "tallowbook-import 1",
            "key TLWB-TEST-0000-0000-0000-0000",
            "client acme",
            "from 2026-11-02",
            "to 2026-11-11",
            "line acme/app 15.75",
            "line acme/website 9.50",
            "total 25.25",
        ]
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
