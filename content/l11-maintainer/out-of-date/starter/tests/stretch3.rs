//! The branch, tidied: the two fix-up commits squashed into the commits they
//! fix (what they did kept, the commits gone), and every commit left with a
//! subject line in the form CONTRIBUTING.md gives. One commit or several are
//! fine.
//!
//! These tests read `git log main..HEAD` and the commits themselves.

use std::path::{Path, PathBuf};
use std::process::{Command, Output, Stdio};

/// The pull request's branch.
const BRANCH: &str = "decimal-total";

/// Where `main` was when you started.
const MAIN: &str = "686aca84bc52fda53ed214e3295afbff88890a16";

/// Who wrote PR #152's commits.
const AUTHOR: &str = "Jo Fairley <jfairley@example.org>";

/// The two fix-ups, by subject and by `git patch-id --stable`: what a commit
/// changes, whatever its message says, so a reworded fix-up is still found.
const FIX_UPS: [(&str, &str); 2] = [
    ("fix typo", "f3ae90d18992ece192c9ae78bdae0245c7189b1e"),
    (
        "address review comments",
        "6b390334cb232547062c7b716b3c7ed1a6c82172",
    ),
];

/// The rule, as CONTRIBUTING.md has it.
const RULE: &str = "CONTRIBUTING.md asks for a subject of the form `area: What the commit \
                    does (#57)`: the area is core, report, cli, docs or ci; the summary \
                    starts with a capital letter and a verb in the imperative, has no full \
                    stop, and keeps the whole line within 72 characters; the number goes at \
                    the end. Every commit here is part of PR #152, so each ends with (#152)";

const AREAS: [&str; 5] = ["core", "report", "cli", "docs", "ci"];

/// Instructions that end as a past tense, an `-ing` or a third person does,
/// which the check would otherwise refuse.
const IMPERATIVES: &[&str] = &[
    // -ed
    "bed", "bleed", "breed", "embed", "exceed", "feed", "heed", "imbed", "need", "proceed",
    "reseed", "seed", "shed", "shred", "speed", "succeed", "unembed", "wed", "weed",
    // -ing
    "bring", "cling", "ding", "fling", "ping", "ring", "sing", "sling", "spring", "sting", "string",
    "swing", "unstring", "wing", "wring",
    // -s, but not -ss or -us, which the check already allows
    "alias", "bias", "canvas", "gas", "unalias",
];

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

/// Fails the test, with a pointer to the one that says why, while a rebase
/// or merge is unfinished: until then HEAD is part way through the branch.
fn require_finished() {
    if unfinished().is_some() {
        panic!("finish the rebase first (see no_rebase_or_merge_is_half_done)");
    }
}

/// Fails the test, with a pointer to the one that says why, unless the
/// rebase is finished, the branch is checked out and `main` hasn't moved:
/// until then, `main..HEAD` isn't the pull request.
fn require_in_place() {
    require_finished();
    let head = git(&["symbolic-ref", "--short", "-q", "HEAD"]);
    let main = git_text(&["rev-parse", "main"]);
    if String::from_utf8_lossy(&head.stdout).trim() != BRANCH || main != MAIN {
        panic!(
            "this can't be judged until {BRANCH} is checked out and main is where you \
             found it (see your_branch_is_still_on_top_of_main)"
        );
    }
}

/// The commits on your branch that aren't on `main`, oldest first: hash,
/// author and subject. Merge commits are left out (another test finds them).
fn branch_commits() -> Vec<(String, String, String)> {
    require_in_place();
    let log = git_text(&[
        "log",
        "--reverse",
        "--no-merges",
        "--format=%H%x00%an <%ae>%x00%s",
        "main..HEAD",
    ]);
    log.lines()
        .map(|line| {
            let mut parts = line.splitn(3, '\0').map(str::to_string);
            let mut next = || parts.next().unwrap_or_default();
            (next(), next(), next())
        })
        .collect()
}

/// `git patch-id --stable` of one commit.
fn patch_id(commit: &str) -> String {
    let diff = git(&["diff-tree", "-p", "--no-color", commit]);
    let mut child = Command::new("git")
        .args(["patch-id", "--stable"])
        .current_dir(root())
        .env("GIT_CONFIG_GLOBAL", "/dev/null")
        .env("GIT_CONFIG_NOSYSTEM", "1")
        .env("GIT_OPTIONAL_LOCKS", "0")
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .spawn()
        .expect("git patch-id runs");
    std::io::Write::write_all(&mut child.stdin.take().expect("its input"), &diff.stdout)
        .expect("the diff goes to git patch-id");
    let out = child.wait_with_output().expect("git patch-id finishes");
    String::from_utf8_lossy(&out.stdout)
        .split_whitespace()
        .next()
        .unwrap_or_default()
        .to_string()
}

/// What's wrong with a subject line, if anything.
fn subject_problem(subject: &str) -> Option<String> {
    let Some((area, summary)) = subject.split_once(": ") else {
        return Some("it doesn't start with an area and a colon, as in `cli: `".to_string());
    };
    if !AREAS.contains(&area) {
        return Some(format!(
            "`{area}` isn't one of the areas: core, report, cli, docs or ci"
        ));
    }
    if subject.chars().count() > 72 {
        return Some(format!(
            "it's {} characters long, over 72",
            subject.chars().count()
        ));
    }
    if summary.ends_with('.') {
        return Some("it ends with a full stop".to_string());
    }
    if !summary.starts_with(|c: char| c.is_ascii_uppercase()) {
        return Some("the summary doesn't start with a capital letter".to_string());
    }
    let verb = summary.split_whitespace().next().unwrap_or_default();
    let lower = verb.to_ascii_lowercase();
    let looks_past_or_third_person = lower.ends_with("ed")
        || lower.ends_with("ing")
        || (lower.ends_with('s') && !lower.ends_with("ss") && !lower.ends_with("us"));
    if looks_past_or_third_person && !IMPERATIVES.contains(&lower.as_str()) {
        return Some(format!(
            "`{verb}` looks like it isn't the imperative (the check goes by the word's \
             ending, `-ed`, `-ing` or `-s`, so if `{verb}` is an instruction, choose \
             another verb): write it as an instruction, `Add` rather than `Added`, `Adds` \
             or `Adding`"
        ));
    }
    if !summary.ends_with(" (#152)") {
        return Some("it doesn't end with ` (#152)`".to_string());
    }
    None
}

