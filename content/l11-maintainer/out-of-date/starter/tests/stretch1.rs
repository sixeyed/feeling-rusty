//! Every commit on your branch builds without a warning, on its own, as CI
//! would build it, and nothing is silenced to get there.
//!
//! For each commit in `main..HEAD`, oldest first, `git archive` exports the
//! commit into a folder in the build directory and `cargo check --workspace
//! --all-targets` runs there with warnings as errors (`RUSTFLAGS="-D
//! warnings"`). Only the files that changed since the last commit checked are
//! rewritten, so cargo rebuilds only the crates they're in. Your working tree
//! isn't touched, and what isn't committed isn't seen.

use std::collections::BTreeSet;
use std::fs;
use std::io::Write;
use std::path::{Path, PathBuf};
use std::process::{Command, Output, Stdio};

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

/// Where `main` was when you started.
const MAIN: &str = "686aca84bc52fda53ed214e3295afbff88890a16";

/// Fails the test, saying why, unless `main` is where you found it: the
/// commits on your branch are the ones it doesn't have.
fn require_main_unmoved() {
    let main = git_text(&["rev-parse", "main"]);
    assert!(
        main == MAIN,
        "main has moved (it was {}, and it's now {}), so `git log main..HEAD` no longer \
         lists your branch's commits. main is the maintainers' branch: put it back with \
         `git branch -f main {}` (from another branch), then look at your own",
        &MAIN[..7],
        &main[..main.len().min(7)],
        &MAIN[..7]
    );
}

/// The commits on your branch that aren't on `main`, oldest first, each as
/// its hash and its subject.
fn branch_commits() -> Vec<(String, String)> {
    require_main_unmoved();
    let log = git_text(&["log", "--reverse", "--format=%H %s", "main..HEAD"]);
    log.lines()
        .map(|line| {
            let (hash, subject) = line.split_once(' ').unwrap_or((line, ""));
            (hash.to_string(), subject.to_string())
        })
        .collect()
}

/// Every file under `dir`, as paths relative to it.
fn files_under(dir: &Path) -> BTreeSet<PathBuf> {
    let mut found = BTreeSet::new();
    let mut folders = vec![dir.to_path_buf()];
    while let Some(folder) = folders.pop() {
        let Ok(entries) = fs::read_dir(&folder) else {
            continue;
        };
        for entry in entries.flatten() {
            let path = entry.path();
            if path.is_dir() {
                folders.push(path);
            } else if let Ok(relative) = path.strip_prefix(dir) {
                found.insert(relative.to_path_buf());
            }
        }
    }
    found
}

/// Makes `tree` hold exactly the files of `commit`, rewriting only those
/// whose content differs, so that their times tell cargo what changed.
fn export(commit: &str, base: &Path, tree: &Path) {
    let fresh = base.join("export");
    let _ = fs::remove_dir_all(&fresh);
    fs::create_dir_all(&fresh).expect("a folder for the export");
    let archive = git(&["archive", "--format=tar", commit]);
    assert!(
        archive.status.success(),
        "git archive {commit} failed: {}",
        String::from_utf8_lossy(&archive.stderr)
    );
    let mut tar = Command::new("tar")
        .args(["-xf", "-"])
        .current_dir(&fresh)
        .stdin(Stdio::piped())
        .spawn()
        .expect("tar runs");
    tar.stdin
        .take()
        .expect("tar's input")
        .write_all(&archive.stdout)
        .expect("the archive goes to tar");
    assert!(tar.wait().expect("tar finishes").success(), "tar failed");

    let wanted = files_under(&fresh);
    for old in files_under(tree).difference(&wanted) {
        fs::remove_file(tree.join(old)).expect("an old file removed");
    }
    for name in &wanted {
        let content = fs::read(fresh.join(name)).expect("an exported file");
        let to = tree.join(name);
        if fs::read(&to).ok().as_deref() != Some(content.as_slice()) {
            fs::create_dir_all(to.parent().expect("a folder")).expect("its folder");
            fs::write(&to, content).expect("a file written");
        }
    }
    let _ = fs::remove_dir_all(&fresh);
}

