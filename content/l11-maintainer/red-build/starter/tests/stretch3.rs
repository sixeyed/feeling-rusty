//! The test job, and the job the workflow is missing. Some of these tests
//! run cargo in the workspace, as CI would.

mod common;

use std::fs;

use common::{
    assert_job_runs, assert_no_lint_switched_off, cargo, job, jobs, last_lines, project_file, root,
};

/// The two tests in `crates/hourline-cli/tests/tags.rs`.
const TAGS_TESTS: [&str; 2] = [
    "lists_the_samples_tags",
    "lists_tags_alphabetically_with_their_totals",
];

/// Checks that `printed`, the output of a test run, shows each of the tags
/// tests passing: run, not ignored or filtered out.
fn assert_tags_tests_passed(printed: &str) {
    for name in TAGS_TESTS {
        assert!(
            printed
                .lines()
                .any(|line| line == format!("test {name} ... ok")),
            "`{name}` in crates/hourline-cli/tests/tags.rs didn't run and pass. Fix the \
             test rather than removing or ignoring it:\n{}",
            last_lines(printed, 40)
        );
    }
}

#[test]
fn the_crates_own_tests_pass_as_the_test_job_runs_them() {
    // `cargo test --workspace`, as CI runs it, without this package, whose
    // tests are the ones running now.
    let (passed, printed) = cargo(
        &[
            "test",
            "--workspace",
            "--exclude",
            env!("CARGO_PKG_NAME"),
            "--no-fail-fast",
        ],
        &[],
    );
    assert!(
        passed,
        "`cargo test --workspace` fails:\n{}",
        last_lines(&printed, 60)
    );
    assert_tags_tests_passed(&printed);
}

#[test]
fn the_tags_tests_pass_every_time() {
    const RUNS: usize = 4;
    for run in 1..=RUNS {
        let (passed, printed) = cargo(&["test", "-p", "hourline-cli", "--test", "tags"], &[]);
        assert!(
            passed,
            "{}:\n{}",
            if run == 1 {
                "`cargo test -p hourline-cli --test tags` fails".to_string()
            } else {
                format!(
                    "`cargo test -p hourline-cli --test tags` passed {} time(s), then failed \
                     on run {run}. A test that passes on one run and fails on the next \
                     depends on something that changes between runs",
                    run - 1
                )
            },
            last_lines(&printed, 40)
        );
        assert_tags_tests_passed(&printed);
    }
}

#[test]
fn the_tags_tests_find_the_sample_wherever_the_project_is_checked_out() {
    let test = project_file("crates/hourline-cli/tests/tags.rs");
    for name in TAGS_TESTS {
        assert!(
            test.contains(&format!("fn {name}()")),
            "crates/hourline-cli/tests/tags.rs has lost `{name}`"
        );
    }
    assert!(
        test.contains("november.hours"),
        "`lists_the_samples_tags` should still read samples/november.hours"
    );
    for absolute in [env!("CARGO_MANIFEST_DIR"), "/Users/", "/home/", "C:\\"] {
        assert!(
            !test.contains(absolute),
            "crates/hourline-cli/tests/tags.rs names `{absolute}`, a path that is only on \
             one machine. CI checks the project out somewhere else"
        );
    }
    let copies = timesheets_under(&root().join("crates"));
    assert!(
        copies.is_empty(),
        "there's a timesheet under crates/: {copies:?}. One copy of the sample, in \
         samples/, is the one to read"
    );
}

/// Every `.hours` file under `dir`, however deep.
fn timesheets_under(dir: &std::path::Path) -> Vec<String> {
    let mut found = Vec::new();
    let Ok(entries) = fs::read_dir(dir) else {
        return found;
    };
    for entry in entries.flatten() {
        let path = entry.path();
        if path.is_dir() && path.file_name().is_some_and(|name| name != "target") {
            found.extend(timesheets_under(&path));
        } else if path
            .extension()
            .is_some_and(|extension| extension == "hours")
        {
            found.push(
                path.strip_prefix(root())
                    .unwrap_or(&path)
                    .display()
                    .to_string(),
            );
        }
    }
    found
}

#[test]
fn the_test_job_still_runs_on_three_systems() {
    assert_job_runs("test", &["cargo test --workspace"]);
    let lines = job("test");
    assert!(
        lines
            .iter()
            .any(|line| line == "os: [ubuntu-latest, macos-latest, windows-latest]"),
        "the test job should still run on Linux, macOS and Windows"
    );
}

#[test]
fn the_workflow_builds_the_documentation_with_warnings_as_errors() {
    let top_level = project_file(".github/workflows/ci.yml")
        .lines()
        .take_while(|line| line.trim() != "jobs:")
        .map(|line| match line.find('#') {
            Some(at) => &line[..at],
            None => line,
        })
        .collect::<Vec<_>>()
        .join("\n");
    let builds_docs = jobs().into_iter().any(|(_, lines)| {
        let runs_doc = lines.iter().any(|line| {
            line.contains("cargo doc") && line.contains("--workspace") && line.contains("--no-deps")
        });
        let denies_warnings = lines
            .iter()
            .map(String::as_str)
            .chain(top_level.lines())
            .any(|line| {
                line.contains("RUSTDOCFLAGS")
                    && (line.contains("-D warnings") || line.contains("-Dwarnings"))
            });
        runs_doc && denies_warnings
    });
    assert!(
        builds_docs,
        "CONTRIBUTING.md lists `RUSTDOCFLAGS=\"-D warnings\" cargo doc --workspace --no-deps`, \
         and no job in the workflow runs it"
    );
}

#[test]
fn the_documentation_builds_without_warnings() {
    let (passed, printed) = cargo(
        &["doc", "--workspace", "--no-deps"],
        &[("RUSTDOCFLAGS", "-D warnings")],
    );
    assert!(
        passed,
        "`RUSTDOCFLAGS=\"-D warnings\" cargo doc --workspace --no-deps` fails:\n{}",
        last_lines(&printed, 40)
    );
}

#[test]
fn no_lint_is_switched_off() {
    assert_no_lint_switched_off();
}
