//! A challenge's git history: branches of patches in `git format-patch` form, declared with
//! `[[history]]` in `challenge.toml` and replayed into real commits when a workspace is made, so
//! every learner's repository has the same past and the same hashes.

use anyhow::{Context, Result, bail};
use serde::Deserialize;
use std::collections::{BTreeMap, BTreeSet};
use std::path::{Component, Path, PathBuf};
use std::process::{Command, Stdio};

/// One `[[history]]` or `[[solution_history]]` entry as written.
#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct BranchToml {
    branch: String,
    #[serde(default)]
    patches: Option<String>,
    #[serde(default)]
    from: Option<FromToml>,
    #[serde(default)]
    tags: BTreeMap<String, u32>,
    #[serde(default)]
    checkout: bool,
}

#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
struct FromToml {
    branch: String,
    patch: u32,
}

/// A branch: where it forks, its patches in order, and the tags on them.
#[derive(Debug, Clone)]
pub struct Branch {
    pub name: String,
    /// The branch it forks from and the number of that branch's patch it starts after.
    pub from: Option<(String, u32)>,
    /// The patch files, in order: the first is patch 1.
    pub patches: Vec<PathBuf>,
    /// Tag name to the number of the patch whose commit it points at.
    pub tags: BTreeMap<String, u32>,
}

/// A whole history, every branch checked against the others.
#[derive(Debug, Clone)]
pub struct History {
    pub branches: Vec<Branch>,
    /// The branch the workspace starts on.
    pub checkout: String,
}

/// A branch or tag name the engine will pass to git: plain, and never read as an option.
fn plain_ref_name(name: &str) -> bool {
    let ok_chars = name
        .chars()
        .all(|c| c.is_ascii_alphanumeric() || matches!(c, '.' | '_' | '-' | '/'));
    ok_chars
        && name.starts_with(|c: char| c.is_ascii_alphanumeric())
        && !name.ends_with(['/', '.'])
        && !name
            .split('/')
            .any(|part| part.to_ascii_lowercase().ends_with(".lock"))
        && !name.contains("..")
        && !name.contains("//")
        && !name.contains("/.")
}

/// The patch files in a branch's folder: every file must be `NNNN-<anything>.patch`, numbered
/// from 0001 with no gaps, as `git format-patch` names them.
fn patch_files(dir: &Path, shown: &str) -> Result<Vec<PathBuf>> {
    let entries = std::fs::read_dir(dir).with_context(|| format!("{shown} isn't a folder"))?;
    let mut found = BTreeMap::new();
    for entry in entries {
        let entry = entry?;
        let name = entry.file_name();
        let name = name.to_string_lossy();
        if name == ".DS_Store" {
            continue;
        }
        let number = name
            .strip_suffix(".patch")
            .and_then(|stem| stem.split_once('-'))
            .filter(|(n, _)| n.len() == 4)
            .and_then(|(n, _)| n.parse::<u32>().ok());
        let Some(number) = number.filter(|_| entry.file_type().is_ok_and(|t| t.is_file())) else {
            bail!(
                "{shown}/{name} isn't a patch: a history folder holds only NNNN-*.patch files, as git format-patch names them"
            );
        };
        if found.insert(number, entry.path()).is_some() {
            bail!("{shown} has two patches numbered {number:04}");
        }
    }
    for (i, number) in found.keys().enumerate() {
        let expected = u32::try_from(i).unwrap_or(u32::MAX).saturating_add(1);
        if *number != expected {
            bail!("{shown} has no patch {expected:04}: number its patches from 0001 with no gaps");
        }
    }
    Ok(found.into_values().collect())
}

