//! Running a stage's checks against a cargo project and turning the output into results.

use crate::content::{Challenge, CheckSpec, Stage};
use chrono::{DateTime, Utc};
use serde::Serialize;
use std::path::{Path, PathBuf};
use std::time::Duration;
use tokio::process::Command;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "kebab-case")]
pub enum Outcome {
    Running,
    Passed,
    Failed,
    BuildError,
}

#[derive(Debug, Clone, Serialize)]
pub struct TestResult {
    pub name: String,
    /// "passed" | "failed" | "ignored" | "not-run"
    pub status: &'static str,
    pub output: Option<String>,
}

#[derive(Debug, Clone, Serialize)]
pub struct CheckItem {
    pub kind: &'static str,
    pub title: String,
    pub status: Outcome,
    pub tests: Vec<TestResult>,
    pub output: String,
}

#[derive(Debug, Clone, Serialize)]
pub struct StageResult {
    pub stage: String,
    pub status: Outcome,
    pub items: Vec<CheckItem>,
}

#[derive(Debug, Clone, Serialize)]
pub struct CheckResult {
    pub seq: u64,
    pub status: Outcome,
    pub started_at: DateTime<Utc>,
    pub duration_ms: Option<u64>,
    pub stages: Vec<StageResult>,
}

/// Where and how to run cargo.
#[derive(Debug, Clone)]
pub struct CheckEnv {
    /// Shared cargo target directory, so dependencies are built once across challenges.
    pub target_dir: PathBuf,
    /// Scratch space for baseline copies (regression checks).
    pub scratch_dir: PathBuf,
}

struct Ran {
    success: bool,
    timed_out: bool,
    stdout: String,
    stderr: String,
}

/// Building may download and compile dependencies; running the learner's tests should be quick.
const BUILD_TIMEOUT: Duration = Duration::from_secs(600);
const TEST_TIMEOUT: Duration = Duration::from_secs(30);

async fn cargo(dir: &Path, env: &CheckEnv, args: &[&str], limit: Duration) -> Ran {
    let child = Command::new("cargo")
        .args(args)
        .current_dir(dir)
        .env("CARGO_TARGET_DIR", &env.target_dir)
        .env("CARGO_TERM_COLOR", "never")
        .env_remove("RUSTFLAGS")
        .kill_on_drop(true)
        .output();
    match tokio::time::timeout(limit, child).await {
        Ok(Ok(o)) => Ran {
            success: o.status.success(),
            timed_out: false,
            stdout: String::from_utf8_lossy(&o.stdout).into_owned(),
            stderr: String::from_utf8_lossy(&o.stderr).into_owned(),
        },
        Ok(Err(e)) => Ran {
            success: false,
            timed_out: false,
            stdout: String::new(),
            stderr: format!("could not run cargo: {e}"),
        },
        // Dropping the future kills cargo (kill_on_drop).
        Err(_) => Ran {
            success: false,
            timed_out: true,
            stdout: String::new(),
            stderr: String::new(),
        },
    }
}

/// Drop cargo's progress chatter, keep diagnostics.
fn tidy_stderr(stderr: &str) -> String {
    stderr
        .lines()
        .filter(|l| {
            let t = l.trim_start();
            !(t.starts_with("Compiling ")
                || t.starts_with("Finished ")
                || t.starts_with("Running ")
                || t.starts_with("Checking ")
                || t.starts_with("Downloading ")
                || t.starts_with("Downloaded ")
                || t.starts_with("Updating ")
                || t.starts_with("Locking ")
                || t.starts_with("Adding ")
                || t.starts_with("Blocking ")
                || t.starts_with("Doc-tests "))
        })
        .collect::<Vec<_>>()
        .join("\n")
        .trim()
        .to_string()
}

