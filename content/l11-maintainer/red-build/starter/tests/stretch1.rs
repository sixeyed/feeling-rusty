//! The feature-matrix job. These tests run twice: with the default
//! features, and with `--no-default-features`, which turns CSV off in every
//! crate.

mod common;

use common::{assert_job_runs, assert_no_lint_switched_off, output, project_file, squashed};

const DAY: &str = "\
2026-11-02 Mon
09:00-10:30  acme/website  Header layout  #design
11:00-11:45  acme/app      Fix            #bug
";

#[test]
fn tags_writes_text_and_markdown_in_every_build() {
    assert_eq!(
        output(&["tags", "-"], DAY),
        "#bug     1 entry     45m\n\
         #design  1 entry  1h 30m\n"
    );
    assert!(
        output(&["tags", "--format", "markdown", "-"], DAY).contains("| #design | 1 | 1h 30m |")
    );
}

#[cfg(feature = "csv")]
#[test]
fn with_csv_tags_writes_csv() {
    assert_eq!(
        output(&["tags", "--format", "csv", "-"], DAY),
        "tag,entries,minutes,hours\nbug,1,45,0.75\ndesign,1,90,1.50\n"
    );
}

#[cfg(not(feature = "csv"))]
#[test]
fn without_csv_tags_refuses_csv_and_says_why() {
    let (result, printed) = common::hourline(&["tags", "--format", "csv", "-"], DAY);
    assert_eq!(printed, "");
    let error = result.expect_err("a build without CSV has no CSV to write");
    assert_eq!(
        error.to_string(),
        "this build of hourline has no csv output: build it with the `csv` feature"
    );
    assert_eq!(error.exit_code(), 2);
}

#[cfg(not(feature = "csv"))]
#[test]
fn without_csv_report_refuses_csv_too() {
    let (result, _) = common::hourline(&["report", "--format", "csv", "-"], DAY);
    assert!(
        result.is_err(),
        "`report --format csv` worked in a build without CSV"
    );
}

#[test]
fn csv_is_still_an_optional_feature() {
    let report = squashed(&project_file("crates/hourline-report/Cargo.toml"));
    assert!(
        report.contains("default=[\"csv\"]") && report.contains("csv=[]"),
        "hourline-report's `csv` feature should stay as it was: `default = [\"csv\"]` and `csv = []`"
    );
    let cli = squashed(&project_file("crates/hourline-cli/Cargo.toml"));
    assert!(
        cli.contains("default=[\"csv\"]") && cli.contains("csv=[\"hourline-report/csv\"]"),
        "hourline-cli's `csv` feature should stay as it was"
    );
    let root = squashed(&project_file("Cargo.toml"));
    assert!(
        root.contains("csv=[\"hourline-report/csv\",\"hourline-cli/csv\"]")
            && root.matches("default-features=false").count() >= 2,
        "the root's `csv` feature and its `default-features = false` dependencies should \
         stay as they were: they are what lets --no-default-features turn CSV off"
    );
    let render = squashed(&project_file("crates/hourline-report/src/render/mod.rs"));
    assert!(
        render.contains("#[cfg(feature=\"csv\")]Csv,"),
        "`Format::Csv` should still exist only with the `csv` feature"
    );
}

#[test]
fn the_feature_job_is_still_in_the_workflow() {
    assert_job_runs(
        "features",
        &[
            "cargo test -p hourline-report --no-default-features",
            "cargo build -p hourline-cli --no-default-features",
            "cargo test --workspace --all-features",
        ],
    );
}

#[test]
fn no_lint_is_switched_off() {
    assert_no_lint_switched_off();
}
