//! What the stage tests share: running the command, reading the project's
//! files, and reading the CI workflow as text.

// Each stage's test file uses some of these and not others.
#![allow(dead_code)]

use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;

use hourline_cli::{run, CliError, Io};

/// The root of the workspace.
pub fn root() -> &'static Path {
    Path::new(env!("CARGO_MANIFEST_DIR"))
}

/// A file in the workspace, by its path from the root.
pub fn project_file(name: &str) -> String {
    let path = root().join(name);
    fs::read_to_string(&path)
        .unwrap_or_else(|error| panic!("could not read {}: {error}", path.display()))
}

/// `text` with every space, tab and line break taken out, so that a
/// comparison doesn't depend on how it was laid out.
pub fn squashed(text: &str) -> String {
    text.split_whitespace().collect()
}

/// Runs the command with `args` on `stdin`, as if today were Thursday
/// 12 November 2026.
pub fn hourline(args: &[&str], stdin: &str) -> (Result<(), CliError>, String) {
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

/// What the command prints for `args` on `stdin`; it must succeed.
pub fn output(args: &[&str], stdin: &str) -> String {
    let (result, output) = hourline(args, stdin);
    if let Err(error) = result {
        panic!("hourline {} failed: {error}", args.join(" "));
    }
    output
}

/// The workflow's lines, without comments and blank lines, each trimmed
/// and with runs of spaces made one.
fn workflow_lines() -> Vec<(usize, String)> {
    project_file(".github/workflows/ci.yml")
        .lines()
        .map(|line| {
            let indent = line.len() - line.trim_start().len();
            let code = match line.find(" #") {
                Some(at) => &line[..at],
                None => line,
            };
            (
                indent,
                code.split_whitespace().collect::<Vec<_>>().join(" "),
            )
        })
        .filter(|(_, line)| !line.is_empty() && !line.starts_with('#'))
        .collect()
}

/// Every job in `.github/workflows/ci.yml`, by its id, with its lines.
pub fn jobs() -> Vec<(String, Vec<String>)> {
    let mut jobs: Vec<(String, Vec<String>)> = Vec::new();
    let mut in_jobs = false;
    for (indent, line) in workflow_lines() {
        if indent == 0 {
            in_jobs = line == "jobs:";
        } else if in_jobs && indent == 2 && line.ends_with(':') {
            jobs.push((line.trim_end_matches(':').to_string(), Vec::new()));
        } else if let (true, Some((_, lines))) = (in_jobs, jobs.last_mut()) {
            lines.push(line);
        }
    }
    jobs
}

/// The lines of the job `id`, which must be in the workflow.
pub fn job(id: &str) -> Vec<String> {
    jobs()
        .into_iter()
        .find(|(name, _)| name == id)
        .map(|(_, lines)| lines)
        .unwrap_or_else(|| {
            panic!(
                "the workflow has no `{id}` job any more. CI's jobs are how the project \
                 knows a change is safe to merge: fix what a job finds, don't take the job out"
            )
        })
}

/// Checks that the job `id` still runs each of `commands`, and that nothing
/// in the workflow lets a job fail without failing the build.
pub fn assert_job_runs(id: &str, commands: &[&str]) {
    let lines = job(id);
    for command in commands {
        assert!(
            lines.iter().any(|line| line.ends_with(command)),
            "the `{id}` job no longer runs `{command}`. Leave the job's commands as they \
             are and fix what they find"
        );
    }
    for (_, line) in workflow_lines() {
        let key = line.trim_start_matches("- ");
        assert!(
            !key.starts_with("continue-on-error:") && !key.starts_with("if:"),
            "the workflow has `{line}`, which can let a failing job pass or skip it. \
             A maintainer wouldn't merge that: fix what the job finds instead"
        );
    }
    assert!(
        workflow_lines()
            .iter()
            .any(|(_, line)| line == "pull_request:"),
        "the workflow no longer runs on pull requests"
    );
}

/// Every `.rs` file under `dir`, however deep, leaving out `target/`.
pub fn rust_files(dir: &Path) -> Vec<PathBuf> {
    let mut files = Vec::new();
    let Ok(entries) = fs::read_dir(dir) else {
        return files;
    };
    for entry in entries.flatten() {
        let path = entry.path();
        if path.is_dir() {
            if path.file_name().is_some_and(|name| name != "target") {
                files.extend(rust_files(&path));
            }
        } else if path.extension().is_some_and(|extension| extension == "rs") {
            files.push(path);
        }
    }
    files
}

/// The project's own Rust files: the root's `src/` and everything under
/// `crates/`, tests included. The stage tests in the root's `tests/` are
/// left out.
pub fn project_sources() -> Vec<PathBuf> {
    let mut files = rust_files(&root().join("src"));
    files.extend(rust_files(&root().join("crates")));
    files
}

/// The four manifests.
pub const MANIFESTS: [&str; 4] = [
    "Cargo.toml",
    "crates/hourline-core/Cargo.toml",
    "crates/hourline-report/Cargo.toml",
    "crates/hourline-cli/Cargo.toml",
];

/// The folders where a configuration file for cargo, clippy or rustfmt
/// would apply to the project.
fn config_folders() -> Vec<PathBuf> {
    let mut folders = vec![root().to_path_buf(), root().join("src")];
    for member in ["hourline-core", "hourline-report", "hourline-cli"] {
        folders.push(root().join("crates").join(member));
        folders.push(root().join("crates").join(member).join("src"));
    }
    folders.push(root().join("crates"));
    folders
}

/// Checks that no lint is turned off: in the code, in a manifest, or in a
/// configuration file clippy or cargo would read.
pub fn assert_no_lint_switched_off() {
    for path in project_sources() {
        let code = squashed(&fs::read_to_string(&path).unwrap_or_default());
        for silencer in [
            "allow(clippy",
            "expect(clippy",
            "allow(warnings",
            "allow(unused",
            "clippy::msrv",
            "cfg(clippy",
            "cfg(not(clippy",
            "cfg_attr(clippy",
            "allow(rustdoc",
            "allow(dead_code",
        ] {
            assert!(
                !code.contains(silencer),
                "CONTRIBUTING.md: fix clippy's warnings rather than switching them off, \
                 but {} has `{silencer}`",
                path.strip_prefix(root()).unwrap_or(&path).display()
            );
        }
    }
    for manifest in MANIFESTS {
        let text = squashed(&project_file(manifest));
        assert!(
            !text.contains("=\"allow\"") && !text.contains("level=\"allow\""),
            "CONTRIBUTING.md: fix clippy's warnings rather than allowing them in {manifest}"
        );
    }
    for folder in config_folders() {
        for name in ["clippy.toml", ".clippy.toml", ".cargo"] {
            assert!(
                !folder.join(name).exists(),
                "{} changes how clippy or cargo runs; the project doesn't have one",
                folder
                    .join(name)
                    .strip_prefix(root())
                    .unwrap_or(&folder.join(name))
                    .display()
            );
        }
    }
}

/// Runs cargo in the workspace with `args`, offline, and gives back whether
/// it succeeded and everything it printed.
pub fn cargo(args: &[&str], env: &[(&str, &str)]) -> (bool, String) {
    let mut command = Command::new(env!("CARGO"));
    command
        .args(args)
        .arg("--offline")
        .current_dir(root())
        .env("CARGO_TERM_COLOR", "never");
    for (name, value) in env {
        command.env(name, value);
    }
    let result = command
        .output()
        .unwrap_or_else(|error| panic!("could not run cargo {}: {error}", args.join(" ")));
    let printed = format!(
        "{}{}",
        String::from_utf8_lossy(&result.stderr),
        String::from_utf8_lossy(&result.stdout)
    );
    (result.status.success(), printed)
}

/// The last `count` lines of `text`, for a failure message, each set off
/// with `| ` so that they read as cargo's output, not this test's.
pub fn last_lines(text: &str, count: usize) -> String {
    let lines: Vec<&str> = text.lines().collect();
    lines[lines.len().saturating_sub(count)..]
        .iter()
        .map(|line| format!("  | {line}"))
        .collect::<Vec<_>>()
        .join("\n")
}