/// Parse libtest's human output.
pub fn parse_test_output(stdout: &str) -> (bool, Vec<TestResult>) {
    let ran = stdout.contains("\nrunning ") || stdout.starts_with("running ");
    let mut tests: Vec<TestResult> = Vec::new();
    for line in stdout.lines() {
        let Some(rest) = line.strip_prefix("test ") else {
            continue;
        };
        let Some((name, verdict)) = rest.rsplit_once(" ... ") else {
            continue;
        };
        let name = name.split(" - ").next().unwrap_or(name).trim();
        let status = match verdict.trim() {
            "ok" => "passed",
            v if v.starts_with("FAILED") => "failed",
            v if v.starts_with("ignored") => "ignored",
            _ => continue,
        };
        tests.push(TestResult {
            name: name.to_string(),
            status,
            output: None,
        });
    }
    // Failure details: "---- name stdout ----" blocks inside the "failures:" section.
    let mut current: Option<(String, String)> = None;
    let mut blocks: Vec<(String, String)> = Vec::new();
    for line in stdout.lines() {
        if let Some(name) = line
            .strip_prefix("---- ")
            .and_then(|l| l.strip_suffix(" ----"))
        {
            if let Some(b) = current.take() {
                blocks.push(b);
            }
            let name = name
                .trim_end_matches(" stdout")
                .trim_end_matches(" stderr")
                .to_string();
            current = Some((name, String::new()));
        } else if line == "failures:" || line.starts_with("test result:") {
            if let Some(b) = current.take() {
                blocks.push(b);
            }
        } else if let Some((_, text)) = current.as_mut() {
            text.push_str(line);
            text.push('\n');
        }
    }
    if let Some(b) = current.take() {
        blocks.push(b);
    }
    for (name, text) in blocks {
        if let Some(t) = tests.iter_mut().find(|t| t.name == name) {
            let text = text
                .lines()
                .filter(|l| !l.starts_with("note: run with `RUST_BACKTRACE"))
                .collect::<Vec<_>>()
                .join("\n");
            t.output = Some(text.trim().to_string());
        }
    }
    (ran, tests)
}

async fn run_tests(dir: &Path, env: &CheckEnv, target: &str, expected: &[String]) -> CheckItem {
    let not_run = || -> Vec<TestResult> {
        expected
            .iter()
            .map(|n| TestResult {
                name: n.clone(),
                status: "not-run",
                output: None,
            })
            .collect()
    };
    // Build first with a generous limit, then run with a short one to catch infinite loops.
    let built = cargo(
        dir,
        env,
        &["test", "--test", target, "--no-run"],
        BUILD_TIMEOUT,
    )
    .await;
    if !built.success {
        return CheckItem {
            kind: "test",
            title: "Tests".into(),
            status: Outcome::BuildError,
            tests: not_run(),
            output: if built.timed_out {
                "The build took too long and was stopped.".into()
            } else {
                tidy_stderr(&built.stderr)
            },
        };
    }
    let ran = cargo(
        dir,
        env,
        &["test", "--test", target, "--no-fail-fast"],
        TEST_TIMEOUT,
    )
    .await;
    if ran.timed_out {
        return CheckItem {
            kind: "test",
            title: "Tests".into(),
            status: Outcome::Failed,
            tests: not_run(),
            output: format!(
                "The tests were stopped after {} seconds. That usually means a loop that never ends: check that every loop has a way out.",
                TEST_TIMEOUT.as_secs()
            ),
        };
    }
    let (tests_ran, mut tests) = parse_test_output(&ran.stdout);
    let mut diagnostics = tidy_stderr(&ran.stderr);
    if tests_ran {
        // Cargo's "test failed, to rerun pass ..." trailer adds nothing the test list doesn't say.
        if let Some(at) = diagnostics.find("error: test failed, to rerun") {
            diagnostics.truncate(at);
            diagnostics = diagnostics.trim().to_string();
        }
    }
    if !tests_ran {
        return CheckItem {
            kind: "test",
            title: "Tests".into(),
            status: Outcome::BuildError,
            tests: not_run(),
            output: diagnostics,
        };
    }
    // Keep the order the author wrote them in, where we know it.
    tests.sort_by_key(|t| {
        expected
            .iter()
            .position(|n| t.name == *n || t.name.ends_with(&format!("::{n}")))
            .unwrap_or(usize::MAX)
    });
    let any_failed = tests.iter().any(|t| t.status == "failed");
    let status = if ran.success && !any_failed {
        Outcome::Passed
    } else {
        Outcome::Failed
    };
    CheckItem {
        kind: "test",
        title: "Tests".into(),
        status,
        tests,
        output: diagnostics,
    }
}

async fn run_clippy(dir: &Path, env: &CheckEnv) -> CheckItem {
    let ran = cargo(
        dir,
        env,
        &["clippy", "--all-targets", "--", "-D", "warnings"],
        BUILD_TIMEOUT,
    )
    .await;
    let output = tidy_stderr(&ran.stderr);
    let status = if ran.success {
        Outcome::Passed
    } else if output.contains("error[E") {
        Outcome::BuildError
    } else {
        Outcome::Failed
    };
    CheckItem {
        kind: "clippy",
        title: "Clippy is clean".into(),
        status,
        tests: Vec::new(),
        output,
    }
}

