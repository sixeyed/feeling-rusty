//! Both changes to `hourline total` survive bringing `main` in: your decimal
//! hours from PR #152, and #156's project and tag, on one line in the order
//! the pull request's description gives. The changelog keeps every entry,
//! and nothing is left half done.

use std::fs;
use std::path::Path;
use std::process::{Command, Output};

use hourline_cli::{run, CliError, Io};

/// Four entries on three days, in two weeks.
const SHEET: &str = "\
2026-11-02 Mon
09:00-10:20  acme/website  Header        #design
40m          internal      Planning
2026-11-03 Tue
1h30m        acme/app      Checkout
2026-11-10 Tue
1h           acme/website  Footer        #design
";

/// Runs `hourline` with `args` on `SHEET`, as if today were Thursday
/// 12 November 2026.
fn hourline(args: &[&str]) -> String {
    let mut stdin = SHEET.as_bytes();
    let mut stdout = Vec::new();
    let mut io = Io {
        stdin: &mut stdin,
        stdout: &mut stdout,
        today: "2026-11-12".parse().expect("a date"),
    };
    let result: Result<(), CliError> = run(args, &mut io);
    result.unwrap_or_else(|error| panic!("`hourline {}` failed: {error}", args.join(" ")));
    String::from_utf8(stdout).expect("UTF-8 output")
}

/// The output, with a check that it is one line.
fn one_line(args: &[&str]) -> String {
    let output = hourline(args);
    assert_eq!(
        output.lines().count(),
        1,
        "`hourline {}` should print one line, and printed:\n{output}\
         Two lines usually mean both sides of a conflict were kept: the function \
         has to be one version that does both things",
        args.join(" ")
    );
    output
}

fn root() -> &'static Path {
    Path::new(env!("CARGO_MANIFEST_DIR"))
}

/// Runs git in the workspace with your and the system's git configuration
/// ignored, and without the optional lock `git status` takes, so a check
/// never holds up a git command of yours.
fn git(args: &[&str]) -> Output {
    Command::new("git")
        .args(args)
        .current_dir(root())
        .env("GIT_CONFIG_GLOBAL", "/dev/null")
        .env("GIT_CONFIG_NOSYSTEM", "1")
        .env("GIT_OPTIONAL_LOCKS", "0")
        .output()
        .expect("git runs")
}

/// A note for a failure message when what's checked out isn't the pull
/// request's branch, since these tests read whatever is checked out.
fn whereabouts() -> String {
    let git_dir = git(&["rev-parse", "--absolute-git-dir"]);
    let git_dir = String::from_utf8_lossy(&git_dir.stdout).trim().to_string();
    if ["rebase-merge", "rebase-apply"]
        .iter()
        .any(|file| Path::new(&git_dir).join(file).exists())
    {
        return String::new();
    }
    let head = git(&["symbolic-ref", "--short", "-q", "HEAD"]);
    let branch = String::from_utf8_lossy(&head.stdout).trim().to_string();
    if branch == "decimal-total" {
        return String::new();
    }
    format!(
        "\n\n(HEAD is {}, not decimal-total, the pull request's branch, and these tests \
         read the files checked out: `git switch decimal-total` first.)",
        if branch.is_empty() {
            "detached".to_string()
        } else {
            format!("on {branch}")
        }
    )
}

/// The `## [Unreleased]` part of the changelog, up to the first release.
fn unreleased() -> String {
    let changelog = fs::read_to_string(root().join("CHANGELOG.md")).expect("CHANGELOG.md");
    let start = changelog
        .find("## [Unreleased]")
        .expect("CHANGELOG.md still has its `## [Unreleased]` heading");
    let rest = &changelog[start + "## [Unreleased]".len()..];
    let end = rest.find("\n## [").unwrap_or(rest.len());
    rest[..end].to_string()
}

#[test]
fn total_gives_the_time_in_decimal_hours_too() {
    let output = one_line(&["total", "-"]);
    assert!(
        output.starts_with("4h 30m (4.50 hours)"),
        "PR #152's change is missing: `hourline total` should start with the time and \
         then the decimal hours in brackets, `4h 30m (4.50 hours)`, but printed:\n{output}{}",
        whereabouts()
    );
}

