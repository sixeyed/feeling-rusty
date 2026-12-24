//! `hourline tags`, run as the command would be run.

use std::path::Path;

use hourline_cli::{run, Io};

/// Two days with eight tags, written out of alphabetical order.
const WEEK: &str = "\
2026-11-02 Mon
09:00-11:00  acme/app      Payment errors    #bug
11:00-11:30  internal      Expenses          #admin
11:30-12:00  internal      Stand-up          #meeting
13:00-14:15  acme/website  Footer            #design
2026-11-03 Tue
09:00-12:00  bramble/api   Site visit        #travel
14:00-14:45  internal      Backups           #ops
15:00-16:00  acme/app      Pull request      #review
16:00-16:20  bramble/api   A question        #support
";

/// Runs the command with `args` on `stdin`, as if today were Thursday
/// 12 November 2026, and gives back what it printed.
fn hourline(args: &[&str], stdin: &str) -> String {
    let mut stdin = stdin.as_bytes();
    let mut stdout = Vec::new();
    let mut io = Io {
        stdin: &mut stdin,
        stdout: &mut stdout,
        today: "2026-11-12".parse().expect("a date"),
    };
    if let Err(error) = run(args, &mut io) {
        panic!("hourline {}: {error}", args.join(" "));
    }
    String::from_utf8(stdout).expect("UTF-8 output")
}

#[test]
fn lists_the_samples_tags() {
    // Cargo runs a crate's tests in the crate's own folder, so the sample at
    // the root of the workspace is found from there.
    let sample = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../samples/november.hours");
    let output = hourline(&["tags", sample.to_str().expect("a UTF-8 path")], "");
    assert_eq!(
        output,
        "#bug     4 entries  12h 15m\n\
         #design  3 entries   6h 00m\n\
         #review  2 entries   2h 15m\n"
    );
}

#[test]
fn lists_tags_alphabetically_with_their_totals() {
    let expected = [
        ("#admin", "30m"),
        ("#bug", "2h 00m"),
        ("#design", "1h 15m"),
        ("#meeting", "30m"),
        ("#ops", "45m"),
        ("#review", "1h 00m"),
        ("#support", "20m"),
        ("#travel", "3h 00m"),
    ];
    let output = hourline(&["tags", "-"], WEEK);
    assert_eq!(output.lines().count(), expected.len(), "got:\n{output}");
    for (line, (tag, time)) in output.lines().zip(expected) {
        assert!(
            line.starts_with(tag) && line.ends_with(time),
            "expected {tag} with {time}, got `{line}`"
        );
    }
}