/// `cargo fmt --check`: the code must already be formatted the way rustfmt would format it.
async fn run_fmt(dir: &Path, env: &CheckEnv) -> CheckItem {
    let ran = cargo(dir, env, &["fmt", "--check"], BUILD_TIMEOUT).await;
    let (status, output) = if ran.success {
        (Outcome::Passed, String::new())
    } else if ran.stdout.trim().is_empty() {
        // rustfmt couldn't parse the code, or isn't installed.
        (Outcome::BuildError, tidy_stderr(&ran.stderr))
    } else {
        let mut diff: Vec<&str> = ran.stdout.lines().take(60).collect();
        if ran.stdout.lines().count() > 60 {
            diff.push("...");
        }
        (
            Outcome::Failed,
            format!(
                "Run `cargo fmt` to fix the formatting. rustfmt would change:\n\n{}",
                diff.join("\n")
            ),
        )
    };
    CheckItem {
        kind: "fmt",
        title: "Formatted with rustfmt".into(),
        status,
        tests: Vec::new(),
        output,
    }
}

/// `cargo test --doc`: every example in the docs must compile and pass.
async fn run_doctest(dir: &Path, env: &CheckEnv) -> CheckItem {
    let ran = cargo(dir, env, &["test", "--doc"], BUILD_TIMEOUT).await;
    let (tests_ran, _) = parse_test_output(&ran.stdout);
    // Doc test lines read "test src/lib.rs - mean (line 12) ... ok"; keep the item and line.
    let tests: Vec<TestResult> = ran
        .stdout
        .lines()
        .filter_map(|line| {
            let (name, verdict) = line.strip_prefix("test ")?.rsplit_once(" ... ")?;
            let status = match verdict.trim() {
                "ok" => "passed",
                v if v.starts_with("FAILED") => "failed",
                _ => return None,
            };
            Some(TestResult {
                name: name
                    .split_once(" - ")
                    .map_or(name, |(_, item)| item)
                    .to_string(),
                status,
                output: None,
            })
        })
        .collect();
    let (status, output) = if !tests_ran {
        (Outcome::BuildError, tidy_stderr(&ran.stderr))
    } else if tests.is_empty() {
        (
            Outcome::Failed,
            "No doc tests found. Add an example in a ```rust block to a doc comment.".to_string(),
        )
    } else if ran.success {
        (Outcome::Passed, String::new())
    } else {
        (Outcome::Failed, ran.stdout.clone())
    };
    CheckItem {
        kind: "doctest",
        title: "Doc tests pass".into(),
        status,
        tests,
        output,
    }
}

/// The verdict for `cargo test --lib`: the tests must pass, and there must be at least one.
fn unit_verdict(
    success: bool,
    tests_ran: bool,
    tests: &[TestResult],
    stderr: &str,
) -> (Outcome, String) {
    if !tests_ran {
        (Outcome::BuildError, tidy_stderr(stderr))
    } else if tests.iter().all(|t| t.status == "ignored") {
        // No tests at all, or only #[ignore]d ones: nothing actually checked the code.
        (
            Outcome::Failed,
            "No unit tests found. Add a #[cfg(test)] mod tests with at least one #[test] to src/lib.rs."
                .to_string(),
        )
    } else if success {
        (Outcome::Passed, String::new())
    } else {
        (Outcome::Failed, String::new())
    }
}

/// `cargo test --lib`: the tests in the library (src/lib.rs or its modules) must pass, and there
/// must be at least one.
async fn run_unit(dir: &Path, env: &CheckEnv) -> CheckItem {
    // Like run_tests: build with a generous limit, then run the learner's tests with a short one.
    let built = cargo(dir, env, &["test", "--lib", "--no-run"], BUILD_TIMEOUT).await;
    if !built.success {
        return CheckItem {
            kind: "unit",
            title: "Unit tests pass".into(),
            status: Outcome::BuildError,
            tests: Vec::new(),
            output: if built.timed_out {
                "The build took too long and was stopped.".into()
            } else {
                tidy_stderr(&built.stderr)
            },
        };
    }
    let ran = cargo(dir, env, &["test", "--lib"], TEST_TIMEOUT).await;
    if ran.timed_out {
        return CheckItem {
            kind: "unit",
            title: "Unit tests pass".into(),
            status: Outcome::Failed,
            tests: Vec::new(),
            output: format!(
                "The tests were stopped after {} seconds. That usually means a loop that never ends: check that every loop has a way out.",
                TEST_TIMEOUT.as_secs()
            ),
        };
    }
    let (tests_ran, tests) = parse_test_output(&ran.stdout);
    let (status, mut output) = unit_verdict(ran.success, tests_ran, &tests, &ran.stderr);
    if status == Outcome::Failed && tests.iter().any(|t| t.status != "ignored") {
        output = ran.stdout.clone();
    }
    CheckItem {
        kind: "unit",
        title: "Unit tests pass".into(),
        status,
        tests,
        output,
    }
}