/// `cargo check` on `tree` with warnings as errors: the diagnostics, if it
/// fails.
fn check(tree: &Path, target: &Path) -> Option<String> {
    let out = Command::new(std::env::var("CARGO").unwrap_or_else(|_| "cargo".to_string()))
        .args([
            "check",
            "--workspace",
            "--all-targets",
            "--offline",
            "--message-format",
            "short",
            "--color",
            "never",
        ])
        .current_dir(tree)
        .env("CARGO_TARGET_DIR", target)
        .env("RUSTFLAGS", "-D warnings")
        .env_remove("CARGO_ENCODED_RUSTFLAGS")
        .env_remove("CARGO_BUILD_RUSTFLAGS")
        .env_remove("CARGO_BUILD_TARGET_DIR")
        .output()
        .expect("cargo runs");
    if out.status.success() {
        return None;
    }
    let stderr = String::from_utf8_lossy(&out.stderr);
    let lines: Vec<&str> = stderr
        .lines()
        .filter(|line| line.contains(": error") || line.contains(": warning"))
        .take(12)
        .collect();
    Some(lines.join("\n"))
}

#[test]
fn no_rebase_or_merge_is_half_done() {
    if let Some(what) = unfinished() {
        panic!(
            "{what} is still in progress, so HEAD isn't your branch yet. Finish it \
             (`git rebase --continue` once the conflicts are resolved and added), or \
             go back to where you started with `git rebase --abort`"
        );
    }
}

#[test]
fn every_commit_on_your_branch_builds_without_a_warning() {
    if unfinished().is_some() {
        panic!("finish the rebase or merge first (see no_rebase_or_merge_is_half_done)");
    }
    let commits = branch_commits();
    let head = git(&["symbolic-ref", "--short", "-q", "HEAD"]);
    let on = String::from_utf8_lossy(&head.stdout).trim().to_string();
    assert!(
        !commits.is_empty(),
        "there are no commits on your branch that aren't on main (`git log main..HEAD` \
         is empty). {}",
        if on == "decimal-total" {
            "decimal-total has lost PR #152's commits: `git reflog` shows where it was, \
             and `git reset --hard <hash>` puts it back"
                .to_string()
        } else {
            format!(
                "HEAD is {}, and the pull request's branch is decimal-total: \
                 `git switch decimal-total`",
                if on.is_empty() {
                    "detached"
                } else {
                    on.as_str()
                }
            )
        }
    );
    let base = Path::new(env!("CARGO_TARGET_TMPDIR")).join("branch-commits");
    let tree = base.join("tree");
    let target = base.join("target");
    fs::create_dir_all(&tree).expect("a folder for the commits");
    let mut failures = Vec::new();
    for (hash, subject) in &commits {
        export(hash, &base, &tree);
        if let Some(why) = check(&tree, &target) {
            failures.push(format!("{} {subject}:\n{why}", &hash[..7]));
        }
    }
    assert!(
        failures.is_empty(),
        "{} of the {} commits on your branch don't build cleanly on their own, with \
         warnings as errors as CI's clippy job has them. Put each fix in the commit that \
         needs it, so that every commit builds:\n\n{}",
        failures.len(),
        commits.len(),
        failures.join("\n\n")
    );
}

/// What silences a lint, and where: an attribute in the code (`#[allow(..)]`,
/// `#[expect(..)]`, or either inside `#[cfg_attr(..)]`), or a lint level of
/// `allow` or `expect` in a manifest's `[lints]` table.
const SILENCERS: [(&str, &[&str]); 2] = [
    (
        r"#!?\[ *(cfg_attr *\([^]]*[(, ])?(allow|expect) *\(",
        &["crates", "src", "tests/cli.rs"],
    ),
    (
        r#"= *(\{[^}]*level *= *)?"(allow|expect)""#,
        &["Cargo.toml", "*/Cargo.toml"],
    ),
];

#[test]
fn no_commit_silences_a_lint() {
    let mut found = Vec::new();
    for (hash, subject) in branch_commits() {
        for (pattern, paths) in SILENCERS {
            let mut args = vec!["grep", "-n", "-E", pattern, &hash, "--"];
            args.extend_from_slice(paths);
            let out = git(&args);
            let text = String::from_utf8_lossy(&out.stdout);
            for line in text.lines() {
                let line = line.strip_prefix(&format!("{hash}:")).unwrap_or(line);
                found.push(format!("{} {subject}: {line}", &hash[..7]));
            }
        }
    }
    assert!(
        found.is_empty(),
        "CONTRIBUTING.md asks you to fix a warning, not silence it. These commits \
         allow a lint, with an attribute or in a manifest's [lints] table:\n{}",
        found.join("\n")
    );
}