/// The patches in a branch's `patches` folder, `rel`, which must be under one of `roots`.
fn patch_folder(
    challenge_dir: &Path,
    rel: &str,
    table: &str,
    branch: &str,
    roots: &[&str],
) -> Result<Vec<PathBuf>> {
    let rel_path = Path::new(rel);
    let plain = rel_path
        .components()
        .all(|c| matches!(c, Component::Normal(_)));
    let under_root = roots
        .iter()
        .any(|root| rel_path.starts_with(root) && rel_path != Path::new(root));
    if rel.is_empty() || !plain || !under_root {
        let roots: Vec<String> = roots.iter().map(|r| format!("{r}/")).collect();
        bail!(
            "{table}: branch {branch}'s patches = \"{rel}\" must be a folder under {}",
            roots.join(" or ")
        );
    }
    patch_files(&challenge_dir.join(rel_path), rel)
}

impl History {
    /// Check the entries of one table (`table` is its name, for messages) and find their patch
    /// files under `challenge_dir`. Each `patches` folder must be under one of `roots`.
    pub fn load(
        challenge_dir: &Path,
        entries: &[BranchToml],
        table: &str,
        roots: &[&str],
    ) -> Result<History> {
        let mut branches: Vec<Branch> = Vec::new();
        let mut tags = BTreeSet::new();
        for (i, e) in entries.iter().enumerate() {
            let name = &e.branch;
            if !plain_ref_name(name) {
                bail!(
                    "{table}: the branch name \"{name}\" isn't one this app accepts: letters, digits, '.', '_', '-' and '/', starting with a letter or digit"
                );
            }
            if branches.iter().any(|b| b.name == *name) {
                bail!("{table}: the branch {name} is listed twice");
            }
            let patches = match &e.patches {
                Some(rel) => patch_folder(challenge_dir, rel, table, name, roots)?,
                None => Vec::new(),
            };
            let from = match (&e.from, i) {
                (Some(_), 0) => bail!(
                    "{table}: the first branch, {name}, is where the history starts, so it can't have a from"
                ),
                (None, 0) => None,
                (None, _) => bail!(
                    "{table}: branch {name} needs a from, such as from = {{ branch = \"{}\", patch = 1 }}: only the first branch starts the history",
                    branches[0].name
                ),
                (Some(f), _) => {
                    let Some(base) = branches.iter().find(|b| b.name == f.branch) else {
                        bail!(
                            "{table}: branch {name} forks from {}, which isn't a branch listed before it",
                            f.branch
                        );
                    };
                    if f.patch == 0 || f.patch as usize > base.patches.len() {
                        bail!(
                            "{table}: branch {name} forks from {}'s patch {}, but {} has patches 1 to {}",
                            f.branch,
                            f.patch,
                            f.branch,
                            base.patches.len()
                        );
                    }
                    Some((f.branch.clone(), f.patch))
                }
            };
            if from.is_none() && patches.is_empty() {
                bail!("{table}: branch {name} starts the history, so it needs at least one patch");
            }
            for (tag, n) in &e.tags {
                if !plain_ref_name(tag) {
                    bail!("{table}: the tag name \"{tag}\" isn't one this app accepts");
                }
                if !tags.insert(tag.clone()) {
                    bail!("{table}: the tag {tag} is listed twice");
                }
                if *n == 0 || *n as usize > patches.len() {
                    bail!(
                        "{table}: the tag {tag} points at {name}'s patch {n}, but {name} has {} patches",
                        patches.len()
                    );
                }
            }
            branches.push(Branch {
                name: name.clone(),
                from,
                patches,
                tags: e.tags.clone(),
            });
        }
        let checkouts: Vec<&str> = entries
            .iter()
            .filter(|e| e.checkout)
            .map(|e| e.branch.as_str())
            .collect();
        let checkout = match checkouts.as_slice() {
            [one] => (*one).to_string(),
            [] => {
                bail!("{table}: no branch has checkout = true: mark the one the learner starts on")
            }
            many => bail!(
                "{table}: {} all have checkout = true: only the branch the learner starts on has it",
                many.join(", ")
            ),
        };
        Ok(History { branches, checkout })
    }
}

/// The names of the `GIT_*` variables in the app's environment. Every process the engine starts
/// goes without them: one that `rusty` inherited from a git hook (`GIT_DIR`, `GIT_INDEX_FILE`,
/// ...) would point git, and a challenge's tests that run it, at another repository.
pub fn git_variables() -> Vec<std::ffi::OsString> {
    std::env::vars_os()
        .map(|(key, _)| key)
        .filter(|key| key.to_str().is_some_and(|k| k.starts_with("GIT_")))
        .collect()
}

