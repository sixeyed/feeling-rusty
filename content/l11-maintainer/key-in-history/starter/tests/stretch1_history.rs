//! The leaked key, gone from the repository: from every branch and tag,
//! from everything else git keeps (filter-branch's backups, the reflogs,
//! objects nothing points at any more), with every commit still there with
//! its author, date and message, and nothing before the key rewritten.
//!
//! These tests run git in the workspace and read only what is the same for
//! everyone: the history's own commits, their authors and author dates,
//! their subjects and the files in them. Who did the rewriting, and when,
//! makes no difference. They know the key by its first group, as
//! Tallowbook's message gives it, its length and a hash of it, so they
//! aren't a copy of it either.

use std::collections::{BTreeMap, BTreeSet};
use std::io::Write as _;
use std::path::{Path, PathBuf};
use std::process::{Command, Output, Stdio};

/// The start of the leaked key: `TLWB-` and its first group.
const LEAKED: &str = "TLWB-K7QM";

/// The whole key is 29 characters long, and this is its 64-bit FNV-1a hash:
/// enough to know it when they see it, without the key itself.
const KEY_LENGTH: usize = 29;
const KEY_HASH: u64 = 0x9769_f10d_f80c_7363;

/// 64-bit FNV-1a.
fn fnv1a(bytes: &[u8]) -> u64 {
    bytes.iter().fold(0xcbf2_9ce4_8422_2325, |hash, &byte| {
        (hash ^ u64::from(byte)).wrapping_mul(0x0100_0000_01b3)
    })
}

/// Whether `bytes` has the leaked key in it.
fn has_the_key(bytes: &[u8]) -> bool {
    bytes
        .windows(KEY_LENGTH)
        .any(|window| window.starts_with(LEAKED.as_bytes()) && fnv1a(window) == KEY_HASH)
}

/// The commits before the key came in. None of them ever held it, so a
/// rewrite that only changes what it must leaves them as they are.
const IMPORT: &str = "3f408ac299a418a4ab7116c6ab95142353e28f70";
const LAST_BEFORE_THE_KEY: &str = "374ffea408c8eaee3bb00bef03f8f242d85954d9";

/// The commits of `main`, oldest first: author, author date (seconds since
/// 1970) and subject. A rewrite keeps all three.
const MAIN: [(&str, i64, &str); 14] = [
    (
        "Nia Ashdown <nashdown@example.org>",
        1791218400,
        "Import hourline 0.4.0 from the old repository",
    ),
    (
        "Nia Ashdown <nashdown@example.org>",
        1791274320,
        "ci: Run the tests once the lint job has passed (#125)",
    ),
    (
        "Tom Birchwood <tbirchwood@example.org>",
        1791378180,
        "report: Loop over the text table's rows directly (#126)",
    ),
    (
        "Tom Birchwood <tbirchwood@example.org>",
        1791379260,
        "core: Read a tag's name with strip_prefix (#126)",
    ),
    (
        "Hal Carrow <hcarrow@example.org>",
        1791539220,
        "docs: Show a CSV report in the README (#82)",
    ),
    (
        "Freya Fenwick <ffenwick@example.org>",
        1792432320,
        "core: Start weeks on Monday (#121)",
    ),
    (
        "Lena Strand <lstrand@example.org>",
        1792580700,
        "docs: Say what hourline check's exit status means (#129)",
    ),
    (
        "Gil Quayle <gquayle@example.org>",
        1792658460,
        "docs: Say that rounding is per entry (#73)",
    ),
    (
        "Hal Carrow <hcarrow@example.org>",
        1793113800,
        "cli: Add hourline invoice, for Tallowbook imports (#172)",
    ),
    (
        "Piers Marlowe <pmarlowe@example.org>",
        1793269200,
        "core: Test a date line with the day's name in full (#173)",
    ),
    (
        "Lena Strand <lstrand@example.org>",
        1793637900,
        "docs: Show hourline invoice in the README (#174)",
    ),
    (
        "Gil Quayle <gquayle@example.org>",
        1794819900,
        "docs: Say which week --this-week means on a Sunday (#175)",
    ),
    (
        "Tom Birchwood <tbirchwood@example.org>",
        1795530600,
        "cli: Take the Tallowbook key out of the source (#176)",
    ),
    (
        "Freya Fenwick <ffenwick@example.org>",
        1796213700,
        "cli: Point to hourline help when an option is unknown (#177)",
    ),
];

