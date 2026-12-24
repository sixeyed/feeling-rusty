//! Your `tests/repro.rs` must tell a good commit from a bad one: pass on
//! `v0.4.0`, where the totals were right, and fail on `main` as you found it,
//! where they aren't. These tests check that by running it on both.
//!
//! Each one exports a commit with `git archive` into a scratch folder in the
//! build directory, copies your `tests/repro.rs` in beside that commit's own
//! files, and runs `cargo test --test repro` there, with a
//! target directory of its own. Nothing in your working tree changes, and
//! these tests keep passing once you've fixed the bug, because neither
//! commit moves when you commit to `main`.

use std::fs;
use std::io::Write;
use std::path::{Path, PathBuf};
use std::process::{Command, Output, Stdio};

/// The good end: the 0.4.0 release.
const GOOD: &str = "v0.4.0";

/// The bad end: the commit `main` pointed at when you started. The history
/// is replayed from patches, so this is the same on every machine.
const BAD: &str = "11e9559ae46845b2fc8fc3b8944a0e124391c471";

fn root() -> &'static Path {
    Path::new(env!("CARGO_MANIFEST_DIR"))
}

fn repro() -> PathBuf {
    root().join("tests/repro.rs")
}

/// Runs git in the workspace with the user's and the system's configuration
/// ignored.
fn git(args: &[&str]) -> Output {
    Command::new("git")
        .args(args)
        .current_dir(root())
        .env("GIT_CONFIG_GLOBAL", "/dev/null")
        .env("GIT_CONFIG_NOSYSTEM", "1")
        .output()
        .expect("git runs")
}

/// What happened when `tests/repro.rs` ran on one commit.
#[derive(Debug, PartialEq)]
enum Run {
    /// It built and every test in it passed.
    Passed,
    /// It built, and at least one test failed.
    Failed,
    /// It didn't build, or it built and stopped without a result.
    Broken(String),
}

/// Exports `commit`, adds `tests/repro.rs` to it and runs that file there.
fn run_repro_at(commit: &str, folder: &str) -> Run {
    let source = fs::read_to_string(repro()).unwrap_or_else(|_| {
        panic!(
            "tests/repro.rs is missing: write your reproduction in it. If you're in \
             the middle of a bisect, run `git bisect reset` first"
        )
    });
    let base = Path::new(env!("CARGO_TARGET_TMPDIR")).join("bisect-ends");
    let tree = base.join(folder);
    let _ = fs::remove_dir_all(&tree);
    fs::create_dir_all(&tree).expect("a folder for the export");

    let archive = git(&["archive", "--format=tar", commit]);
    assert!(
        archive.status.success(),
        "git archive {commit} failed: {}",
        String::from_utf8_lossy(&archive.stderr)
    );
    let mut tar = Command::new("tar")
        .arg("-xf")
        .arg("-")
        .current_dir(&tree)
        .stdin(Stdio::piped())
        .spawn()
        .expect("tar runs");
    tar.stdin
        .take()
        .expect("tar's input")
        .write_all(&archive.stdout)
        .expect("the archive goes to tar");
    assert!(tar.wait().expect("tar finishes").success(), "tar failed");
    fs::create_dir_all(tree.join("tests")).expect("a tests folder");
    fs::write(tree.join("tests/repro.rs"), source).expect("tests/repro.rs copied");

    // The build output stays between runs, beside the export, so a second
    // run only builds your test again.
    let target = base.join(format!("{folder}-target"));
    let cargo = |args: &[&str]| {
        Command::new(std::env::var("CARGO").unwrap_or_else(|_| "cargo".to_string()))
            .args(args)
            .args(["--offline", "--test", "repro", "--color", "never"])
            .current_dir(&tree)
            .env("CARGO_TARGET_DIR", &target)
            .env_remove("CARGO_BUILD_TARGET_DIR")
            .env_remove("RUSTFLAGS")
            .env_remove("CARGO_ENCODED_RUSTFLAGS")
            .output()
            .expect("cargo runs")
    };
    let built = cargo(&["test", "--no-run"]);
    let result = if !built.status.success() {
        Run::Broken(format!(
            "it doesn't build there:\n{}",
            tail(&String::from_utf8_lossy(&built.stderr))
        ))
    } else {
        let ran = cargo(&["test"]);
        let stdout = String::from_utf8_lossy(&ran.stdout);
        if ran.status.success() && stdout.contains("test result: ok") {
            Run::Passed
        } else if stdout.contains("test result: FAILED") {
            Run::Failed
        } else {
            Run::Broken(format!(
                "it stopped without a result there:\n{}{}",
                tail(&stdout),
                tail(&String::from_utf8_lossy(&ran.stderr))
            ))
        }
    };
    let _ = fs::remove_dir_all(&tree);
    result
}

/// The last lines of some output, which is where cargo puts the reason.
fn tail(text: &str) -> String {
    let lines: Vec<&str> = text.lines().collect();
    let start = lines.len().saturating_sub(25);
    lines[start..].join("\n") + "\n"
}

#[test]
fn repro_has_a_test_in_it() {
    let source = fs::read_to_string(repro()).unwrap_or_default();
    assert!(
        source.contains("#[test]"),
        "tests/repro.rs needs at least one #[test] that reproduces the report in ISSUE.md. \
         If you've committed it and you're in the middle of a bisect, run `git bisect reset` first"
    );
}

#[test]
fn repro_passes_on_v0_4_0() {
    match run_repro_at(GOOD, "good") {
        Run::Passed => {}
        Run::Failed => panic!(
            "tests/repro.rs fails on v0.4.0, where the reporter's totals were right. \
             It should fail only on what changed since: check what it expects"
        ),
        Run::Broken(why) => panic!(
            "tests/repro.rs has to build and run on v0.4.0 too, using only what the crates \
             had then, but {why}"
        ),
    }
}

#[test]
fn repro_fails_on_main_as_you_found_it() {
    match run_repro_at(BAD, "bad") {
        Run::Failed => {}
        Run::Passed => panic!(
            "tests/repro.rs passes on main as you found it, so it doesn't reproduce the \
             report yet: it should fail there"
        ),
        Run::Broken(why) => {
            panic!("tests/repro.rs should build on main and fail with a failed test, but {why}")
        }
    }
}