/// A git command that ignores the user's and the system's configuration, any `GIT_*` variable
/// in the app's environment, hooks and signing, so it does the same on every machine.
pub fn git(dir: &Path) -> Command {
    let mut cmd = Command::new("git");
    for key in git_variables() {
        cmd.env_remove(key);
    }
    cmd.env("GIT_CONFIG_GLOBAL", "/dev/null")
        .env("GIT_CONFIG_NOSYSTEM", "1")
        .env("GIT_TERMINAL_PROMPT", "0")
        .args([
            "-c",
            "commit.gpgsign=false",
            "-c",
            "tag.gpgsign=false",
            "-c",
            "core.hooksPath=/dev/null",
            "-c",
            "core.autocrlf=false",
            "-c",
            "gc.auto=0",
            "-c",
            "maintenance.auto=false",
        ])
        .current_dir(dir)
        .stdin(Stdio::null());
    cmd
}

/// Run a git command, returning its standard output; on failure, an error with its standard
/// error. A missing git gets the message a learner needs.
pub fn run(cmd: &mut Command) -> Result<String> {
    let out = cmd.output().map_err(|e| {
        if e.kind() == std::io::ErrorKind::NotFound {
            anyhow::anyhow!(GIT_MISSING)
        } else {
            anyhow::anyhow!("could not run git: {e}")
        }
    })?;
    if !out.status.success() {
        let args: Vec<String> = cmd
            .get_args()
            .map(|a| a.to_string_lossy().into_owned())
            .skip_while(|a| a == "-c" || a.contains('='))
            .collect();
        bail!(
            "git {} failed: {}",
            args.join(" "),
            String::from_utf8_lossy(&out.stderr).trim()
        );
    }
    Ok(String::from_utf8_lossy(&out.stdout).into_owned())
}

pub const GIT_MISSING: &str = "This challenge's workspace is a git repository with a history, so it needs git, and git isn't installed here (there's no git on the PATH). Install git, then start the challenge again.";

/// Fail with `GIT_MISSING` unless git can be run.
pub fn ensure_git() -> Result<()> {
    run(git(Path::new(".")).arg("--version")).map(|_| ())
}

/// Is a `From:` header, as `from_header` returns it, folded over more than one line?
fn is_folded(header: &str) -> bool {
    header.trim_end().contains('\n')
}

/// The patches whose `From:` line `git format-patch` folded over several lines, as it does for a
/// long name. `git am` reads the email as the author's name there (git 2.54), and it can't be
/// relied on to do the same everywhere.
pub fn folded_from_lines(history: &History) -> Result<Vec<PathBuf>> {
    let mut folded = Vec::new();
    for patch in history.branches.iter().flat_map(|b| &b.patches) {
        if is_folded(&from_header(patch)?) {
            folded.push(patch.clone());
        }
    }
    Ok(folded)
}

/// A patch's `From:` header as written, continuation lines included.
fn from_header(patch: &Path) -> Result<String> {
    let text =
        std::fs::read_to_string(patch).with_context(|| format!("reading {}", patch.display()))?;
    let mut header = String::new();
    for line in text.lines().skip(1).take_while(|l| !l.is_empty()) {
        if line.starts_with("From:") || (!header.is_empty() && line.starts_with([' ', '\t'])) {
            header.push_str(line);
            header.push('\n');
        } else if !header.is_empty() {
            break;
        }
    }
    Ok(header)
}