/// The learner's own test must fail on the untouched starter and pass on their code.
async fn run_regression(
    challenge: &Challenge,
    baseline_src: &Path,
    dir: &Path,
    env: &CheckEnv,
    test: &str,
) -> Vec<CheckItem> {
    let rel = Path::new("tests").join(format!("{test}.rs"));
    let theirs = dir.join(&rel);
    let fail_title = format!("tests/{test}.rs fails on the original code");
    let pass_title = format!("tests/{test}.rs passes on your code");
    let Ok(source) = std::fs::read_to_string(&theirs) else {
        return vec![CheckItem {
            kind: "regression",
            title: fail_title,
            status: Outcome::Failed,
            tests: Vec::new(),
            output: format!(
                "tests/{test}.rs doesn't exist yet. Create it and add at least one #[test]."
            ),
        }];
    };
    let names = crate::content::test_names_in(&source);
    if names.is_empty() {
        return vec![CheckItem {
            kind: "regression",
            title: fail_title,
            status: Outcome::Failed,
            tests: Vec::new(),
            output: format!("tests/{test}.rs has no #[test] functions yet."),
        }];
    }
    // Baseline: pristine starter sources plus only the learner's regression test.
    let baseline = env.scratch_dir.join(format!("{}-baseline", challenge.id));
    let _ = std::fs::remove_dir_all(&baseline);
    let prepared = crate::workspace::copy_tree(baseline_src, &baseline, &|rel| {
        challenge.stage_of_test_file(rel).is_some()
    })
    .and_then(|_| {
        std::fs::create_dir_all(baseline.join("tests"))?;
        std::fs::copy(&theirs, baseline.join(&rel))?;
        Ok(())
    });
    if let Err(e) = prepared {
        return vec![CheckItem {
            kind: "regression",
            title: fail_title,
            status: Outcome::BuildError,
            tests: Vec::new(),
            output: format!("could not prepare the baseline copy: {e:#}"),
        }];
    }
    // The baseline is the same package at a different path. Sharing a target directory would let
    // cargo mix up the two builds, so it gets its own.
    let baseline_env = CheckEnv {
        target_dir: env.scratch_dir.join("baseline-target"),
        scratch_dir: env.scratch_dir.clone(),
    };
    let mut on_baseline = run_tests(&baseline, &baseline_env, test, &names).await;
    on_baseline.kind = "regression";
    on_baseline.title = fail_title;
    on_baseline.status = match on_baseline.status {
        // Inverted: we want to see it fail there.
        Outcome::Failed => Outcome::Passed,
        Outcome::Passed => {
            on_baseline.output = "Your test passes on the original, buggy code, so it doesn't catch the bug. A regression test must fail before the fix and pass after it.".into();
            Outcome::Failed
        }
        Outcome::BuildError => {
            on_baseline.output = format!(
                "Your test doesn't compile against the original code. A regression test should only use the API that already existed.\n\n{}",
                on_baseline.output
            );
            Outcome::Failed
        }
        Outcome::Running => Outcome::Failed,
    };
    for t in &mut on_baseline.tests {
        // Shown as evidence, not as a to-do list.
        t.status = match t.status {
            "failed" => "passed",
            "passed" => "failed",
            other => other,
        };
        t.name = format!("{} (fails on original)", t.name);
    }
    let mut on_theirs = run_tests(dir, env, test, &names).await;
    on_theirs.kind = "regression";
    on_theirs.title = pass_title;
    vec![on_baseline, on_theirs]
}

fn run_answer(dir: &Path, file: &str, expect: &str) -> CheckItem {
    let got = std::fs::read_to_string(dir.join(file)).unwrap_or_default();
    let ok = !got.trim().is_empty() && got.trim().eq_ignore_ascii_case(expect.trim());
    CheckItem {
        kind: "answer",
        title: format!("Answer in {file}"),
        status: if ok { Outcome::Passed } else { Outcome::Failed },
        tests: Vec::new(),
        output: if ok {
            String::new()
        } else if got.trim().is_empty() {
            format!("Put your answer in {file}.")
        } else {
            format!("The answer in {file} isn't right yet.")
        },
    }
}

fn combine(statuses: impl Iterator<Item = Outcome>) -> Outcome {
    let mut out = Outcome::Passed;
    for s in statuses {
        match s {
            Outcome::BuildError => return Outcome::BuildError,
            Outcome::Failed | Outcome::Running => out = Outcome::Failed,
            Outcome::Passed => {}
        }
    }
    out
}