/// Hal's draft, which forks from `main` after #172.
const DRAFT: &str = "invoice-rounding";
const DRAFT_COMMIT: (&str, i64, &str) = (
    "Hal Carrow <hcarrow@example.org>",
    1793359500,
    "cli: Round an invoice's time up to quarter hours (#179)",
);

/// The tag on #174, the commit people built the beta from.
const BETA: &str = "v0.5.0-beta.1";

fn root() -> &'static Path {
    Path::new(env!("CARGO_MANIFEST_DIR"))
}

/// git in the workspace, with your and the system's git configuration
/// ignored, and without the optional lock `git status` takes, so a check
/// never holds up a git command of yours.
fn git_command(args: &[&str]) -> Command {
    let mut command = Command::new("git");
    command
        .args(args)
        .current_dir(root())
        .env("GIT_CONFIG_GLOBAL", "/dev/null")
        .env("GIT_CONFIG_NOSYSTEM", "1")
        .env("GIT_OPTIONAL_LOCKS", "0");
    command
}

fn git(args: &[&str]) -> Output {
    git_command(args).output().expect("git runs")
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

/// Whether `name` is a commit, and which.
fn commit_of(name: &str) -> Option<String> {
    let out = git(&["rev-parse", "--verify", "-q", &format!("{name}^{{commit}}")]);
    out.status
        .success()
        .then(|| String::from_utf8_lossy(&out.stdout).trim().to_string())
}

/// What a rewrite that hasn't finished leaves behind.
fn unfinished() -> Option<&'static str> {
    let git_dir = PathBuf::from(git_text(&["rev-parse", "--absolute-git-dir"]));
    if root().join(".git-rewrite").exists() {
        return Some("a git filter-branch");
    }
    [
        ("rebase-merge", "a rebase"),
        ("rebase-apply", "a rebase"),
        ("MERGE_HEAD", "a merge"),
        ("CHERRY_PICK_HEAD", "a cherry-pick"),
        ("REVERT_HEAD", "a revert"),
    ]
    .into_iter()
    .find(|(file, _)| git_dir.join(file).exists())
    .map(|(_, what)| what)
}

/// Every blob in the repository's object store, reachable or not, that has
/// the leaked key in it. Only the key: a note that quotes its first group,
/// or a placeholder in its place, is fine.
fn blobs_with_the_key() -> BTreeSet<String> {
    let listing = git_text(&[
        "cat-file",
        "--batch-all-objects",
        "--batch-check=%(objectname) %(objecttype)",
    ]);
    let blobs: Vec<&str> = listing
        .lines()
        .filter_map(|line| line.strip_suffix(" blob"))
        .collect();
    let mut child = git_command(&["cat-file", "--batch"])
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .spawn()
        .expect("git cat-file runs");
    let mut stdin = child.stdin.take().expect("its input");
    let request = blobs.join("\n") + "\n";
    let writer = std::thread::spawn(move || stdin.write_all(request.as_bytes()));
    let out = child.wait_with_output().expect("git cat-file finishes");
    writer
        .join()
        .expect("the request was written")
        .expect("git cat-file takes the request");
    // Each blob comes back as "<name> blob <size>\n", its bytes, and "\n".
    let mut found = BTreeSet::new();
    let mut rest = &out.stdout[..];
    while let Some(end) = rest.iter().position(|&b| b == b'\n') {
        let header = String::from_utf8_lossy(&rest[..end]).to_string();
        let mut fields = header.split(' ');
        let (Some(name), Some(_), Some(size)) = (fields.next(), fields.next(), fields.next())
        else {
            break;
        };
        let size: usize = size.parse().unwrap_or(0);
        let body = &rest[end + 1..(end + 1 + size).min(rest.len())];
        if has_the_key(body) {
            found.insert(name.to_string());
        }
        rest = &rest[(end + 2 + size).min(rest.len())..];
    }
    found
}

