//! Do without it: the rule above the total stays, and hourline depends on
//! nothing but its own crates again.

mod common;

use std::path::Path;
use std::process::Command;

use hourline_cli::{run, Io};

const SHEET: &str = "\
2026-11-02 Mon
09:00-17:30  acme/website  Header layout
15m          acme/app      Release notes
2026-11-03 Tue
2h           internal      Planning
";

/// The text that `hourline` prints for `args`, reading `sheet`.
fn hourline(args: &[&str], sheet: &str) -> String {
    let mut stdin = sheet.as_bytes();
    let mut stdout = Vec::new();
    let mut io = Io {
        stdin: &mut stdin,
        stdout: &mut stdout,
        today: "2026-11-12".parse().expect("a date"),
    };
    run(args, &mut io).expect("the report runs");
    String::from_utf8(stdout).expect("UTF-8 output")
}

/// The hourline packages: the workspace root and its three crates.
const HOURLINE: &[&str] = &[
    "l11-new-dependency",
    "hourline-core",
    "hourline-report",
    "hourline-cli",
];

#[test]
fn hourline_depends_on_nothing_but_its_own_crates() {
    let cargo = std::env::var_os("CARGO").unwrap_or_else(|| "cargo".into());
    let output = Command::new(cargo)
        .current_dir(env!("CARGO_MANIFEST_DIR"))
        .args(["tree", "--offline", "--workspace", "--target", "all"])
        .args(["--prefix", "none"])
        .args(["--edges", "normal,build,dev", "--color", "never"])
        .output()
        .expect("running cargo tree");
    let tree = String::from_utf8_lossy(&output.stdout);
    assert!(
        output.status.success(),
        "cargo tree failed:\n{}",
        String::from_utf8_lossy(&output.stderr)
    );
    let mut others: Vec<&str> = tree
        .lines()
        .filter_map(|line| line.split_whitespace().next())
        .filter(|name| !HOURLINE.contains(name))
        .collect();
    others.sort_unstable();
    others.dedup();
    assert!(
        others.is_empty(),
        "hourline still depends on {}: `cargo tree` should show only its own four packages",
        others.join(", ")
    );
}

#[test]
fn the_text_report_still_has_a_rule_above_the_total() {
    assert_eq!(
        hourline(&["report", "-"], SHEET),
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
fn the_rule_still_spans_subgroups_and_a_rounding_note_follows_the_total() {
    assert_eq!(
        hourline(
            &[
                "report",
                "--by",
                "week",
                "--then-by",
                "project",
                "--round-up",
                "1h",
                "-"
            ],
            SHEET
        ),
        "Mon 2 Nov 2026 to Tue 3 Nov 2026\n\
         \n\
         Week of Mon 2 Nov 2026  12h 00m\n\
         \x20 acme/app               1h 00m\n\
         \x20 acme/website           9h 00m\n\
         \x20 internal               2h 00m\n\
         ───────────────────────────────\n\
         Total                   12h 00m\n\
         (each entry rounded up to 1h 00m)\n"
    );
}

#[test]
fn a_report_with_nothing_in_it_still_says_so() {
    assert_eq!(
        hourline(&["report", "--tag", "nowhere", "-"], SHEET),
        "No entries.\n"
    );
}

#[test]
fn hourline_report_no_longer_names_tabwright() {
    let manifest = Path::new(env!("CARGO_MANIFEST_DIR")).join("crates/hourline-report/Cargo.toml");
    let text = std::fs::read_to_string(manifest).expect("hourline-report's Cargo.toml");
    assert!(
        !text.contains("tabwright"),
        "crates/hourline-report/Cargo.toml still mentions tabwright"
    );
}

#[test]
fn the_vendored_crates_are_as_their_authors_wrote_them() {
    common::vendor_is_untouched();
}