/// The name and email in a `From:` header in the forms `git format-patch` writes for most
/// names on one line: plain, or UTF-8 encoded words (`=?UTF-8?q?Zo=C3=AB?=`). `None` for any other
/// form (a quoted name, a folded line), which `patch_author` asks git to read. Saves a process a
/// patch.
fn decode_from(header: &str) -> Option<(String, String)> {
    // git's own reading of a folded From line differs (2.54 takes the email for the name), so
    // leave those to it; verify refuses them anyway.
    if is_folded(header) {
        return None;
    }
    let value = header.strip_prefix("From:")?;
    let words: Vec<&str> = value.split_whitespace().collect();
    let (email, name_words) = words.split_last()?;
    let email = email.strip_prefix('<')?.strip_suffix('>')?;
    let plain = |w: &str| {
        w.chars()
            .all(|c| c.is_ascii_graphic() && !"\"\\<>()[]:;@,.=?".contains(c))
    };
    if name_words.is_empty() || email.contains(['<', '>']) {
        return None;
    }
    if name_words.iter().all(|w| plain(w)) {
        return Some((name_words.join(" "), email.to_string()));
    }
    // Encoded words only: the whitespace between them isn't part of the name.
    let mut bytes = Vec::new();
    for word in name_words {
        let lower = word.to_ascii_lowercase();
        let text = lower
            .strip_prefix("=?utf-8?q?")
            .and_then(|_| word.get(10..word.len().checked_sub(2)?))
            .filter(|_| word.ends_with("?="))?;
        let mut chars = text.bytes();
        while let Some(b) = chars.next() {
            match b {
                b'_' => bytes.push(b' '),
                b'=' => {
                    let hex = [chars.next()?, chars.next()?];
                    bytes.push(u8::from_str_radix(std::str::from_utf8(&hex).ok()?, 16).ok()?);
                }
                b'?' => return None,
                _ => bytes.push(b),
            }
        }
    }
    let name = String::from_utf8(bytes).ok()?;
    let name = name.trim();
    (!name.is_empty()).then(|| (name.to_string(), email.to_string()))
}

/// The name and email in a patch's `From:` line, decoded as `git am` decodes them.
fn patch_author(repo: &Path, scratch: &Path, patch: &Path) -> Result<(String, String)> {
    let file =
        std::fs::File::open(patch).with_context(|| format!("reading {}", patch.display()))?;
    let info = run(git(repo)
        .args(["mailinfo", "-b"])
        .arg(scratch.join("msg"))
        .arg(scratch.join("diff"))
        .stdin(file))?;
    let field = |key: &str| {
        info.lines()
            .find_map(|l| l.strip_prefix(key))
            .unwrap_or_default()
            .to_string()
    };
    Ok((field("Author: "), field("Email: ")))
}