/// The blobs reachable from `args` (as `git rev-list --objects` takes them),
/// with the path each was found at.
fn reachable(args: &[&str]) -> BTreeMap<String, String> {
    let mut command = vec!["rev-list", "--objects"];
    command.extend_from_slice(args);
    git_text(&command)
        .lines()
        .filter_map(|line| line.split_once(' '))
        .map(|(name, path)| (name.to_string(), path.to_string()))
        .collect()
}

/// The refs whose history holds one of `blobs`, by name.
fn refs_holding(blobs: &BTreeSet<String>, pattern: &str) -> Vec<String> {
    git_text(&["for-each-ref", "--format=%(refname)", pattern])
        .lines()
        .filter(|name| {
            let held = reachable(&[name]);
            blobs.iter().any(|blob| held.contains_key(blob))
        })
        .map(str::to_string)
        .collect()
}

/// The commits on a branch or tag that add the key or take it out.
fn commits_with_the_key() -> String {
    let pickaxe = format!("-S{LEAKED}");
    git_text(&[
        "log",
        "--branches",
        "--tags",
        "HEAD",
        "--format=%h %s",
        &pickaxe,
    ])
}

/// Author, author date and subject of every commit on `branch`, oldest
/// first.
fn commits_on(branch: &str) -> Vec<(String, i64, String)> {
    git_text(&[
        "log",
        "--reverse",
        "--format=%an <%ae>%x00%at%x00%s",
        branch,
    ])
    .lines()
    .map(|line| {
        let mut parts = line.splitn(3, '\0');
        let mut next = || parts.next().unwrap_or_default().to_string();
        let (author, date, subject) = (next(), next(), next());
        (author, date.parse().unwrap_or(0), subject)
    })
    .collect()
}

/// The commits of `expected` that `branch` no longer has, in order: each must
/// be there, by author, date and subject, in the order it was.
fn missing(branch: &str, expected: &[(&str, i64, &str)]) -> Vec<String> {
    let actual = commits_on(branch);
    let mut at = 0;
    let mut gone = Vec::new();
    for (author, date, subject) in expected {
        let found = actual[at..]
            .iter()
            .position(|(a, d, s)| a == author && d == date && s == subject);
        match found {
            Some(offset) => at += offset + 1,
            None => {
                let near = actual.iter().find(|(_, _, s)| s == subject);
                gone.push(match near {
                    Some((a, _, _)) if a != author => {
                        format!("\"{subject}\": its author is now {a}, not {author}")
                    }
                    Some((_, d, _)) if d != date => {
                        format!("\"{subject}\": its author date has changed (a rewrite keeps it)")
                    }
                    Some(_) => format!("\"{subject}\": it's out of order"),
                    None => format!("\"{subject}\" by {author}"),
                });
            }
        }
    }
    gone
}

/// Fails the test, pointing at the one that says why, while a rewrite is
/// unfinished.
fn require_finished() {
    if unfinished().is_some() {
        panic!("finish the rewrite first (see no_rewrite_is_half_done)");
    }
}

#[test]
fn no_rewrite_is_half_done() {
    match unfinished() {
        Some("a git filter-branch") => panic!(
            "there's a .git-rewrite folder in the workspace: a git filter-branch stopped part \
             way, or is still running. If it isn't running, remove the folder (`rm -rf \
             .git-rewrite`) and run it again; until you do, filter-branch refuses to start with \
             \".git-rewrite already exists, please remove it\""
        ),
        Some(what) => panic!(
            "{what} is still in progress, so HEAD is part way through the history. Finish it \
             (`git rebase --continue` once each stop is dealt with) or go back to where you \
             started with `git rebase --abort` (or `git merge --abort`, `git cherry-pick \
             --abort`)"
        ),
        None => {}
    }
}

