//! A history the maintainers will merge: your branch is checked out, `main`
//! is where they left it and is part of your branch's history, there are no
//! merge commits between them, the commits are PR #152's own, moved rather
//! than made again, and everything is committed.
//!
//! These tests run git in the workspace and read only what is the same for
//! everyone: branch names, the history's own commits, and authors. Who did
//! the rebase, and when, makes no difference.

use std::path::{Path, PathBuf};
use std::process::{Command, Output};

/// The pull request's branch.
const BRANCH: &str = "decimal-total";

/// Where `main` was when you started. The history is replayed from patches,
/// so this is the same on every machine.
const MAIN: &str = "686aca84bc52fda53ed214e3295afbff88890a16";

/// Who wrote PR #152's commits: you, as you are on this project.
const AUTHOR: &str = "Jo Fairley <jfairley@example.org>";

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

/// git's output, or a failed test that says what git said.
fn git_text(args: &[&str]) -> String {
    let out = git(args);
    assert!(
        out.status.success(),
        "`git {}` failed: {}",
        args.join(" "),
        String::from_utf8_lossy(&out.stderr).trim()
    );
    String::from_utf8_lossy(&out.stdout).trim_end().to_string()
}

/// What a rebase, merge or cherry-pick that hasn't finished leaves in `.git`.
fn unfinished() -> Option<&'static str> {
    let git_dir = PathBuf::from(git_text(&["rev-parse", "--absolute-git-dir"]));
    [
        ("rebase-merge", "a rebase"),
        ("rebase-apply", "a rebase"),
        ("MERGE_HEAD", "a merge"),
        ("CHERRY_PICK_HEAD", "a cherry-pick"),
    ]
    .into_iter()
    .find(|(file, _)| git_dir.join(file).exists())
    .map(|(_, what)| what)
}

#[test]
fn no_rebase_or_merge_is_half_done() {
    if let Some(what) = unfinished() {
        panic!(
            "{what} is still in progress. Finish it (`git rebase --continue` once the \
             conflicts are resolved and added), or go back to where you started with \
             `git rebase --abort`"
        );
    }
}

#[test]
fn your_branch_is_checked_out() {
    let out = git(&["symbolic-ref", "--short", "-q", "HEAD"]);
    let name = String::from_utf8_lossy(&out.stdout).trim().to_string();
    if !out.status.success() || name.is_empty() {
        let at = git_text(&["log", "-1", "--format=%h %s"]);
        panic!(
            "HEAD is detached, at {at}, rather than on a branch. If a rebase is under way, \
             finish it; otherwise `git switch {BRANCH}`"
        );
    }
    assert!(
        name == BRANCH,
        "you're on {name}, and the pull request's branch is {BRANCH}: the maintainers \
         merge that one. `git switch {BRANCH}`, or, if your work is on {name}, move \
         {BRANCH} to it with `git branch -f {BRANCH} {name}` and switch to it"
    );
}

#[test]
fn main_is_where_the_maintainers_left_it() {
    let out = git(&["rev-parse", "--verify", "-q", "main^{commit}"]);
    assert!(
        out.status.success(),
        "there's no branch called main any more. Put it back where it was with \
         `git branch main {}`",
        &MAIN[..7]
    );
    let now = String::from_utf8_lossy(&out.stdout).trim().to_string();
    assert!(
        now == MAIN,
        "main has moved: it was {} (core: Test a timesheet with no newline at the end \
         (#158)) and it's now {}. main is the maintainers' branch, and your work belongs \
         on {BRANCH}: if you rebased or committed on main by mistake, switch to {BRANCH} \
         and put main back with `git branch -f main {}`. `git reflog main` shows where \
         it has been",
        &MAIN[..7],
        &now[..7],
        &MAIN[..7]
    );
}

#[test]
fn main_is_part_of_your_branch() {
    let out = git(&["merge-base", "--is-ancestor", "main", "HEAD"]);
    assert!(
        out.status.success(),
        "main isn't part of your branch's history yet, so the branch is still out of \
         date: rebase it onto main with `git rebase main`"
    );
}

#[test]
fn there_are_no_merge_commits_on_your_branch() {
    let merges = git_text(&["log", "--merges", "--format=%h %s", "main..HEAD"]);
    assert!(
        merges.is_empty(),
        "your branch has merge commits on it, and CONTRIBUTING.md asks for a linear \
         history (rebase, don't merge):\n{merges}\n\
         `git rebase main` replays your own commits on top of main and leaves the merge \
         out, though you'll resolve the conflicts again as it goes. `git reflog` shows \
         where the branch was before the merge, if you'd rather start from there"
    );
}

#[test]
fn the_commits_are_pr_152_s_own() {
    let log = git_text(&[
        "log",
        "--no-merges",
        "--format=%h %an <%ae> %s",
        "main..HEAD",
    ]);
    assert!(
        !log.is_empty(),
        "there are no commits on your branch that aren't on main (`git log main..HEAD` \
         is empty), so PR #152 has nothing left in it"
    );
    let strangers: Vec<&str> = log
        .lines()
        .filter(|line| {
            !line
                .split_once(' ')
                .is_some_and(|(_, rest)| rest.starts_with(AUTHOR))
        })
        .collect();
    assert!(
        strangers.is_empty(),
        "every commit of PR #152 was written by {AUTHOR}, and a rebase keeps each \
         commit's author (it only makes you the committer). These have another author, so \
         they were made afresh rather than moved:\n{}\n\
         A plain `git commit` after `git reset`, `git merge --squash` or copying the \
         files takes the name in your git configuration. Move the branch's own commits instead \
         (`git rebase main`, and `git rebase -i` to squash), and fold any commit of your \
         own into the one it belongs to; `git reflog` finds where the branch was",
        strangers.join("\n")
    );
}

#[test]
fn everything_is_committed() {
    let status = git_text(&["status", "--porcelain", "--untracked-files=normal"]);
    assert!(
        status.is_empty(),
        "the working tree isn't clean, and a pull request is what's committed, nothing \
         else. Commit these, or remove them if they shouldn't be in the project (`rm` a \
         stray file, or `git clean -n` to see what `git clean -f` would delete):\n{status}\n\
         (The challenge's own test files and target/ are ignored, so they never show here.)"
    );
}