#[test]
fn no_rebase_or_merge_is_half_done() {
    if let Some(what) = unfinished() {
        panic!(
            "{what} is still in progress. If `git rebase -i` stopped for you to edit or \
             reword a commit, do that and run `git rebase --continue`; `git rebase --abort` \
             goes back to where the branch was before it started"
        );
    }
}

#[test]
fn your_branch_is_still_on_top_of_main() {
    require_finished();
    let head = git(&["symbolic-ref", "--short", "-q", "HEAD"]);
    let name = String::from_utf8_lossy(&head.stdout).trim().to_string();
    assert!(
        name == BRANCH,
        "HEAD isn't {BRANCH} any more (it's {}): the tidying belongs on the pull \
         request's branch. `git switch {BRANCH}`, or move it to your work with \
         `git branch -f {BRANCH} <where your work is>`",
        if name.is_empty() {
            "detached"
        } else {
            name.as_str()
        }
    );
    let main = git_text(&["rev-parse", "main"]);
    assert!(
        main == MAIN,
        "main has moved from {} to {}: put it back with `git branch -f main {}` (from \
         your branch)",
        &MAIN[..7],
        &main[..7.min(main.len())],
        &MAIN[..7]
    );
    assert!(
        git(&["merge-base", "--is-ancestor", "main", "HEAD"])
            .status
            .success(),
        "main is no longer part of your branch's history. Did `git rebase -i` start \
         from somewhere other than main? `git reflog` shows where the branch was"
    );
    let merges = git_text(&["log", "--merges", "--format=%h %s", "main..HEAD"]);
    assert!(
        merges.is_empty(),
        "there are merge commits on the branch again:\n{merges}"
    );
}

#[test]
fn the_fix_up_commits_are_squashed() {
    let commits = branch_commits();
    assert!(
        !commits.is_empty(),
        "there are no commits on your branch that aren't on main"
    );
    let mut left = Vec::new();
    for (hash, _, subject) in &commits {
        let short = &hash[..7];
        if ["fixup! ", "squash! ", "amend! "]
            .iter()
            .any(|prefix| subject.starts_with(prefix))
        {
            left.push(format!(
                "{short} {subject}: a fix-up waiting to be squashed. \
                 `git rebase -i --autosquash main` squashes it into the commit it names"
            ));
            continue;
        }
        let id = patch_id(hash);
        if let Some((name, _)) = FIX_UPS
            .iter()
            .find(|(name, fix_up)| subject == name || id == *fix_up)
        {
            left.push(format!(
                "{short} {subject}: this is the \"{name}\" commit, still a commit of its own"
            ));
        }
    }
    assert!(
        left.is_empty(),
        "squash each fix-up into the commit it fixes, so that it isn't a commit on main \
         of its own (giving it a new message isn't enough):\n{}",
        left.join("\n")
    );
}

#[test]
fn what_the_fix_ups_did_is_kept() {
    assert!(
        !branch_commits().is_empty(),
        "there are no commits on your branch that aren't on main, so nothing of PR #152 \
         is left to check: `git reflog` finds the branch as it was"
    );
    let tests = git_text(&["show", "HEAD:tests/cli.rs"]);
    assert!(
        tests.contains("The figure an invoice needs") && !tests.contains("invocie"),
        "the typo in tests/cli.rs is back, so the \"fix typo\" commit was dropped rather \
         than squashed: use `fixup` (or `squash`) for it, not `drop`. `git reflog` \
         finds the branch as it was"
    );
    let readme = git_text(&["show", "HEAD:README.md"]);
    assert!(
        readme.contains("$ hourline total samples/november.hours"),
        "the README has lost the example the review asked for, so the \"address review \
         comments\" commit was dropped rather than squashed: use `fixup` (or `squash`) \
         for it, not `drop`. `git reflog` finds the branch as it was"
    );
}

#[test]
fn every_subject_is_in_the_project_s_form() {
    let wrong: Vec<String> = branch_commits()
        .iter()
        .filter_map(|(hash, _, subject)| {
            subject_problem(subject).map(|why| format!("{} \"{subject}\": {why}", &hash[..7]))
        })
        .collect();
    assert!(
        wrong.is_empty(),
        "{RULE}.\n\nThese subjects don't follow it:\n{}",
        wrong.join("\n")
    );
}

#[test]
fn every_commit_is_still_pr_152_s() {
    let strangers: Vec<String> = branch_commits()
        .iter()
        .filter(|(_, author, _)| author != AUTHOR)
        .map(|(hash, author, subject)| format!("{} {subject} (by {author})", &hash[..7]))
        .collect();
    assert!(
        strangers.is_empty(),
        "squashing, rewording and reordering with `git rebase -i` keep each commit's \
         author, {AUTHOR}; these have another, so they were made afresh (with `git \
         reset --soft` or `git merge --squash`, say):\n{}\n\
         Squash with `git rebase -i` instead; `git reflog` finds the branch as it was",
        strangers.join("\n")
    );
}
