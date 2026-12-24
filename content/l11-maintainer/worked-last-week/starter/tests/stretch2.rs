//! Fix forward: `--project` picks out what it says again, and what else the
//! breaking commit did is still there.

use hourline_cli::{run, Io};
use hourline_core::{Filter, Project, Timesheet};

/// The week from the issue, cut down to four entries.
const WEEK: &str = "\
2026-11-09 Mon
09:00-12:30  acme/website     Checkout fixes
13:30-15:00  acme-labs/kiosk  Menu screen      #design
2026-11-10 Tue
2h           acme/app         Release
1h           internal         Planning
";

/// Runs the command on `stdin` and returns what it printed.
fn hourline(args: &[&str], stdin: &str) -> String {
    let mut stdin = stdin.as_bytes();
    let mut stdout = Vec::new();
    let mut io = Io {
        stdin: &mut stdin,
        stdout: &mut stdout,
        today: "2026-11-13".parse().expect("a date"),
    };
    run(args, &mut io).expect("the command runs");
    String::from_utf8(stdout).expect("UTF-8 output")
}

fn project(text: &str) -> Project {
    text.parse()
        .unwrap_or_else(|error| panic!("{text}: {error}"))
}

#[test]
fn a_clients_total_counts_only_that_clients_projects() {
    assert_eq!(
        hourline(&["total", "--project", "acme", "-"], WEEK),
        "5h 30m\n"
    );
    assert_eq!(
        hourline(&["total", "--project", "acme-labs", "-"], WEEK),
        "1h 30m\n"
    );
}

#[test]
fn a_client_pattern_matches_whole_names_only() {
    assert!(project("acme/website").matches("acme"));
    assert!(!project("acme-labs/kiosk").matches("acme"));
    assert!(!project("acmecorp/app").matches("acme"));
    assert!(!project("internal").matches("int"));
    assert!(project("internal").matches("internal"));
    assert!(project("acme").matches("acme"));
}

#[test]
fn a_filter_by_client_keeps_only_that_client() {
    let sheet = Timesheet::parse(WEEK).expect("the week parses");
    let kept: Vec<String> = sheet
        .filter(&Filter::new().project("acme"))
        .projects()
        .iter()
        .map(|project| project.to_string())
        .collect();
    assert_eq!(kept, ["acme/app", "acme/website"]);
}

#[test]
fn a_full_pattern_matches_only_that_project() {
    assert!(project("acme/website").matches("acme/website"));
    assert!(!project("acme/website-v2").matches("acme/website"));
    assert!(!project("acme/website").matches("acme/web"));
}

#[test]
fn project_names_with_capitals_are_still_read_in_lower_case() {
    assert_eq!(project("Acme/Website").to_string(), "acme/website");
    let sheet = "2026-11-09 Mon\n2h Acme/App Release\n1h Acme-Labs/Kiosk Menu\n";
    assert_eq!(
        hourline(&["total", "--project", "ACME", "-"], sheet),
        "2h 00m\n"
    );
}
