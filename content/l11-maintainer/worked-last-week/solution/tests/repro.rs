//! Reproduces issue #131: `hourline total --project acme` counted the hours
//! of another client whose name starts with `acme`.

use hourline_cli::{run, Io};

/// The reporter's week, cut down to four entries.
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

#[test]
fn a_clients_total_counts_only_that_clients_projects() {
    assert_eq!(
        hourline(&["total", "--project", "acme", "-"], WEEK),
        "5h 30m\n"
    );
}
