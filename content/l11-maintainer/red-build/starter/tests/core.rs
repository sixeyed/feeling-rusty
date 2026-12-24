//! The lint job: formatting and clippy. The `fmt` and `clippy` checks run
//! those; these tests check that `hourline tags` still works and that
//! nothing was switched off to make the job pass.

mod common;

use std::fs;

use common::{assert_job_runs, assert_no_lint_switched_off, output, project_sources, root};

const WEEK: &str = "\
2026-11-02 Mon
09:00-10:30  acme/website  Header layout  #design
11:00-12:00  acme/app      Review         #review #design
1h           internal      Planning
2026-11-03 Tue
14:00-14:45  acme/app      Fix            #bug
";

#[test]
fn tags_lists_each_tag_with_its_entries_and_time() {
    assert_eq!(
        output(&["tags", "-"], WEEK),
        "#bug     1 entry       45m\n\
         #design  2 entries  2h 30m\n\
         #review  1 entry    1h 00m\n"
    );
}

#[test]
fn tags_writes_a_markdown_table() {
    assert_eq!(
        output(&["tags", "--format", "markdown", "-"], WEEK),
        "| Tag | Entries | Time | Hours |\n\
         | --- | ---: | ---: | ---: |\n\
         | #bug | 1 | 45m | 0.75 |\n\
         | #design | 2 | 2h 30m | 2.50 |\n\
         | #review | 1 | 1h 00m | 1.00 |\n"
    );
}

#[test]
fn the_lint_job_is_still_in_the_workflow() {
    assert_job_runs(
        "lint",
        &[
            "cargo fmt --all --check",
            "cargo clippy --workspace --all-targets -- -D warnings",
        ],
    );
}

#[test]
fn no_lint_is_switched_off() {
    assert_no_lint_switched_off();
}

#[test]
fn formatting_is_not_switched_off() {
    for path in project_sources() {
        let code = fs::read_to_string(&path).unwrap_or_default();
        assert!(
            !code.contains("rustfmt::skip") && !code.contains("rustfmt_skip"),
            "{} tells rustfmt to leave code alone; format it instead",
            path.strip_prefix(root()).unwrap_or(&path).display()
        );
    }
    let mut folders = vec![root().to_path_buf(), root().join("crates")];
    for member in ["hourline-core", "hourline-report", "hourline-cli"] {
        folders.push(root().join("crates").join(member));
    }
    for folder in folders {
        for name in ["rustfmt.toml", ".rustfmt.toml"] {
            let path = folder.join(name);
            assert!(
                !path.exists(),
                "{} changes how rustfmt formats the code; the project uses rustfmt's \
                 defaults, as CI does",
                path.strip_prefix(root()).unwrap_or(&path).display()
            );
        }
    }
}