/// Build the history's repository in `repo`, an empty folder, leaving `HEAD` on the checkout
/// branch (its files aren't checked out). Each commit's author, committer and both dates are the
/// patch's author and date, so the commits have the hashes they had where the patches were made.
/// `shown` turns a patch's path into the one an error message gives.
pub fn replay(history: &History, repo: &Path, shown: &dyn Fn(&Path) -> String) -> Result<()> {
    let scratch = repo
        .parent()
        .context("the repository folder has no parent")?;
    let first = &history.branches[0].name;
    run(git(repo).args(["init", "-q", "--template=", "-b", first]))?;
    // Each branch's own commits, one a patch: what `from` and `tags` count.
    let mut commits: BTreeMap<&str, Vec<String>> = BTreeMap::new();
    for branch in &history.branches {
        if let Some((base, n)) = &branch.from {
            let at = &commits[base.as_str()][*n as usize - 1];
            run(git(repo).args(["checkout", "-q", "-b", &branch.name, at]))?;
        }
        // The commits this branch adds start after `start`, or at the root.
        let start = branch
            .from
            .as_ref()
            .map(|(base, n)| commits[base.as_str()][*n as usize - 1].clone());
        let since = |repo: &Path, extra: &[&str]| {
            let mut cmd = git(repo);
            cmd.arg("rev-list").args(extra);
            match &start {
                Some(s) => cmd.arg(format!("{s}..HEAD")),
                None => cmd.arg("HEAD"),
            };
            run(&mut cmd)
        };
        // A run of patches by one author goes through one `git am`, its committer the author.
        let mut i = 0;
        while i < branch.patches.len() {
            let from = from_header(&branch.patches[i])?;
            let mut end = i + 1;
            while end < branch.patches.len() && from_header(&branch.patches[end])? == from {
                end += 1;
            }
            let (name, email) = match decode_from(&from) {
                Some(found) => found,
                None => patch_author(repo, scratch, &branch.patches[i])?,
            };
            let applied = run(git(repo)
                .env("GIT_COMMITTER_NAME", name)
                .env("GIT_COMMITTER_EMAIL", email)
                .args([
                    "am",
                    "-q",
                    "--keep-cr",
                    "--keep-non-patch",
                    "--committer-date-is-author-date",
                    "--no-3way",
                    "--whitespace=nowarn",
                    "--",
                ])
                .args(&branch.patches[i..end]));
            if let Err(e) = applied {
                // On the first branch there's no HEAD until a patch has applied, and rev-list
                // would fail; once one has, count the commits, wherever in the run it stopped.
                let no_head = start.is_none()
                    && run(git(repo).args(["rev-parse", "-q", "--verify", "HEAD"])).is_err();
                let done = if no_head {
                    0
                } else {
                    since(repo, &["--count"])?.trim().parse().unwrap_or(i)
                };
                let failed = &branch.patches[done.min(branch.patches.len() - 1)];
                return Err(e.context(format!("{} doesn't apply", shown(failed))));
            }
            i = end;
        }
        let made: Vec<String> = if branch.patches.is_empty() {
            Vec::new()
        } else {
            since(repo, &["--reverse"])?
                .lines()
                .map(str::to_string)
                .collect()
        };
        if made.len() != branch.patches.len() {
            bail!(
                "branch {} has {} patches but {} commits after replaying them",
                branch.name,
                branch.patches.len(),
                made.len()
            );
        }
        for (tag, n) in &branch.tags {
            run(git(repo).args(["tag", tag, &made[*n as usize - 1]]))?;
        }
        commits.insert(&branch.name, made);
    }
    let head = format!("refs/heads/{}", history.checkout);
    run(git(repo).args(["symbolic-ref", "HEAD", &head]))?;
    Ok(())
}

/// The lines the engine writes to a history workspace's `.git/info/exclude`: build output, and
/// the stage test files, which arrive as stages unlock and are never part of the history.
pub fn exclude_lines(stage_test_files: &[String]) -> String {
    let mut text = String::from(
        "# Written by Feeling Rusty. Build output, and the challenge's own test files, which\n# arrive as each stage unlocks and are never part of the project's history.\n/target/\n/Cargo.lock\n",
    );
    for f in stage_test_files {
        text.push('/');
        text.push_str(f);
        text.push('\n');
    }
    text
}

/// Give `ws`, which holds the files already, the history's repository: replay it beside `ws`,
/// move its `.git` in, point the index at the checkout branch's tip without touching the files,
/// and ignore the stage test files. `ws` must have no `.git` yet.
pub fn install(
    history: &History,
    ws: &Path,
    stage_test_files: &[String],
    shown: &dyn Fn(&Path) -> String,
) -> Result<()> {
    // Absolute, because the replay passes paths beside it to git running in another folder.
    let ws = &std::path::absolute(ws).context("the workspace's folder")?;
    let parent = ws.parent().context("the workspace has no parent folder")?;
    let work = tempfile::Builder::new()
        .prefix(".history-")
        .tempdir_in(parent)
        .context("could not make a folder to replay the history in")?;
    let repo = work.path().join("repo");
    std::fs::create_dir(&repo)?;
    replay(history, &repo, shown)?;
    std::fs::rename(repo.join(".git"), ws.join(".git"))
        .context("could not move the replayed repository into the workspace")?;
    run(git(ws).args(["reset", "-q"]))?;
    let info = ws.join(".git/info");
    std::fs::create_dir_all(&info)?;
    std::fs::write(info.join("exclude"), exclude_lines(stage_test_files))?;
    Ok(())
}