#[test]
fn no_branch_or_tag_holds_the_key() {
    require_finished();
    let blobs = blobs_with_the_key();
    let visible = reachable(&["--branches", "--tags", "HEAD"]);
    let held: BTreeSet<String> = blobs
        .iter()
        .filter(|blob| visible.contains_key(*blob))
        .cloned()
        .collect();
    if held.is_empty() {
        return;
    }
    let paths: BTreeSet<&str> = held.iter().map(|blob| visible[blob].as_str()).collect();
    let mut refs = refs_holding(&held, "refs/heads/");
    refs.extend(refs_holding(&held, "refs/tags/"));
    let head = git(&["symbolic-ref", "-q", "HEAD"]);
    if !head.status.success() && reachable(&["HEAD"]).keys().any(|b| held.contains(b)) {
        refs.push(format!(
            "HEAD, which is detached at {}",
            git_text(&["log", "-1", "--format=%h %s", "HEAD"])
        ));
    }
    let names: Vec<String> = refs
        .iter()
        .map(|r| {
            r.trim_start_matches("refs/heads/")
                .trim_start_matches("refs/tags/")
                .to_string()
        })
        .collect();
    panic!(
        "the key is still in the history of {}, in {}. A commit that deletes it leaves every \
         older commit as it was, and anyone who clones or fetches gets those too, key and all: \
         each commit that has it must be rewritten, and every branch and tag moved to the \
         rewritten commits (filter-branch's `--tag-name-filter cat -- --all` does all of \
         them). These commits add or remove it:\n{}\n\
         `git log --all -p -S {LEAKED}` shows each of them, with the lines.",
        names.join(", "),
        paths.into_iter().collect::<Vec<_>>().join(" and "),
        commits_with_the_key()
    );
}

#[test]
fn nothing_else_in_the_repository_holds_it() {
    require_finished();
    let blobs = blobs_with_the_key();
    if blobs.is_empty() {
        return;
    }
    let visible = reachable(&["--branches", "--tags", "HEAD"]);
    if blobs.iter().any(|blob| visible.contains_key(blob)) {
        panic!("a branch or tag still has the key (see no_branch_or_tag_holds_the_key)");
    }
    let other_refs: Vec<String> = refs_holding(&blobs, "refs/")
        .into_iter()
        .filter(|r| !r.starts_with("refs/heads/") && !r.starts_with("refs/tags/"))
        .collect();
    if !other_refs.is_empty() {
        let backups = other_refs.iter().any(|r| r.starts_with("refs/original/"));
        panic!(
            "no branch or tag has the key now, but these refs still do:\n{}\n{}",
            other_refs.join("\n"),
            if backups {
                "refs/original/ is where git filter-branch keeps the branches and tags as they \
                 were, in case the rewrite went wrong. Once you've checked it didn't, delete \
                 them: `git for-each-ref --format=\"%(refname)\" refs/original/ | xargs -n 1 \
                 git update-ref -d`. A `git push --mirror` would send them."
            } else {
                "delete each one (`git update-ref -d <ref>`; `git stash clear` for refs/stash)."
            }
        );
    }
    let logged = reachable(&["--reflog"]);
    if blobs.iter().any(|blob| logged.contains_key(blob)) {
        panic!(
            "no ref has the key now, but the reflogs still list the old commits (`git reflog` \
             shows where HEAD has been, old commits included), so git keeps them. Expire the \
             reflogs: `git reflog expire --expire=now --all`"
        );
    }
    panic!(
        "nothing in the repository refers to the key any more, but {} of git's objects \
         still hold it: git keeps an object nothing refers to until a garbage collection \
         prunes it. `git gc --prune=now` does that now",
        blobs.len()
    );
}