#[test]
fn total_still_says_which_project_and_tag_it_is_for() {
    let output = one_line(&["total", "--project", "acme", "-"]);
    assert!(
        output.trim_end().ends_with(" for acme"),
        "#156's change from main is missing: `hourline total --project acme` should end \
         with ` for acme`, but printed:\n{output}{}",
        whereabouts()
    );
    let output = one_line(&["total", "--tag", "design", "-"]);
    assert!(
        output.trim_end().ends_with(" tagged #design"),
        "#156's change from main is missing: `hourline total --tag design` should end \
         with ` tagged #design`, but printed:\n{output}{}",
        whereabouts()
    );
}

#[test]
fn the_hours_come_straight_after_the_time() {
    assert_eq!(
        one_line(&["total", "--project", "acme", "-"]),
        "3h 50m (3.83 hours) for acme\n",
        "the decimal hours come straight after the time, before what the total is for{}",
        whereabouts()
    );
    assert_eq!(
        one_line(&["total", "--tag", "#design", "-"]),
        "2h 20m (2.33 hours) tagged #design\n",
        "the decimal hours come straight after the time, before what the total is for{}",
        whereabouts()
    );
}

#[test]
fn every_part_of_the_line_is_there_at_once() {
    assert_eq!(
        one_line(&[
            "total",
            "--project",
            "acme",
            "--tag",
            "design",
            "--last-week",
            "-"
        ]),
        "1h 20m (1.33 hours) for acme tagged #design from Mon 2 Nov 2026 to Sun 8 Nov 2026\n",
        "the time, the decimal hours, the project, the tag and the dates, in that order{}",
        whereabouts()
    );
}

#[test]
fn the_changelog_keeps_every_entry_under_one_heading_each() {
    let unreleased = unreleased();
    for (number, whose) in [
        ("#152", "yours"),
        ("#156", "main's"),
        ("#157", "main's"),
        ("#121", "main's"),
    ] {
        assert!(
            unreleased.contains(&format!("({number}).")),
            "the changelog's Unreleased section has lost the bullet ending ({number}), \
             which is {whose}: keep every bullet from both sides{}",
            whereabouts()
        );
    }
    let mut headings: Vec<&str> = unreleased
        .lines()
        .filter(|line| line.starts_with("### "))
        .collect();
    let count = headings.len();
    headings.sort_unstable();
    headings.dedup();
    assert_eq!(
        headings.len(),
        count,
        "the changelog's Unreleased section has a `###` heading twice: put the bullets \
         from both sides under one `### Added`, as Keep a Changelog has it:\n{unreleased}"
    );
    let added = unreleased
        .split("\n### ")
        .find(|part| part.starts_with("Added"))
        .unwrap_or_default();
    assert!(
        added.contains("(#152).") && added.contains("(#156)."),
        "both `hourline total` bullets, (#152) and (#156), belong under `### Added`:\n{unreleased}"
    );
}

#[test]
fn nothing_is_left_half_done() {
    let out = git(&["rev-parse", "--absolute-git-dir"]);
    assert!(
        out.status.success(),
        "git can't find the repository: {}",
        String::from_utf8_lossy(&out.stderr)
    );
    let git_dir = String::from_utf8_lossy(&out.stdout).trim().to_string();
    for (file, what, finish) in [
        ("rebase-merge", "a rebase", "git rebase --continue"),
        ("rebase-apply", "a rebase", "git rebase --continue"),
        ("MERGE_HEAD", "a merge", "git commit"),
        (
            "CHERRY_PICK_HEAD",
            "a cherry-pick",
            "git cherry-pick --continue",
        ),
    ] {
        assert!(
            !Path::new(&git_dir).join(file).exists(),
            "{what} is still in progress (`git status` says so). Resolve what's left, \
             `git add` it, and finish with `{finish}`; or go back to where you started \
             with `{}`",
            finish
                .replace("--continue", "--abort")
                .replace("git commit", "git merge --abort")
        );
    }
    let files = git(&["ls-files", "-z"]);
    let mut marked = Vec::new();
    for name in String::from_utf8_lossy(&files.stdout).split('\0') {
        let Ok(text) = fs::read_to_string(root().join(name)) else {
            continue;
        };
        for (number, line) in text.lines().enumerate() {
            if line.starts_with("<<<<<<< ")
                || line.starts_with(">>>>>>> ")
                || line.starts_with("||||||| ")
                || line == "======="
            {
                marked.push(format!("{name}:{}: {line}", number + 1));
            }
        }
    }
    assert!(
        marked.is_empty(),
        "conflict markers are still in the files: edit each conflict down to the one \
         version you want, and delete the marker lines:\n{}",
        marked.join("\n")
    );
}