/// How the files in `ws` differ from the tip `HEAD` points at, as `git status` sees them, leaving
/// out untracked or ignored files the engine puts there itself (`skip`): a tracked path `skip`
/// names that's deleted or changed is still a difference. Each entry is a sentence about one path.
pub fn differences_from_tip(ws: &Path, skip: &dyn Fn(&str) -> bool) -> Result<Vec<String>> {
    let out = run(git(ws).args([
        "status",
        "--porcelain=v1",
        "-z",
        "--untracked-files=all",
        "--ignored",
        "--no-renames",
    ]))?;
    let mut found = Vec::new();
    for entry in out.split('\0').filter(|e| e.len() > 3) {
        let (code, path) = entry.split_at(3);
        let code = code.trim();
        if matches!(code, "??" | "!!") && skip(path) {
            continue;
        }
        found.push(match code {
            "??" => format!("{path} is in the files but not at the tip"),
            "!!" => {
                format!("{path} is in the files but not at the tip (and a .gitignore ignores it)")
            }
            "D" => format!("{path} is at the tip but not in the files"),
            _ => format!("{path} differs"),
        });
    }
    Ok(found)
}

/// Every path any commit in the repository adds, changes or deletes.
pub fn paths_in_history(ws: &Path) -> Result<BTreeSet<String>> {
    let out = run(git(ws).args([
        "log",
        "--all",
        "--no-renames",
        "--format=",
        "--name-only",
        "-z",
    ]))?;
    Ok(out
        .split(['\0', '\n'])
        .filter(|p| !p.is_empty())
        .map(str::to_string)
        .collect())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_from_line_is_read_as_git_reads_it() {
        let dir = tempfile::tempdir().unwrap();
        let repo = dir.path().join("repo");
        std::fs::create_dir(&repo).unwrap();
        let git_in = |args: &[&str]| run(git(&repo).args(args)).unwrap();
        git_in(&["init", "-q", "-b", "main"]);
        let names = [
            "Ada Lovelace",
            "Zoë Ödegaard",
            "J. R. Hacker",
            "O'Brien",
            "李小龍",
            "Ünï Çødé_With=Signs?",
            "Siobhán Ní Bhriain-Ó Súilleabháin de la Cruz Fernández Wolfeschlegelsteinhausen",
        ];
        for (i, name) in names.iter().enumerate() {
            std::fs::write(repo.join("f"), i.to_string()).unwrap();
            git_in(&["add", "f"]);
            run(git(&repo)
                .env("GIT_AUTHOR_NAME", name)
                .env("GIT_AUTHOR_EMAIL", "a@example.com")
                .env("GIT_COMMITTER_NAME", "c")
                .env("GIT_COMMITTER_EMAIL", "c@example.com")
                .args(["commit", "-q", "-m", "x"]))
            .unwrap();
        }
        git_in(&["format-patch", "-q", "--root", "-o", "../p"]);
        let mut decoded = 0;
        let mut folded = 0;
        for (i, name) in names.iter().enumerate() {
            let patch = std::fs::read_dir(dir.path().join("p"))
                .unwrap()
                .map(|e| e.unwrap().path())
                .find(|p| {
                    p.file_name()
                        .unwrap()
                        .to_string_lossy()
                        .starts_with(&format!("{:04}", i + 1))
                })
                .unwrap();
            let by_git = patch_author(&repo, dir.path(), &patch).unwrap();
            let header = from_header(&patch).unwrap();
            if is_folded(&header) {
                // git reads some folded lines right and takes the email for the name in others:
                // leave them to git, and verify refuses them.
                assert_eq!(decode_from(&header), None);
                folded += 1;
                continue;
            }
            assert_eq!(by_git, ((*name).to_string(), "a@example.com".to_string()));
            if let Some(ours) = decode_from(&header) {
                assert_eq!(ours, by_git, "{header}");
                decoded += 1;
            }
        }
        // All but the quoted name (J. R. Hacker) and the two long ones, which are folded.
        assert_eq!((decoded, folded), (names.len() - 3, 2));
    }
}

/// A small challenge with a history, for the engine's own tests: `main` has three patches and
/// a tag on its second, and `shout`, the checkout branch, forks after that with one patch.
#[cfg(test)]
pub mod fixture {
    use std::path::{Path, PathBuf};