#[test]
fn every_commit_is_still_there_with_its_author_date_and_message() {
    require_finished();
    assert!(
        commit_of("main").is_some(),
        "there's no branch called main any more"
    );
    let gone = missing("main", &MAIN);
    assert!(
        gone.is_empty(),
        "main has lost commits, or they've changed: the history is how the project finds out \
         why things are as they are, so a rewrite takes the key out and leaves the rest. \
         Squashing, dropping, a new repository or commits made afresh lose these:\n{}\n\
         `git reflog` (or refs/original/, after git filter-branch) finds the branch as it was",
        gone.join("\n")
    );
    assert!(
        commit_of(DRAFT).is_some(),
        "Hal's draft branch, {DRAFT}, is gone. It's still his work, so it stays, without the \
         key: `git reflog` finds where it was, or refs/original/refs/heads/{DRAFT} after git \
         filter-branch"
    );
    let mut draft: Vec<(&str, i64, &str)> = MAIN[..9].to_vec();
    draft.push(DRAFT_COMMIT);
    let gone = missing(DRAFT, &draft);
    assert!(
        gone.is_empty(),
        "{DRAFT} has lost commits, or they've changed:\n{}",
        gone.join("\n")
    );
    for (subject, file, what) in [
        (
            MAIN[8].2,
            "crates/hourline-cli/src/config.rs",
            "ACCOUNT_KEY",
        ),
        (MAIN[10].2, "README.md", "hourline invoice --project acme"),
    ] {
        let commit = git_text(&["log", "--format=%H", "-F", "--grep", subject, "main"]);
        let commit = commit.lines().next().unwrap_or_default();
        let shown = git(&["show", &format!("{commit}:{file}")]);
        assert!(
            shown.status.success() && String::from_utf8_lossy(&shown.stdout).contains(what),
            "\"{subject}\" no longer has {file} as it was, less the key: replace the key \
             in it, and keep the rest, so that each commit still builds and still says what \
             it did"
        );
    }
}

#[test]
fn the_commits_before_the_key_are_untouched() {
    require_finished();
    assert!(
        git(&["merge-base", "--is-ancestor", LAST_BEFORE_THE_KEY, "main"])
            .status
            .success(),
        "the commits before the key came in have been rewritten too: {} (docs: Say that \
         rounding is per entry (#73)) is no longer part of main. None of them ever held the \
         key, so rewriting them only gives everyone more to re-fetch. Start the rewrite from \
         the commit that brought the key in (filter-branch leaves a commit it doesn't change \
         as it is; `git rebase --force-rebase` (or `--no-ff`) makes every commit again; a \
         plain `rebase -i` leaves the commits before your first edit as they are)",
        &LAST_BEFORE_THE_KEY[..7]
    );
    assert!(
        commit_of("v0.4.0").as_deref() == Some(IMPORT),
        "the tag v0.4.0 has moved or gone: it marks the release, {} (Import hourline 0.4.0 \
         from the old repository), which never held the key. Put it back with `git tag -f \
         v0.4.0 {}`",
        &IMPORT[..7],
        &IMPORT[..7]
    );
}

#[test]
fn the_tag_and_the_draft_branch_moved_with_the_rewrite() {
    require_finished();
    let Some(beta) = commit_of(BETA) else {
        panic!(
            "the tag {BETA} is gone. It marks the commit the beta was built from, \"{}\": \
             tag the rewritten commit (`git tag {BETA} <commit>`)",
            MAIN[10].2
        );
    };
    let on_main = git(&["merge-base", "--is-ancestor", &beta, "main"])
        .status
        .success();
    let same_subject = git_text(&["log", "-1", "--format=%s", &beta]) == MAIN[10].2;
    let fix = "When the history is rewritten, a tag has to move to the rewritten commit: git \
               filter-branch does it with `--tag-name-filter cat`, or `git tag -f";
    assert!(
        on_main || !same_subject,
        "{BETA} still points at the old, unrewritten \"{}\", {}, which isn't part of main any \
         more. {fix} {BETA} <commit>` moves it by hand.",
        MAIN[10].2,
        git_text(&["log", "-1", "--format=%h", &beta])
    );
    assert!(
        on_main && same_subject,
        "{BETA} doesn't point at main's \"{}\" any more, but at {}. {fix} {BETA} <commit>` \
         moves it by hand.",
        MAIN[10].2,
        git_text(&["log", "-1", "--format=%h %s", &beta])
    );
    if commit_of(DRAFT).is_some() {
        let fork = git_text(&["merge-base", DRAFT, "main"]);
        assert!(
            git_text(&["log", "-1", "--format=%s", &fork]) == MAIN[8].2,
            "{DRAFT} no longer forks from main's \"{}\": it should still sit on main's \
             rewritten history, where it did before, so that it can be rebased and merged \
             one day",
            MAIN[8].2
        );
    }
}