/// Run every check of one stage in `dir`. `baseline_src` is the pristine starter.
pub async fn run_stage(
    challenge: &Challenge,
    stage: &Stage,
    dir: &Path,
    baseline_src: &Path,
    env: &CheckEnv,
) -> StageResult {
    let mut items = Vec::new();
    for spec in &stage.checks {
        match spec {
            CheckSpec::Test => items.push(run_tests(dir, env, &stage.id, &stage.test_names).await),
            CheckSpec::Clippy => {
                // No point linting code that doesn't build or pass yet.
                if items
                    .iter()
                    .all(|i: &CheckItem| i.status == Outcome::Passed)
                {
                    items.push(run_clippy(dir, env).await)
                } else {
                    items.push(CheckItem {
                        kind: "clippy",
                        title: "Clippy is clean".into(),
                        status: Outcome::Failed,
                        tests: Vec::new(),
                        output: "Runs once the checks above pass.".into(),
                    })
                }
            }
            CheckSpec::Fmt => items.push(run_fmt(dir, env).await),
            CheckSpec::Doctest => items.push(run_doctest(dir, env).await),
            CheckSpec::Unit => items.push(run_unit(dir, env).await),
            CheckSpec::Regression { test } => {
                items.extend(run_regression(challenge, baseline_src, dir, env, test).await)
            }
            CheckSpec::Answer { file, expect } => items.push(run_answer(dir, file, expect)),
        }
    }
    StageResult {
        stage: stage.id.clone(),
        status: combine(items.iter().map(|i| i.status)),
        items,
    }
}

pub fn overall(stages: &[StageResult]) -> Outcome {
    combine(stages.iter().map(|s| s.status))
}

#[cfg(test)]
mod tests {
    use super::*;

    const SAMPLE: &str = "
running 3 tests
test adds ... ok
test subtracts ... FAILED
test slow ... ignored

failures:

---- subtracts stdout ----

thread 'subtracts' panicked at tests/core.rs:9:5:
assertion `left == right` failed
  left: 3
 right: 1
note: run with `RUST_BACKTRACE=1` environment variable to display a backtrace


failures:
    subtracts

test result: FAILED. 1 passed; 1 failed; 1 ignored; 0 measured; 0 filtered out; finished in 0.00s
";

    #[test]
    fn unit_check_fails_when_there_are_no_tests() {
        let (status, output) = unit_verdict(true, true, &[], "");
        assert_eq!(status, Outcome::Failed);
        assert_eq!(
            output,
            "No unit tests found. Add a #[cfg(test)] mod tests with at least one #[test] to src/lib.rs."
        );
    }

    #[test]
    fn unit_check_fails_when_every_test_is_ignored() {
        let ignored = vec![TestResult {
            name: "tests::slow".into(),
            status: "ignored",
            output: None,
        }];
        let (status, output) = unit_verdict(true, true, &ignored, "");
        assert_eq!(status, Outcome::Failed);
        assert_eq!(
            output,
            "No unit tests found. Add a #[cfg(test)] mod tests with at least one #[test] to src/lib.rs."
        );
    }

    #[test]
    fn unit_check_is_a_build_error_when_nothing_ran() {
        let (status, output) = unit_verdict(false, false, &[], "error[E0308]: mismatched types");
        assert_eq!(status, Outcome::BuildError);
        assert!(output.contains("E0308"));
    }

    #[test]
    fn unit_check_passes_and_fails_with_the_tests() {
        let (_, tests) = parse_test_output(SAMPLE);
        assert_eq!(unit_verdict(false, true, &tests, "").0, Outcome::Failed);
        let passed = vec![TestResult {
            name: "tests::adds".into(),
            status: "passed",
            output: None,
        }];
        assert_eq!(unit_verdict(true, true, &passed, "").0, Outcome::Passed);
    }

    #[test]
    fn parses_libtest_output() {
        let (ran, tests) = parse_test_output(SAMPLE);
        assert!(ran);
        assert_eq!(tests.len(), 3);
        assert_eq!(tests[0].status, "passed");
        assert_eq!(tests[1].status, "failed");
        assert_eq!(tests[2].status, "ignored");
        let out = tests[1].output.as_deref().unwrap();
        assert!(out.contains("left: 3"));
        assert!(!out.contains("RUST_BACKTRACE"));
    }

    #[test]
    fn no_running_line_means_build_error() {
        let (ran, tests) = parse_test_output("");
        assert!(!ran);
        assert!(tests.is_empty());
    }
}