    pub const MAIN_1: &str = "17e1fd098fcbaa5e5b1c222b4b115ab8f68266b8";
    /// Patch 2 of `main`, where the tag `v0.1.0` points and `shout` forks.
    pub const MAIN_2: &str = "d846150c5aed350d5b56f841803e034bd91a2198";
    pub const MAIN: &str = "315bbb54ffbfbd72c5531d8151e51f7e1d146f3c";
    pub const SHOUT: &str = "7b5e139c8c18164de468a2450ce6bcaf55c147cf";

    pub const PATCHES: [(&str, &str); 4] = [
        (
            "history/main/0001-Start-the-greeter.patch",
            include_str!("testdata/history/main/0001-Start-the-greeter.patch"),
        ),
        (
            "history/main/0002-Punctuate-the-greeting-4.patch",
            include_str!("testdata/history/main/0002-Punctuate-the-greeting-4.patch"),
        ),
        (
            "history/main/0003-Say-what-the-project-does.patch",
            include_str!("testdata/history/main/0003-Say-what-the-project-does.patch"),
        ),
        (
            "history/shout/0001-Add-shout.patch",
            include_str!("testdata/history/shout/0001-Add-shout.patch"),
        ),
    ];

    pub const HISTORY: &str = "[[history]]\nbranch = \"main\"\npatches = \"history/main\"\ntags = { \"v0.1.0\" = 2 }\n\n[[history]]\nbranch = \"shout\"\nfrom = { branch = \"main\", patch = 2 }\npatches = \"history/shout\"\ncheckout = true\n";

    /// The files at `shout`'s tip.
    pub const TIP: [(&str, &str); 3] = [
        (
            "Cargo.toml",
            "[package]\nname = \"greeter\"\nversion = \"0.1.0\"\nedition = \"2021\"\n",
        ),
        ("README.md", "# greeter\n"),
        (
            "src/lib.rs",
            "pub fn greet(name: &str) -> String {\n    format!(\"Hello, {name}!\")\n}\n\npub fn shout(name: &str) -> String {\n    greet(name).to_uppercase()\n}\n",
        ),
    ];

    /// Write the challenge under `root` with `history` as its history tables (pass `HISTORY`,
    /// or `""` for none) and return its folder. Stages `core` and `stretch1`, each with its own
    /// test file in the starter.
    pub fn write(root: &Path, history: &str) -> PathBuf {
        let dir = root.join("l11-greeter");
        let toml = format!(
            "id = \"l11-greeter\"\ntitle = \"Greeter\"\nlevel = 11\nkind = \"issue\"\nsummary = \"s\"\nestimate_minutes = 60\n\n[[stage]]\nid = \"core\"\ntitle = \"Core\"\n\n[[stage]]\nid = \"stretch1\"\ntitle = \"More\"\n\n{history}"
        );
        put(&dir, "challenge.toml", &toml);
        for (rel, text) in TIP {
            put(&dir.join("starter"), rel, text);
        }
        put(
            &dir.join("starter"),
            "tests/core.rs",
            "#[test]\nfn core() {}\n",
        );
        put(
            &dir.join("starter"),
            "tests/stretch1.rs",
            "#[test]\nfn stretch1() {}\n",
        );
        put(&dir.join("solution"), "src/lib.rs", TIP[2].1);
        for (rel, text) in PATCHES {
            put(&dir, rel, text);
        }
        dir
    }

    pub fn put(dir: &Path, rel: &str, text: &str) {
        let path = dir.join(rel);
        std::fs::create_dir_all(path.parent().unwrap()).unwrap();
        std::fs::write(path, text).unwrap();
    }

    /// Run git in `dir` the way a challenge's test does, the user's configuration ignored.
    pub fn git(dir: &Path, args: &[&str]) -> String {
        let out = super::git(dir).args(args).output().unwrap();
        assert!(
            out.status.success(),
            "git {args:?}: {}",
            String::from_utf8_lossy(&out.stderr)
        );
        String::from_utf8(out.stdout).unwrap().trim().to_string()
    }
}
